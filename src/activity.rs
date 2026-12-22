use crate::store::{ActivityCheck, Store};
use crate::{config, util, Handler};
use serenity::all::*;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Mutex;

fn mentions(ids: &[u64]) -> String {
    if ids.is_empty() {
        return "None".to_string();
    }

    let mut out = String::new();
    let mut shown = 0;

    for id in ids {
        let piece = format!("<@{id}>\n");
        if out.len() + piece.len() > 950 {
            break;
        }
        out.push_str(&piece);
        shown += 1;
    }

    if shown < ids.len() {
        out.push_str(&format!("+{} more", ids.len() - shown));
    }

    out
}

fn build_embed(check: &ActivityCheck, closed: bool) -> CreateEmbed {
    let unchecked: Vec<u64> = check
        .staff
        .iter()
        .copied()
        .filter(|u| !check.checked.contains(u))
        .collect();

    let (title, description, label) = if closed {
        (
            "Staff Activity Check — Closed",
            "This activity check has ended.".to_string(),
            "Missed",
        )
    } else {
        (
            "Staff Activity Check",
            format!(
                "React to this message with ✅ before <t:{}:R> to be marked active.\nStaff who miss it receive a strike. {} strikes means a derank.",
                check.deadline,
                config::MAX_STRIKES
            ),
            "Unchecked",
        )
    };

    CreateEmbed::new()
        .title(title)
        .description(description)
        .colour(util::colour())
        .field(label, mentions(&unchecked), false)
        .field("Checked", mentions(&check.checked), false)
}

pub async fn command(h: &Handler, ctx: &Context, cmd: &CommandInteraction) {
    let Some(gid) = cmd.guild_id else { return };
    let opts = cmd.data.options();
    let Some((name, inner)) = util::sub(&opts) else { return };

    match name {
        "start" => {
            let channel = util::get_channel(inner, "channel").unwrap_or(cmd.channel_id);
            start(h, ctx, cmd, gid, channel).await;
        }
        "end" => {
            util::defer(ctx, cmd, true).await;
            match finalize(ctx, &h.store).await {
                Some((missed, deranked)) => {
                    util::edit(
                        ctx,
                        cmd,
                        format!("Activity check ended. {missed} missed, {} deranked.", deranked.len()),
                    )
                    .await
                }
                None => util::edit(ctx, cmd, "There is no active activity check.").await,
            }
        }
        "strikes" => {
            let Some(user) = util::get_user(inner, "user") else { return };
            let count = h
                .store
                .lock()
                .await
                .strikes
                .get(&user.id.get())
                .copied()
                .unwrap_or(0);
            util::reply(
                ctx,
                cmd,
                format!("**{}** has {count}/{} strikes.", user.name, config::MAX_STRIKES),
                true,
            )
            .await;
        }
        "clearstrikes" => {
            let Some(user) = util::get_user(inner, "user") else { return };
            {
                let mut store = h.store.lock().await;
                store.strikes.remove(&user.id.get());
                store.save();
            }
            util::reply(ctx, cmd, format!("Cleared strikes for **{}**.", user.name), true).await;
        }
        _ => {}
    }
}

async fn start(h: &Handler, ctx: &Context, cmd: &CommandInteraction, gid: GuildId, channel: ChannelId) {
    util::defer(ctx, cmd, true).await;

    let running = h.store.lock().await.activity.is_some();
    if running {
        util::edit(ctx, cmd, "An activity check is already running. Use `/activitycheck end` first.").await;
        return;
    }

    let role_ids = util::staff_role_ids(ctx, gid).await;
    let members = match util::all_members(ctx, gid).await {
        Ok(m) => m,
        Err(e) => {
            util::edit(ctx, cmd, format!("Failed to fetch members: {e}")).await;
            return;
        }
    };

    let staff: Vec<u64> = members
        .iter()
        .filter(|m| !m.user.bot && m.roles.iter().any(|r| role_ids.contains(r)))
        .map(|m| m.user.id.get())
        .collect();

    if staff.is_empty() {
        util::edit(ctx, cmd, "No staff members found. Check STAFF_ROLES in config.rs.").await;
        return;
    }

    let mut check = ActivityCheck {
        channel_id: channel.get(),
        message_id: 0,
        deadline: util::now() + config::ACTIVITY_CHECK_SECS,
        staff,
        checked: Vec::new(),
    };

    let pings = role_ids
        .iter()
        .map(|r| format!("<@&{r}>"))
        .collect::<Vec<_>>()
        .join(" ");

    let message = match channel
        .send_message(
            &ctx.http,
            CreateMessage::new().content(pings).embed(build_embed(&check, false)),
        )
        .await
    {
        Ok(m) => m,
        Err(e) => {
            util::edit(ctx, cmd, format!("Failed to post the activity check: {e}")).await;
            return;
        }
    };

    let _ = message.react(&ctx.http, '✅').await;

    check.message_id = message.id.get();
    let deadline = check.deadline;

    {
        let mut store = h.store.lock().await;
        store.activity = Some(check);
        store.save();
    }

    util::edit(
        ctx,
        cmd,
        format!("Activity check started in <#{channel}>. It ends <t:{deadline}:R>."),
    )
    .await;
}

