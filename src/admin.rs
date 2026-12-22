use crate::{config, panels, util, Handler};
use serenity::all::*;
use std::collections::HashMap;
use std::time::{Duration, Instant};

pub async fn gather(h: &Handler, ctx: &Context) -> panels::StatusInfo {
    let gid = GuildId::new(config::GUILD_ID);

    let start = Instant::now();
    let members = gid
        .to_partial_guild_with_counts(&ctx.http)
        .await
        .ok()
        .and_then(|g| g.approximate_member_count)
        .unwrap_or(0);
    let latency_ms = start.elapsed().as_millis();

    let channels = gid.channels(&ctx.http).await.unwrap_or_default();
    let roles = gid.roles(&ctx.http).await.map(|r| r.len()).unwrap_or(0);
    let open_tickets = channels
        .values()
        .filter(|c| c.topic.as_deref().map(|t| t.starts_with("ticket:")).unwrap_or(false))
        .count();

    panels::StatusInfo {
        uptime: util::fmt_uptime(h.started.elapsed().as_secs()),
        latency_ms,
        members,
        channels: channels.len(),
        roles,
        open_tickets,
        updated: util::now(),
    }
}

pub async fn post_status(h: &Handler, ctx: &Context) -> Result<(), String> {
    let info = gather(h, ctx).await;
    let components = vec![panels::status(&info)];

    let existing = h.store.lock().await.status_message;
    if let Some((channel, message)) = existing {
        if h.api.edit_v2(channel, message, components.clone()).await.is_ok() {
            return Ok(());
        }
    }

    let id = h.api.send_v2(config::STATUS_CHANNEL_ID, components).await?;

    let mut store = h.store.lock().await;
    store.status_message = Some((config::STATUS_CHANNEL_ID, id));
    store.save();
    Ok(())
}

pub async fn status(h: &Handler, ctx: &Context, cmd: &CommandInteraction) {
    util::defer(ctx, cmd, true).await;

    match post_status(h, ctx).await {
        Ok(_) => {
            util::edit(ctx, cmd, format!("Status posted in <#{}>.", config::STATUS_CHANNEL_ID)).await
        }
        Err(e) => util::edit(ctx, cmd, format!("Failed to post status: {}", util::truncate(&e, 300))).await,
    }
}

pub async fn panels_cmd(h: &Handler, ctx: &Context, cmd: &CommandInteraction) {
    let Some(gid) = cmd.guild_id else { return };
    util::defer(ctx, cmd, true).await;

    let channels = gid.channels(&ctx.http).await.unwrap_or_default();
    let targets = vec![
        (config::CH_RULES, panels::rules()),
        (config::CH_ROLES, panels::roles()),
        (config::CH_FAQ, panels::faq()),
        (config::CH_TICKETS, panels::tickets()),
    ];

    let mut done: Vec<String> = Vec::new();
    let mut problems: Vec<String> = Vec::new();

    for (slug, panel) in targets {
        let found = channels
            .values()
            .find(|c| c.kind == ChannelType::Text && c.name.to_lowercase().contains(slug));

        match found {
            Some(channel) => match h.api.send_v2(channel.id.get(), vec![panel]).await {
                Ok(_) => done.push(format!("<#{}>", channel.id)),
                Err(e) => problems.push(format!("{slug}: {}", util::truncate(&e, 120))),
            },
            None => problems.push(format!("{slug}: channel not found")),
        }
    }

    match post_status(h, ctx).await {
        Ok(_) => done.push(format!("<#{}>", config::STATUS_CHANNEL_ID)),
        Err(e) => problems.push(format!("status: {}", util::truncate(&e, 120))),
    }

    let mut summary = format!(
        "Posted to: {}",
        if done.is_empty() { "None".to_string() } else { done.join(", ") }
    );
    if !problems.is_empty() {
        summary.push_str(&format!("\nProblems:\n{}", problems.join("\n")));
    }

    util::edit(ctx, cmd, summary).await;
}

