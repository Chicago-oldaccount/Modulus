use crate::{config, util, Handler};
use serenity::all::*;
use std::time::Duration;

fn inspect(
    ctx: &Context,
    gid: GuildId,
    roles: &[RoleId],
    author: UserId,
) -> (bool, Option<UserId>) {
    match ctx.cache.guild(gid) {
        Some(guild) => {
            let exempt = guild.owner_id == author
                || roles.iter().any(|r| {
                    guild
                        .roles
                        .get(r)
                        .map(|role| {
                            config::STAFF_ROLES.contains(&role.name.as_str())
                                || role.permissions.contains(Permissions::ADMINISTRATOR)
                        })
                        .unwrap_or(false)
                });
            (exempt, Some(guild.owner_id))
        }
        None => (false, None),
    }
}

fn normalize(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .map(|c| match c {
            '0' => 'o',
            '1' => 'i',
            '3' => 'e',
            '4' => 'a',
            '5' => 's',
            '@' => 'a',
            '$' => 's',
            other => other,
        })
        .collect()
}

fn has_bad_word(content: &str, words: &[String]) -> bool {
    let normalized = normalize(content);
    let tokens: Vec<&str> = normalized
        .split(|c: char| !c.is_alphanumeric())
        .filter(|t| !t.is_empty())
        .collect();

    words.iter().any(|word| {
        let word = word.to_lowercase();
        tokens.iter().any(|token| *token == word)
    })
}

fn has_link(content: &str) -> bool {
    let lower = content.to_lowercase();
    [
        "http://",
        "https://",
        "www.",
        "discord.gg/",
        "discord.com/invite",
        "discordapp.com/invite",
    ]
    .iter()
    .any(|pattern| lower.contains(pattern))
}

pub async fn on_message(h: &Handler, ctx: &Context, msg: &Message) {
    if msg.author.bot {
        return;
    }
    let Some(gid) = msg.guild_id else { return };

    let roles: Vec<RoleId> = msg
        .member
        .as_ref()
        .map(|m| m.roles.clone())
        .unwrap_or_default();

    let (exempt, owner) = inspect(ctx, gid, &roles, msg.author.id);
    if exempt {
        return;
    }

    let mut protected: Vec<UserId> = config::PROTECTED_USER_IDS
        .iter()
        .filter(|n| **n > 0)
        .map(|n| UserId::new(*n))
        .collect();
    if let Some(owner) = owner {
        protected.push(owner);
    }

    let pings_protected = msg
        .mentions
        .iter()
        .any(|u| protected.contains(&u.id) && u.id != msg.author.id);

    let reason = if pings_protected {
        Some("pinging the founder or owner is not allowed")
    } else if has_link(&msg.content) {
        Some("links and invites are not allowed")
    } else {
        let words = h.store.lock().await.bad_words.clone();
        if has_bad_word(&msg.content, &words) {
            Some("that language is not allowed")
        } else {
            None
        }
    };

    let Some(reason) = reason else { return };

    let _ = msg.delete(&ctx.http).await;

    if let Ok(notice) = msg
        .channel_id
        .say(
            &ctx.http,
            format!("<@{}> your message was removed: {reason}.", msg.author.id),
        )
        .await
    {
        let http = ctx.http.clone();
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_secs(6)).await;
            let _ = notice.delete(&http).await;
        });
    }

    util::log(
        ctx,
        "AutoMod",
        format!(
            "**User:** <@{}> ({})\n**Channel:** <#{}>\n**Reason:** {reason}\n**Content:** {}",
            msg.author.id,
            msg.author.name,
            msg.channel_id,
            util::truncate(&msg.content, 500)
        ),
    )
    .await;
}