pub async fn on_reaction(h: &Handler, ctx: &Context, reaction: Reaction) {
    let Some(user) = reaction.user_id else { return };

    let snapshot = {
        let mut store = h.store.lock().await;
        let Some(check) = store.activity.as_mut() else { return };

        if reaction.message_id.get() != check.message_id
            || !check.staff.contains(&user.get())
            || check.checked.contains(&user.get())
        {
            return;
        }

        check.checked.push(user.get());
        let snapshot = check.clone();
        store.save();
        snapshot
    };

    let _ = ChannelId::new(snapshot.channel_id)
        .edit_message(
            &ctx.http,
            MessageId::new(snapshot.message_id),
            EditMessage::new().embed(build_embed(&snapshot, false)),
        )
        .await;
}

pub async fn finalize(ctx: &Context, store: &Arc<Mutex<Store>>) -> Option<(usize, Vec<u64>)> {
    let check = {
        let mut guard = store.lock().await;
        let taken = guard.activity.take();
        guard.save();
        taken
    }?;

    let gid = GuildId::new(config::GUILD_ID);
    let missed: Vec<u64> = check
        .staff
        .iter()
        .copied()
        .filter(|u| !check.checked.contains(u))
        .collect();

    let role_ids: Vec<RoleId> = util::staff_role_ids(ctx, gid).await.into_iter().collect();
    let mut deranked: Vec<u64> = Vec::new();

    for uid in &missed {
        let strikes = {
            let mut guard = store.lock().await;
            let entry = guard.strikes.entry(*uid).or_insert(0);
            *entry += 1;
            let value = *entry;
            guard.save();
            value
        };

        let user = UserId::new(*uid);

        if strikes >= config::MAX_STRIKES {
            for role in &role_ids {
                let _ = ctx
                    .http
                    .remove_member_role(gid, user, *role, Some("Reached the maximum activity strikes"))
                    .await;
            }

            {
                let mut guard = store.lock().await;
                guard.strikes.remove(uid);
                guard.save();
            }

            deranked.push(*uid);

            util::dm(
                ctx,
                user,
                format!(
                    "You missed the 24 hour staff activity check and reached {} strikes. You have been deranked.",
                    config::MAX_STRIKES
                ),
            )
            .await;
        } else {
            util::dm(
                ctx,
                user,
                format!(
                    "You missed the 24 hour staff activity check. You now have {strikes}/{} strikes. At {} strikes you will be deranked.",
                    config::MAX_STRIKES,
                    config::MAX_STRIKES
                ),
            )
            .await;
        }
    }

    let _ = ChannelId::new(check.channel_id)
        .edit_message(
            &ctx.http,
            MessageId::new(check.message_id),
            EditMessage::new().embed(build_embed(&check, true)),
        )
        .await;

    let missed_list = if missed.is_empty() {
        "None".to_string()
    } else {
        missed.iter().map(|u| format!("<@{u}>")).collect::<Vec<_>>().join(" ")
    };
    let deranked_list = if deranked.is_empty() {
        "None".to_string()
    } else {
        deranked.iter().map(|u| format!("<@{u}>")).collect::<Vec<_>>().join(" ")
    };

    util::log(
        ctx,
        "Staff Activity Check Ended",
        format!(
            "**Checked:** {}/{}\n**Missed:** {missed_list}\n**Deranked:** {deranked_list}",
            check.checked.len(),
            check.staff.len()
        ),
    )
    .await;

    Some((missed.len(), deranked))
}

pub async fn watcher(ctx: Context, store: Arc<Mutex<Store>>) {
    loop {
        tokio::time::sleep(Duration::from_secs(30)).await;

        let due = store
            .lock()
            .await
            .activity
            .as_ref()
            .map(|a| a.deadline <= util::now())
            .unwrap_or(false);

        if due {
            let _ = finalize(&ctx, &store).await;
        }
    }
}
