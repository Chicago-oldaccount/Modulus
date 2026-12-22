use crate::{store::WarnEntry, util, Handler};
use serenity::all::*;

fn reason_of(opts: &[ResolvedOption<'_>]) -> String {
    util::get_str(opts, "reason").unwrap_or_else(|| "No reason provided".to_string())
}

async fn check_target(
    ctx: &Context,
    gid: GuildId,
    cmd: &CommandInteraction,
    target: UserId,
) -> Result<(), String> {
    let bot_id = ctx.cache.current_user().id;

    if target == bot_id {
        return Err("I can't do that to myself.".to_string());
    }
    if target == cmd.user.id {
        return Err("You can't do that to yourself.".to_string());
    }

    let invoker = cmd
        .member
        .as_ref()
        .ok_or_else(|| "Could not read your member data.".to_string())?;
    let guild = gid
        .to_partial_guild(&ctx.http)
        .await
        .map_err(|e| e.to_string())?;

    if target == guild.owner_id {
        return Err("You can't target the server owner.".to_string());
    }
    if cmd.user.id == guild.owner_id {
        return Ok(());
    }

    let top = |roles: &[RoleId]| -> u16 {
        roles
            .iter()
            .filter_map(|r| guild.roles.get(r))
            .map(|r| r.position)
            .max()
            .unwrap_or(0)
    };

    let invoker_top = top(&invoker.roles);
    let target_top = match gid.member(&ctx.http, target).await {
        Ok(member) => top(&member.roles),
        Err(_) => 0,
    };

    if target_top >= invoker_top {
        return Err("That member's top role is equal to or higher than yours.".to_string());
    }

    Ok(())
}

pub async fn kick(ctx: &Context, cmd: &CommandInteraction) {
    let Some(gid) = cmd.guild_id else { return };
    let opts = cmd.data.options();
    let Some(user) = util::get_user(&opts, "user") else { return };
    let reason = reason_of(&opts);

    if let Err(e) = check_target(ctx, gid, cmd, user.id).await {
        util::reply(ctx, cmd, e, true).await;
        return;
    }

    util::dm(ctx, user.id, format!("You were kicked from the server. Reason: {reason}")).await;

    match gid.kick_with_reason(&ctx.http, user.id, &reason).await {
        Ok(_) => {
            util::reply(ctx, cmd, format!("Kicked **{}**. Reason: {reason}", user.name), false).await;
            util::log(
                ctx,
                "Member Kicked",
                format!(
                    "**User:** <@{}> ({})\n**Moderator:** <@{}>\n**Reason:** {reason}",
                    user.id, user.name, cmd.user.id
                ),
            )
            .await;
        }
        Err(e) => util::reply(ctx, cmd, format!("Failed to kick: {e}"), true).await,
    }
}

pub async fn ban(ctx: &Context, cmd: &CommandInteraction) {
    let Some(gid) = cmd.guild_id else { return };
    let opts = cmd.data.options();
    let Some(user) = util::get_user(&opts, "user") else { return };
    let reason = reason_of(&opts);
    let days = util::get_int(&opts, "delete_days").unwrap_or(0).clamp(0, 7) as u8;

    if let Err(e) = check_target(ctx, gid, cmd, user.id).await {
        util::reply(ctx, cmd, e, true).await;
        return;
    }

    util::dm(ctx, user.id, format!("You were banned from the server. Reason: {reason}")).await;

    match gid.ban_with_reason(&ctx.http, user.id, days, &reason).await {
        Ok(_) => {
            util::reply(ctx, cmd, format!("Banned **{}**. Reason: {reason}", user.name), false).await;
            util::log(
                ctx,
                "Member Banned",
                format!(
                    "**User:** <@{}> ({})\n**Moderator:** <@{}>\n**Reason:** {reason}",
                    user.id, user.name, cmd.user.id
                ),
            )
            .await;
        }
        Err(e) => util::reply(ctx, cmd, format!("Failed to ban: {e}"), true).await,
    }
}

pub async fn unban(ctx: &Context, cmd: &CommandInteraction) {
    let Some(gid) = cmd.guild_id else { return };
    let opts = cmd.data.options();
    let reason = reason_of(&opts);

    let id = util::get_str(&opts, "user_id")
        .and_then(|s| s.trim().parse::<u64>().ok())
        .filter(|n| *n > 0);

    let Some(id) = id else {
        util::reply(ctx, cmd, "Provide a valid user ID.", true).await;
        return;
    };

    match gid.unban(&ctx.http, UserId::new(id)).await {
        Ok(_) => {
            util::reply(ctx, cmd, format!("Unbanned <@{id}>."), false).await;
            util::log(
                ctx,
                "Member Unbanned",
                format!("**User:** <@{id}>\n**Moderator:** <@{}>\n**Reason:** {reason}", cmd.user.id),
            )
            .await;
        }
        Err(e) => util::reply(ctx, cmd, format!("Failed to unban: {e}"), true).await,
    }
}

pub async fn timeout(ctx: &Context, cmd: &CommandInteraction) {
    let Some(gid) = cmd.guild_id else { return };
    let opts = cmd.data.options();
    let Some(user) = util::get_user(&opts, "user") else { return };
    let minutes = util::get_int(&opts, "minutes").unwrap_or(10).clamp(1, 40320);
    let reason = reason_of(&opts);

    if let Err(e) = check_target(ctx, gid, cmd, user.id).await {
        util::reply(ctx, cmd, e, true).await;
        return;
    }

    let until = Timestamp::from_unix_timestamp(util::now() + minutes * 60)
        .unwrap_or_else(|_| Timestamp::now());

    let builder = EditMember::new()
        .disable_communication_until_datetime(until)
        .audit_log_reason(&reason);

    match gid.edit_member(&ctx.http, user.id, builder).await {
        Ok(_) => {
            util::dm(
                ctx,
                user.id,
                format!("You were timed out for {minutes} minute(s). Reason: {reason}"),
            )
            .await;
            util::reply(
                ctx,
                cmd,
                format!("Timed out **{}** for {minutes} minute(s). Reason: {reason}", user.name),
                false,
            )
            .await;
            util::log(
                ctx,
                "Member Timed Out",
                format!(
                    "**User:** <@{}> ({})\n**Duration:** {minutes} minute(s)\n**Moderator:** <@{}>\n**Reason:** {reason}",
                    user.id, user.name, cmd.user.id
                ),
            )
            .await;
        }
        Err(e) => util::reply(ctx, cmd, format!("Failed to time out: {e}"), true).await,
    }
}

pub async fn untimeout(ctx: &Context, cmd: &CommandInteraction) {
    let Some(gid) = cmd.guild_id else { return };
    let opts = cmd.data.options();
    let Some(user) = util::get_user(&opts, "user") else { return };

    match gid
        .edit_member(&ctx.http, user.id, EditMember::new().enable_communication())
        .await
    {
        Ok(_) => {
            util::reply(ctx, cmd, format!("Removed the timeout from **{}**.", user.name), false).await;
            util::log(
                ctx,
                "Timeout Removed",
                format!("**User:** <@{}>\n**Moderator:** <@{}>", user.id, cmd.user.id),
            )
            .await;
        }
        Err(e) => util::reply(ctx, cmd, format!("Failed to remove timeout: {e}"), true).await,
    }
}

pub async fn warn(h: &Handler, ctx: &Context, cmd: &CommandInteraction) {
    let opts = cmd.data.options();
    let Some(user) = util::get_user(&opts, "user") else { return };
    let reason = reason_of(&opts);

    if user.bot {
        util::reply(ctx, cmd, "You can't warn a bot.", true).await;
        return;
    }

    let total = {
        let mut store = h.store.lock().await;
        let list = store.warns.entry(user.id.get()).or_default();
        list.push(WarnEntry {
            moderator: cmd.user.id.get(),
            reason: reason.clone(),
            time: util::now(),
        });
        let total = list.len();
        store.save();
        total
    };

    let delivered = util::dm(
        ctx,
        user.id,
        format!("You received a warning (#{total}). Reason: {reason}"),
    )
    .await;

    let note = if delivered { "" } else { " (could not DM them)" };
    util::reply(
        ctx,
        cmd,
        format!("Warned **{}**{note}. They now have {total} warning(s).", user.name),
        false,
    )
    .await;

    util::log(
        ctx,
        "Member Warned",
        format!(
            "**User:** <@{}> ({})\n**Moderator:** <@{}>\n**Total warnings:** {total}\n**Reason:** {reason}",
            user.id, user.name, cmd.user.id
        ),
    )
    .await;
}

pub async fn warns(h: &Handler, ctx: &Context, cmd: &CommandInteraction) {
    let opts = cmd.data.options();
    let Some(user) = util::get_user(&opts, "user") else { return };

    let list = h
        .store
        .lock()
        .await
        .warns
        .get(&user.id.get())
        .cloned()
        .unwrap_or_default();

    if list.is_empty() {
        util::reply(ctx, cmd, format!("**{}** has no warnings.", user.name), true).await;
        return;
    }

    let lines: Vec<String> = list
        .iter()
        .enumerate()
        .map(|(i, w)| {
            format!(
                "`#{}` {} — <@{}> <t:{}:R>",
                i + 1,
                w.reason,
                w.moderator,
                w.time
            )
        })
        .collect();

    let embed = CreateEmbed::new()
        .title(format!("Warnings for {}", user.name))
        .description(util::truncate(&lines.join("\n"), 4000))
        .colour(util::colour());

    util::reply_embed(ctx, cmd, embed, true).await;
}

pub async fn clearwarns(h: &Handler, ctx: &Context, cmd: &CommandInteraction) {
    let opts = cmd.data.options();
    let Some(user) = util::get_user(&opts, "user") else { return };

    let removed = {
        let mut store = h.store.lock().await;
        let removed = store.warns.remove(&user.id.get()).map(|v| v.len()).unwrap_or(0);
        store.save();
        removed
    };

    util::reply(
        ctx,
        cmd,
        format!("Cleared {removed} warning(s) for **{}**.", user.name),
        false,
    )
    .await;
}

pub async fn purge(ctx: &Context, cmd: &CommandInteraction) {
    let opts = cmd.data.options();
    let amount = util::get_int(&opts, "amount").unwrap_or(10).clamp(1, 100) as u8;

    util::defer(ctx, cmd, true).await;

    let messages = match cmd
        .channel_id
        .messages(&ctx.http, GetMessages::new().limit(amount))
        .await
    {
        Ok(m) => m,
        Err(e) => {
            util::edit(ctx, cmd, format!("Failed to fetch messages: {e}")).await;
            return;
        }
    };

    let mut deleted = 0;
    for message in &messages {
        if message.delete(&ctx.http).await.is_ok() {
            deleted += 1;
        }
    }

    util::edit(ctx, cmd, format!("Deleted {deleted} message(s).")).await;
}

pub async fn slowmode(ctx: &Context, cmd: &CommandInteraction) {
    let opts = cmd.data.options();
    let seconds = util::get_int(&opts, "seconds").unwrap_or(0).clamp(0, 21600) as u16;

    match cmd
        .channel_id
        .edit(&ctx.http, EditChannel::new().rate_limit_per_user(seconds))
        .await
    {
        Ok(_) => {
            let text = if seconds == 0 {
                "Slowmode disabled.".to_string()
            } else {
                format!("Slowmode set to {seconds} second(s).")
            };
            util::reply(ctx, cmd, text, false).await;
        }
        Err(e) => util::reply(ctx, cmd, format!("Failed to set slowmode: {e}"), true).await,
    }
}

pub async fn blockword(h: &Handler, ctx: &Context, cmd: &CommandInteraction) {
    let opts = cmd.data.options();
    let Some((name, inner)) = util::sub(&opts) else { return };

    match name {
        "add" => {
            let Some(word) = util::get_str(inner, "word") else { return };
            let word = word.trim().to_lowercase();
            {
                let mut store = h.store.lock().await;
                if !store.bad_words.contains(&word) {
                    store.bad_words.push(word.clone());
                    store.save();
                }
            }
            util::reply(ctx, cmd, format!("Blocked `{word}`."), true).await;
        }
        "remove" => {
            let Some(word) = util::get_str(inner, "word") else { return };
            let word = word.trim().to_lowercase();
            {
                let mut store = h.store.lock().await;
                store.bad_words.retain(|w| *w != word);
                store.save();
            }
            util::reply(ctx, cmd, format!("Unblocked `{word}`."), true).await;
        }
        "list" => {
            let words = h.store.lock().await.bad_words.clone();
            let text = if words.is_empty() {
                "No blocked words.".to_string()
            } else {
                words
                    .iter()
                    .map(|w| format!("`{w}`"))
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            util::reply(ctx, cmd, util::truncate(&text, 1900), true).await;
        }
        _ => {}
    }
}
