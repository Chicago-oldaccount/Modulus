use crate::{admin, config, panels, tickets, util, Handler};
use serenity::all::*;

pub async fn handle(h: &Handler, ctx: &Context, c: &ComponentInteraction) {
    match c.data.custom_id.as_str() {
        "modulus_verify" => verify(ctx, c).await,
        "role_java" => toggle(ctx, c, config::ROLE_JAVA).await,
        "role_bedrock" => toggle(ctx, c, config::ROLE_BEDROCK).await,
        "role_release" => toggle(ctx, c, config::ROLE_RELEASE).await,
        "role_beta" => toggle(ctx, c, config::ROLE_BETA).await,
        "ticket_open" => tickets::open(h, ctx, c).await,
        "ticket_close" => tickets::close(h, ctx, c).await,
        "status_refresh" => refresh(h, ctx, c).await,
        _ => {}
    }
}

async fn verify(ctx: &Context, c: &ComponentInteraction) {
    let Some(gid) = c.guild_id else { return };
    util::defer_component(ctx, c).await;

    let Some(role) = util::find_role(ctx, gid, config::ROLE_MEMBER).await else {
        util::edit_component(
            ctx,
            c,
            format!("Role \"{}\" was not found on this server.", config::ROLE_MEMBER),
        )
        .await;
        return;
    };

    let already = c
        .member
        .as_ref()
        .map(|m| m.roles.contains(&role.id))
        .unwrap_or(false);

    if already {
        util::edit_component(ctx, c, "You are already verified.").await;
        return;
    }

    match ctx
        .http
        .add_member_role(gid, c.user.id, role.id, Some("Accepted the rules"))
        .await
    {
        Ok(_) => {
            util::edit_component(
                ctx,
                c,
                format!("Verified — the **{}** role has been assigned.", role.name),
            )
            .await
        }
        Err(e) => util::edit_component(ctx, c, format!("Failed to assign the role: {e}")).await,
    }
}

async fn toggle(ctx: &Context, c: &ComponentInteraction, role_name: &str) {
    let Some(gid) = c.guild_id else { return };
    util::defer_component(ctx, c).await;

    let Some(role) = util::find_role(ctx, gid, role_name).await else {
        util::edit_component(ctx, c, format!("Role \"{role_name}\" was not found on this server.")).await;
        return;
    };

    let has = c
        .member
        .as_ref()
        .map(|m| m.roles.contains(&role.id))
        .unwrap_or(false);

    if has {
        match ctx
            .http
            .remove_member_role(gid, c.user.id, role.id, Some("Self-assigned role"))
            .await
        {
            Ok(_) => util::edit_component(ctx, c, format!("Removed **{}**.", role.name)).await,
            Err(e) => util::edit_component(ctx, c, format!("Failed to remove the role: {e}")).await,
        }
    } else {
        match ctx
            .http
            .add_member_role(gid, c.user.id, role.id, Some("Self-assigned role"))
            .await
        {
            Ok(_) => util::edit_component(ctx, c, format!("Added **{}**.", role.name)).await,
            Err(e) => util::edit_component(ctx, c, format!("Failed to add the role: {e}")).await,
        }
    }
}

async fn refresh(h: &Handler, ctx: &Context, c: &ComponentInteraction) {
    let _ = c
        .create_response(&ctx.http, CreateInteractionResponse::Acknowledge)
        .await;

    let info = admin::gather(h, ctx).await;
    let _ = h
        .api
        .edit_v2(c.channel_id.get(), c.message.id.get(), vec![panels::status(&info)])
        .await;
}
