use crate::{config, panels, util, Handler};
use serenity::all::*;
use std::time::Duration;

async fn transcript(ctx: &Context, channel: ChannelId) -> String {
    let mut all: Vec<Message> = Vec::new();
    let mut before: Option<MessageId> = None;

    loop {
        let mut builder = GetMessages::new().limit(100);
        if let Some(id) = before {
            builder = builder.before(id);
        }

        let batch = match channel.messages(&ctx.http, builder).await {
            Ok(b) => b,
            Err(_) => break,
        };

        let count = batch.len();
        before = batch.last().map(|m| m.id);
        all.extend(batch);

        if count < 100 {
            break;
        }
    }

    all.reverse();

    let lines: Vec<String> = all
        .iter()
        .filter_map(|m| {
            let mut parts: Vec<String> = Vec::new();
            if !m.content.is_empty() {
                parts.push(m.content.clone());
            }
            for attachment in &m.attachments {
                parts.push(format!("[Attachment: {}]", attachment.url));
            }
            if parts.is_empty() {
                None
            } else {
                Some(format!("[{}] {}: {}", m.timestamp, m.author.name, parts.join(" ")))
            }
        })
        .collect();

    if lines.is_empty() {
        "No messages were sent in this ticket.".to_string()
    } else {
        lines.join("\n")
    }
}

pub async fn open(h: &Handler, ctx: &Context, c: &ComponentInteraction) {
    let Some(gid) = c.guild_id else { return };
    util::defer_component(ctx, c).await;

    let channels = gid.channels(&ctx.http).await.unwrap_or_default();
    let tag = format!("ticket:{}", c.user.id);

    if let Some(existing) = channels
        .values()
        .find(|ch| ch.topic.as_deref() == Some(tag.as_str()))
    {
        util::edit_component(
            ctx,
            c,
            format!("You already have an open ticket: <#{}>", existing.id),
        )
        .await;
        return;
    }

    let parent = channels
        .values()
        .find(|ch| {
            ch.kind == ChannelType::Text && ch.name.to_lowercase().contains(config::CH_TICKETS)
        })
        .and_then(|ch| ch.parent_id);

    let staff_roles = util::staff_role_ids(ctx, gid).await;

    let mut overwrites = vec![
        PermissionOverwrite {
            allow: Permissions::empty(),
            deny: Permissions::VIEW_CHANNEL,
            kind: PermissionOverwriteType::Role(RoleId::new(gid.get())),
        },
        PermissionOverwrite {
            allow: Permissions::VIEW_CHANNEL
                | Permissions::SEND_MESSAGES
                | Permissions::READ_MESSAGE_HISTORY
                | Permissions::ATTACH_FILES
                | Permissions::EMBED_LINKS,
            deny: Permissions::empty(),
            kind: PermissionOverwriteType::Member(c.user.id),
        },
    ];

    for role in staff_roles {
        overwrites.push(PermissionOverwrite {
            allow: Permissions::VIEW_CHANNEL
                | Permissions::SEND_MESSAGES
                | Permissions::READ_MESSAGE_HISTORY
                | Permissions::MANAGE_MESSAGES,
            deny: Permissions::empty(),
            kind: PermissionOverwriteType::Role(role),
        });
    }

    let username: String = c
        .user
        .name
        .to_lowercase()
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric())
        .take(12)
        .collect();
    let username = if username.is_empty() {
        "user".to_string()
    } else {
        username
    };

    let mut builder = CreateChannel::new(format!("╰──┃ticket-{username}"))
        .kind(ChannelType::Text)
        .topic(tag)
        .permissions(overwrites);

    if let Some(parent) = parent {
        builder = builder.category(parent);
    }

    let channel = match gid.create_channel(&ctx.http, builder).await {
        Ok(ch) => ch,
        Err(e) => {
            util::edit_component(ctx, c, format!("Failed to create the ticket: {e}")).await;
            return;
        }
    };

    let _ = h
        .api
        .send_v2(channel.id.get(), vec![panels::ticket_control(c.user.id.get())])
        .await;

    util::edit_component(ctx, c, format!("Ticket created: <#{}>", channel.id)).await;
}

pub async fn close(h: &Handler, ctx: &Context, c: &ComponentInteraction) {
    util::defer_component(ctx, c).await;

    let channel = c.channel_id;
    let (topic, name) = match channel.to_channel(&ctx.http).await {
        Ok(found) => found
            .guild()
            .map(|g| (g.topic.unwrap_or_default(), g.name))
            .unwrap_or_default(),
        Err(_) => (String::new(), String::new()),
    };

    let opener = topic
        .strip_prefix("ticket:")
        .and_then(|s| s.parse::<u64>().ok())
        .filter(|n| *n > 0);

    let Some(opener) = opener else {
        util::edit_component(ctx, c, "This is not a ticket channel.").await;
        return;
    };

    let text = transcript(ctx, channel).await;
    let file_name = format!("transcript-{}.txt", channel.get());

    let dm_message = CreateMessage::new()
        .content("Your support ticket was closed. Here is your transcript.")
        .add_file(CreateAttachment::bytes(text.clone().into_bytes(), file_name.clone()));
    let dm_ok = util::dm_message(ctx, UserId::new(opener), dm_message).await;

    let _ = h
        .api
        .send_v2(
            config::LOG_CHANNEL_ID,
            vec![panels::ticket_closed(&name, opener, c.user.id.get(), dm_ok)],
        )
        .await;

    let _ = ChannelId::new(config::LOG_CHANNEL_ID)
        .send_message(
            &ctx.http,
            CreateMessage::new().add_file(CreateAttachment::bytes(text.into_bytes(), file_name)),
        )
        .await;

    let dm_note = if dm_ok { "delivered" } else { "failed, their DMs are closed" };
    util::edit_component(
        ctx,
        c,
        format!("Transcript sent (DM {dm_note}). Closing ticket in 3 seconds..."),
    )
    .await;

    tokio::time::sleep(Duration::from_secs(3)).await;
    let _ = channel.delete(&ctx.http).await;
}
