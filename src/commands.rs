use crate::{activity, admin, info, moderation, util, Handler};
use serenity::all::*;

fn required(name: &str) -> Option<Permissions> {
    match name {
        "kick" => Some(Permissions::KICK_MEMBERS),
        "ban" | "unban" => Some(Permissions::BAN_MEMBERS),
        "timeout" | "untimeout" | "warn" | "warns" | "clearwarns" => Some(Permissions::MODERATE_MEMBERS),
        "purge" => Some(Permissions::MANAGE_MESSAGES),
        "slowmode" => Some(Permissions::MANAGE_CHANNELS),
        "blockword" => Some(Permissions::MANAGE_GUILD),
        "panels" | "status" | "embed" | "verifycheck" | "activitycheck" => {
            Some(Permissions::ADMINISTRATOR)
        }
        _ => None,
    }
}

pub async fn dispatch(h: &Handler, ctx: &Context, cmd: &CommandInteraction) {
    if cmd.guild_id.is_none() {
        return;
    }

    let name = cmd.data.name.as_str();

    if let Some(perm) = required(name) {
        if !util::has_perm(cmd, perm) {
            util::reply(ctx, cmd, "You don't have permission to use this command.", true).await;
            return;
        }
    }

    match name {
        "ping" => info::ping(ctx, cmd).await,
        "botinfo" => info::botinfo(h, ctx, cmd).await,
        "serverinfo" => info::serverinfo(ctx, cmd).await,
        "userinfo" => info::userinfo(ctx, cmd).await,
        "avatar" => info::avatar(ctx, cmd).await,
        "banner" => info::banner(ctx, cmd).await,
        "roleinfo" => info::roleinfo(ctx, cmd).await,
        "kick" => moderation::kick(ctx, cmd).await,
        "ban" => moderation::ban(ctx, cmd).await,
        "unban" => moderation::unban(ctx, cmd).await,
        "timeout" => moderation::timeout(ctx, cmd).await,
        "untimeout" => moderation::untimeout(ctx, cmd).await,
        "warn" => moderation::warn(h, ctx, cmd).await,
        "warns" => moderation::warns(h, ctx, cmd).await,
        "clearwarns" => moderation::clearwarns(h, ctx, cmd).await,
        "purge" => moderation::purge(ctx, cmd).await,
        "slowmode" => moderation::slowmode(ctx, cmd).await,
        "blockword" => moderation::blockword(h, ctx, cmd).await,
        "panels" => admin::panels_cmd(h, ctx, cmd).await,
        "status" => admin::status(h, ctx, cmd).await,
        "embed" => admin::embed(ctx, cmd).await,
        "verifycheck" => admin::verifycheck(ctx, cmd).await,
        "activitycheck" => activity::command(h, ctx, cmd).await,
        _ => {}
    }
}
