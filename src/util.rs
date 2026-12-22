use crate::config;
use serenity::all::*;
use std::collections::HashSet;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

pub fn truncate(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        text.to_string()
    } else {
        let cut: String = text.chars().take(max.saturating_sub(3)).collect();
        format!("{cut}...")
    }
}

pub fn colour() -> Colour {
    Colour::new(0x2b2d31)
}

pub fn fmt_uptime(secs: u64) -> String {
    let days = secs / 86400;
    let hours = (secs % 86400) / 3600;
    let minutes = (secs % 3600) / 60;
    let seconds = secs % 60;

    if days > 0 {
        format!("{days}d {hours}h {minutes}m")
    } else if hours > 0 {
        format!("{hours}h {minutes}m {seconds}s")
    } else {
        format!("{minutes}m {seconds}s")
    }
}

pub async fn reply(
    ctx: &Context,
    cmd: &CommandInteraction,
    content: impl Into<String>,
    ephemeral: bool,
) {
    let message = CreateInteractionResponseMessage::new()
        .content(content)
        .ephemeral(ephemeral);
    let _ = cmd
        .create_response(&ctx.http, CreateInteractionResponse::Message(message))
        .await;
}

pub async fn reply_embed(
    ctx: &Context,
    cmd: &CommandInteraction,
    embed: CreateEmbed,
    ephemeral: bool,
) {
    let message = CreateInteractionResponseMessage::new()
        .embed(embed)
        .ephemeral(ephemeral);
    let _ = cmd
        .create_response(&ctx.http, CreateInteractionResponse::Message(message))
        .await;
}

pub async fn defer(ctx: &Context, cmd: &CommandInteraction, ephemeral: bool) {
    let message = CreateInteractionResponseMessage::new().ephemeral(ephemeral);
    let _ = cmd
        .create_response(&ctx.http, CreateInteractionResponse::Defer(message))
        .await;
}

pub async fn edit(ctx: &Context, cmd: &CommandInteraction, content: impl Into<String>) {
    let _ = cmd
        .edit_response(&ctx.http, EditInteractionResponse::new().content(content))
        .await;
}

pub async fn edit_embed(ctx: &Context, cmd: &CommandInteraction, embed: CreateEmbed) {
    let _ = cmd
        .edit_response(&ctx.http, EditInteractionResponse::new().embed(embed))
        .await;
}

pub async fn edit_component(
    ctx: &Context,
    component: &ComponentInteraction,
    content: impl Into<String>,
) {
    let _ = component
        .edit_response(&ctx.http, EditInteractionResponse::new().content(content))
        .await;
}

pub async fn defer_component(ctx: &Context, component: &ComponentInteraction) {
    let message = CreateInteractionResponseMessage::new().ephemeral(true);
    let _ = component
        .create_response(&ctx.http, CreateInteractionResponse::Defer(message))
        .await;
}

pub fn has_perm(cmd: &CommandInteraction, perm: Permissions) -> bool {
    cmd.member
        .as_ref()
        .and_then(|m| m.permissions)
        .map(|p| p.contains(Permissions::ADMINISTRATOR) || p.contains(perm))
        .unwrap_or(false)
}

pub fn get_user(opts: &[ResolvedOption<'_>], name: &str) -> Option<User> {
    opts.iter().find(|o| o.name == name).and_then(|o| match &o.value {
        ResolvedValue::User(user, _) => Some((**user).clone()),
        _ => None,
    })
}

pub fn get_str(opts: &[ResolvedOption<'_>], name: &str) -> Option<String> {
    opts.iter().find(|o| o.name == name).and_then(|o| match &o.value {
        ResolvedValue::String(value) => Some(value.to_string()),
        _ => None,
    })
}

pub fn get_int(opts: &[ResolvedOption<'_>], name: &str) -> Option<i64> {
    opts.iter().find(|o| o.name == name).and_then(|o| match &o.value {
        ResolvedValue::Integer(value) => Some(*value),
        _ => None,
    })
}

pub fn get_bool(opts: &[ResolvedOption<'_>], name: &str) -> Option<bool> {
    opts.iter().find(|o| o.name == name).and_then(|o| match &o.value {
        ResolvedValue::Boolean(value) => Some(*value),
        _ => None,
    })
}

pub fn get_channel(opts: &[ResolvedOption<'_>], name: &str) -> Option<ChannelId> {
    opts.iter().find(|o| o.name == name).and_then(|o| match &o.value {
        ResolvedValue::Channel(channel) => Some(channel.id),
        _ => None,
    })
}

pub fn get_role(opts: &[ResolvedOption<'_>], name: &str) -> Option<Role> {
    opts.iter().find(|o| o.name == name).and_then(|o| match &o.value {
        ResolvedValue::Role(role) => Some((**role).clone()),
        _ => None,
    })
}

pub fn sub<'a, 'b>(
    opts: &'b [ResolvedOption<'a>],
) -> Option<(&'b str, &'b [ResolvedOption<'a>])> {
    let first = opts.first()?;
    match &first.value {
        ResolvedValue::SubCommand(inner) => Some((first.name, inner.as_slice())),
        _ => None,
    }
}

pub async fn all_members(ctx: &Context, gid: GuildId) -> Result<Vec<Member>, String> {
    let mut out: Vec<Member> = Vec::new();
    let mut after: Option<UserId> = None;

    loop {
        let batch = gid
            .members(&ctx.http, Some(1000), after)
            .await
            .map_err(|e| e.to_string())?;
        let count = batch.len();
        after = batch.last().map(|m| m.user.id);
        out.extend(batch);
        if count < 1000 {
            break;
        }
    }

    Ok(out)
}

pub async fn find_role(ctx: &Context, gid: GuildId, name: &str) -> Option<Role> {
    let roles = gid.roles(&ctx.http).await.ok()?;
    roles.into_values().find(|r| r.name == name)
}

pub async fn staff_role_ids(ctx: &Context, gid: GuildId) -> HashSet<RoleId> {
    gid.roles(&ctx.http)
        .await
        .map(|roles| {
            roles
                .values()
                .filter(|r| config::STAFF_ROLES.contains(&r.name.as_str()))
                .map(|r| r.id)
                .collect()
        })
        .unwrap_or_default()
}

pub async fn dm(ctx: &Context, user: UserId, content: impl Into<String>) -> bool {
    match user.create_dm_channel(&ctx.http).await {
        Ok(channel) => channel.id.say(&ctx.http, content).await.is_ok(),
        Err(_) => false,
    }
}

pub async fn dm_message(ctx: &Context, user: UserId, message: CreateMessage) -> bool {
    match user.create_dm_channel(&ctx.http).await {
        Ok(channel) => channel.id.send_message(&ctx.http, message).await.is_ok(),
        Err(_) => false,
    }
}

pub async fn log(ctx: &Context, title: &str, description: String) {
    let embed = CreateEmbed::new()
        .title(title)
        .description(truncate(&description, 4000))
        .colour(colour())
        .timestamp(Timestamp::now());
    let _ = ChannelId::new(config::LOG_CHANNEL_ID)
        .send_message(&ctx.http, CreateMessage::new().embed(embed))
        .await;
}
