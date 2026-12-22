use crate::{util, Handler};
use serenity::all::*;
use std::time::Instant;

pub async fn ping(ctx: &Context, cmd: &CommandInteraction) {
    let start = Instant::now();
    util::defer(ctx, cmd, false).await;
    let ms = start.elapsed().as_millis();
    util::edit(ctx, cmd, format!("Pong! `{ms}ms`")).await;
}

pub async fn botinfo(h: &Handler, ctx: &Context, cmd: &CommandInteraction) {
    let guilds = ctx.cache.guild_count();
    let name = ctx.cache.current_user().name.clone();

    let embed = CreateEmbed::new()
        .title(name)
        .colour(util::colour())
        .field("Uptime", util::fmt_uptime(h.started.elapsed().as_secs()), true)
        .field("Servers", guilds.to_string(), true)
        .field("Version", env!("CARGO_PKG_VERSION"), true)
        .field("Language", "Rust (serenity)", true);

    util::reply_embed(ctx, cmd, embed, false).await;
}

pub async fn serverinfo(ctx: &Context, cmd: &CommandInteraction) {
    let Some(gid) = cmd.guild_id else { return };
    util::defer(ctx, cmd, false).await;

    let guild = match gid.to_partial_guild_with_counts(&ctx.http).await {
        Ok(g) => g,
        Err(e) => {
            util::edit(ctx, cmd, format!("Failed to fetch server info: {e}")).await;
            return;
        }
    };

    let channels = gid.channels(&ctx.http).await.unwrap_or_default();
    let text = channels.values().filter(|c| c.kind == ChannelType::Text).count();
    let voice = channels.values().filter(|c| c.kind == ChannelType::Voice).count();
    let categories = channels
        .values()
        .filter(|c| c.kind == ChannelType::Category)
        .count();

    let mut embed = CreateEmbed::new()
        .title(guild.name.clone())
        .colour(util::colour())
        .field("Owner", format!("<@{}>", guild.owner_id), true)
        .field(
            "Created",
            format!("<t:{}:R>", gid.created_at().unix_timestamp()),
            true,
        )
        .field("ID", gid.to_string(), true)
        .field(
            "Members",
            guild.approximate_member_count.unwrap_or(0).to_string(),
            true,
        )
        .field("Roles", guild.roles.len().to_string(), true)
        .field("Emojis", guild.emojis.len().to_string(), true)
        .field(
            "Channels",
            format!("{text} text, {voice} voice, {categories} categories"),
            false,
        )
        .field(
            "Boosts",
            format!(
                "{} ({:?})",
                guild.premium_subscription_count.unwrap_or(0),
                guild.premium_tier
            ),
            true,
        )
        .field(
            "Verification",
            format!("{:?}", guild.verification_level),
            true,
        );

    if let Some(icon) = guild.icon_url() {
        embed = embed.thumbnail(icon);
    }

    util::edit_embed(ctx, cmd, embed).await;
}

pub async fn userinfo(ctx: &Context, cmd: &CommandInteraction) {
    let Some(gid) = cmd.guild_id else { return };
    let opts = cmd.data.options();
    let user = util::get_user(&opts, "user").unwrap_or_else(|| cmd.user.clone());
    util::defer(ctx, cmd, false).await;

    let member = gid.member(&ctx.http, user.id).await.ok();

    let mut embed = CreateEmbed::new()
        .title(user.name.clone())
        .colour(util::colour())
        .thumbnail(user.face())
        .field("ID", user.id.to_string(), true)
        .field(
            "Created",
            format!("<t:{}:R>", user.id.created_at().unix_timestamp()),
            true,
        )
        .field("Bot", if user.bot { "Yes" } else { "No" }, true);

    if let Some(display) = &user.global_name {
        embed = embed.field("Display Name", display.clone(), true);
    }

    if let Some(member) = &member {
        if let Some(nick) = &member.nick {
            embed = embed.field("Nickname", nick.clone(), true);
        }
        if let Some(joined) = member.joined_at {
            embed = embed.field("Joined", format!("<t:{}:R>", joined.unix_timestamp()), true);
        }
        if let Some(boost) = member.premium_since {
            embed = embed.field(
                "Boosting Since",
                format!("<t:{}:R>", boost.unix_timestamp()),
                true,
            );
        }
        if !member.roles.is_empty() {
            let roles = member
                .roles
                .iter()
                .map(|r| format!("<@&{r}>"))
                .collect::<Vec<_>>()
                .join(" ");
            embed = embed.field(
                format!("Roles ({})", member.roles.len()),
                util::truncate(&roles, 1000),
                false,
            );
        }
    }

    util::edit_embed(ctx, cmd, embed).await;
}

pub async fn avatar(ctx: &Context, cmd: &CommandInteraction) {
    let Some(gid) = cmd.guild_id else { return };
    let opts = cmd.data.options();
    let user = util::get_user(&opts, "user").unwrap_or_else(|| cmd.user.clone());
    util::defer(ctx, cmd, false).await;

    let member = gid.member(&ctx.http, user.id).await.ok();
    let global = user.face();
    let server = member.as_ref().and_then(|m| m.avatar_url());

    let mut description = format!("[Global avatar]({global})");
    let mut image = global.clone();

    if let Some(url) = server {
        description.push_str(&format!(" | [Server avatar]({url})"));
        image = url;
    }

    let embed = CreateEmbed::new()
        .title(format!("{}'s avatar", user.name))
        .description(description)
        .image(image)
        .colour(util::colour());

    util::edit_embed(ctx, cmd, embed).await;
}

pub async fn banner(ctx: &Context, cmd: &CommandInteraction) {
    let opts = cmd.data.options();
    let user = util::get_user(&opts, "user").unwrap_or_else(|| cmd.user.clone());
    util::defer(ctx, cmd, false).await;

    let full = match ctx.http.get_user(user.id).await {
        Ok(u) => u,
        Err(e) => {
            util::edit(ctx, cmd, format!("Failed to fetch user: {e}")).await;
            return;
        }
    };

    match full.banner_url() {
        Some(url) => {
            let embed = CreateEmbed::new()
                .title(format!("{}'s banner", user.name))
                .image(url)
                .colour(util::colour());
            util::edit_embed(ctx, cmd, embed).await;
        }
        None => {
            util::edit(ctx, cmd, format!("**{}** has no banner.", user.name)).await;
        }
    }
}

pub async fn roleinfo(ctx: &Context, cmd: &CommandInteraction) {
    let opts = cmd.data.options();
    let Some(role) = util::get_role(&opts, "role") else { return };

    let permissions = role.permissions.get_permission_names();
    let shown = if permissions.is_empty() {
        "None".to_string()
    } else {
        util::truncate(&permissions.join(", "), 1000)
    };

    let embed = CreateEmbed::new()
        .title(role.name.clone())
        .colour(role.colour)
        .field("ID", role.id.to_string(), true)
        .field("Colour", format!("#{:06x}", role.colour.0), true)
        .field("Position", role.position.to_string(), true)
        .field("Hoisted", if role.hoist { "Yes" } else { "No" }, true)
        .field("Mentionable", if role.mentionable { "Yes" } else { "No" }, true)
        .field("Managed", if role.managed { "Yes" } else { "No" }, true)
        .field(
            "Created",
            format!("<t:{}:R>", role.id.created_at().unix_timestamp()),
            true,
        )
        .field("Permissions", shown, false);

    util::reply_embed(ctx, cmd, embed, false).await;
}