pub async fn embed(ctx: &Context, cmd: &CommandInteraction) {
    let opts = cmd.data.options();
    let channel = util::get_channel(&opts, "channel").unwrap_or(cmd.channel_id);

    let modal = CreateModal::new(format!("embed:{}", channel.get()), "Embed Sender").components(vec![
        CreateActionRow::InputText(
            CreateInputText::new(InputTextStyle::Short, "Title", "title")
                .required(false)
                .max_length(256),
        ),
        CreateActionRow::InputText(
            CreateInputText::new(InputTextStyle::Paragraph, "Description", "description")
                .required(true)
                .max_length(3500),
        ),
        CreateActionRow::InputText(
            CreateInputText::new(InputTextStyle::Short, "Image URL", "image")
                .required(false)
                .placeholder("https://..."),
        ),
        CreateActionRow::InputText(
            CreateInputText::new(InputTextStyle::Short, "Link button (Label | URL)", "button")
                .required(false)
                .placeholder("Join Discord | https://discord.gg/..."),
        ),
        CreateActionRow::InputText(
            CreateInputText::new(InputTextStyle::Short, "Accent color (hex)", "color")
                .required(false)
                .placeholder("5865F2"),
        ),
    ]);

    let _ = cmd
        .create_response(&ctx.http, CreateInteractionResponse::Modal(modal))
        .await;
}

pub async fn embed_modal(h: &Handler, ctx: &Context, m: &ModalInteraction) {
    let Some(target) = m
        .data
        .custom_id
        .strip_prefix("embed:")
        .and_then(|s| s.parse::<u64>().ok())
        .filter(|n| *n > 0)
    else {
        return;
    };

    let _ = m
        .create_response(
            &ctx.http,
            CreateInteractionResponse::Defer(CreateInteractionResponseMessage::new().ephemeral(true)),
        )
        .await;

    let allowed = m
        .member
        .as_ref()
        .and_then(|x| x.permissions)
        .map(|p| p.contains(Permissions::ADMINISTRATOR))
        .unwrap_or(false);

    if !allowed {
        let _ = m
            .edit_response(&ctx.http, EditInteractionResponse::new().content("No permission."))
            .await;
        return;
    }

    let mut fields: HashMap<String, String> = HashMap::new();
    for row in &m.data.components {
        for component in &row.components {
            if let ActionRowComponent::InputText(input) = component {
                let value: Option<String> = input.value.clone().into();
                fields.insert(input.custom_id.clone(), value.unwrap_or_default());
            }
        }
    }

    let get = |key: &str| fields.get(key).map(|v| v.trim().to_string()).unwrap_or_default();

    let title = get("title");
    let description = get("description");
    let image = get("image");
    let button = get("button");
    let color = get("color");

    let image = if image.starts_with("http") { Some(image) } else { None };

    let button_spec = button.split_once('|').and_then(|(label, url)| {
        let label = label.trim().to_string();
        let url = url.trim().to_string();
        if !label.is_empty() && url.starts_with("http") {
            Some((label, url))
        } else {
            None
        }
    });

    let accent = u32::from_str_radix(color.trim_start_matches('#'), 16).ok();

    let panel = panels::custom(
        &title,
        &description,
        image.as_deref(),
        button_spec.as_ref().map(|(l, u)| (l.as_str(), u.as_str())),
        accent,
    );

    let result = h.api.send_v2(target, vec![panel]).await;

    let text = match result {
        Ok(_) => format!("Sent to <#{target}>."),
        Err(e) => format!("Failed to send: {}", util::truncate(&e, 300)),
    };

    let _ = m
        .edit_response(&ctx.http, EditInteractionResponse::new().content(text))
        .await;
}

pub async fn verifycheck(ctx: &Context, cmd: &CommandInteraction) {
    let Some(gid) = cmd.guild_id else { return };
    let opts = cmd.data.options();
    let confirm = util::get_bool(&opts, "confirm").unwrap_or(false);

    util::defer(ctx, cmd, true).await;

    let Some(member_role) = util::find_role(ctx, gid, config::ROLE_MEMBER).await else {
        util::edit(
            ctx,
            cmd,
            format!("Role \"{}\" was not found on this server.", config::ROLE_MEMBER),
        )
        .await;
        return;
    };

    let guild = match gid.to_partial_guild(&ctx.http).await {
        Ok(g) => g,
        Err(e) => {
            util::edit(ctx, cmd, format!("Failed to fetch the server: {e}")).await;
            return;
        }
    };

    let members = match util::all_members(ctx, gid).await {
        Ok(m) => m,
        Err(e) => {
            util::edit(ctx, cmd, format!("Failed to fetch members: {e}")).await;
            return;
        }
    };

    let targets: Vec<&Member> = members
        .iter()
        .filter(|m| {
            if m.user.bot || m.user.id == guild.owner_id || m.roles.contains(&member_role.id) {
                return false;
            }
            !m.roles.iter().any(|r| {
                guild
                    .roles
                    .get(r)
                    .map(|role| {
                        role.permissions.contains(Permissions::ADMINISTRATOR)
                            || config::STAFF_ROLES.contains(&role.name.as_str())
                    })
                    .unwrap_or(false)
            })
        })
        .collect();

    if targets.is_empty() {
        util::edit(ctx, cmd, "Everyone already has the Member role.").await;
        return;
    }

    if !confirm {
        let preview = targets
            .iter()
            .take(20)
            .map(|m| format!("<@{}>", m.user.id))
            .collect::<Vec<_>>()
            .join(" ");
        let extra = if targets.len() > 20 {
            format!(" and {} more", targets.len() - 20)
        } else {
            String::new()
        };
        util::edit(
            ctx,
            cmd,
            format!(
                "{} member(s) do not have the **{}** role: {preview}{extra}\n\nRun again with `confirm: True` to DM each a fresh invite and kick them.",
                targets.len(),
                config::ROLE_MEMBER
            ),
        )
        .await;
        return;
    }

    let channels = gid.channels(&ctx.http).await.unwrap_or_default();
    let invite_channel = channels
        .values()
        .find(|c| c.kind == ChannelType::Text && c.name.to_lowercase().contains(config::CH_RULES))
        .or_else(|| channels.values().find(|c| c.kind == ChannelType::Text))
        .map(|c| c.id);

    let Some(invite_channel) = invite_channel else {
        util::edit(ctx, cmd, "No text channel found to create invites in.").await;
        return;
    };

    let mut kicked = 0;
    let mut failed: Vec<String> = Vec::new();

    for member in targets {
        let id = member.user.id;

        let invite = match invite_channel
            .create_invite(
                &ctx.http,
                CreateInvite::new().max_age(604800).max_uses(1).unique(true),
            )
            .await
        {
            Ok(i) => i,
            Err(e) => {
                failed.push(format!("<@{id}> (invite failed: {})", util::truncate(&e.to_string(), 60)));
                continue;
            }
        };

        let sent = util::dm(
            ctx,
            id,
            format!(
                "You were removed from the server because you did not accept the rules. Rejoin here, then read and accept the rules to get access: {}",
                invite.url()
            ),
        )
        .await;

        if !sent {
            failed.push(format!("<@{id}> (DMs closed, not kicked)"));
            continue;
        }

        match gid
            .kick_with_reason(&ctx.http, id, "Did not accept the rules (Member role check)")
            .await
        {
            Ok(_) => kicked += 1,
            Err(e) => failed.push(format!("<@{id}> (kick failed: {})", util::truncate(&e.to_string(), 60))),
        }

        tokio::time::sleep(Duration::from_millis(500)).await;
    }

    let mut summary = format!("Kicked {kicked} member(s) and sent each a new invite.");
    if !failed.is_empty() {
        let shown = failed.iter().take(15).cloned().collect::<Vec<_>>().join("\n");
        summary.push_str(&format!("\nSkipped or failed ({}):\n{shown}", failed.len()));
    }

    util::edit(ctx, cmd, util::truncate(&summary, 1900)).await;

    util::log(
        ctx,
        "Member Role Check",
        format!("**Run by:** <@{}>\n**Kicked:** {kicked}\n**Skipped or failed:** {}", cmd.user.id, failed.len()),
    )
    .await;
}
