use serenity::all::*;

fn opt(kind: CommandOptionType, name: &str, desc: &str, required: bool) -> CreateCommandOption {
    CreateCommandOption::new(kind, name, desc).required(required)
}

fn sub(name: &str, desc: &str) -> CreateCommandOption {
    CreateCommandOption::new(CommandOptionType::SubCommand, name, desc)
}

fn command(name: &str, desc: &str, perm: Option<Permissions>) -> CreateCommand {
    let base = CreateCommand::new(name).description(desc);
    match perm {
        Some(p) => base.default_member_permissions(p),
        None => base,
    }
}

pub fn all() -> Vec<CreateCommand> {
    use CommandOptionType as T;

    vec![
        command("ping", "Show the bot latency", None),
        command("botinfo", "Show information about the bot", None),
        command("serverinfo", "Show information about this server", None),
        command("userinfo", "Show information about a user", None)
            .add_option(opt(T::User, "user", "User to look up", false)),
        command("avatar", "View a user's avatar", None)
            .add_option(opt(T::User, "user", "User to view", false)),
        command("banner", "View a user's banner", None)
            .add_option(opt(T::User, "user", "User to view", false)),
        command("roleinfo", "Show information about a role", None)
            .add_option(opt(T::Role, "role", "Role to look up", true)),
        command("kick", "Kick a member", Some(Permissions::KICK_MEMBERS))
            .add_option(opt(T::User, "user", "Member to kick", true))
            .add_option(opt(T::String, "reason", "Reason", false)),
        command("ban", "Ban a member", Some(Permissions::BAN_MEMBERS))
            .add_option(opt(T::User, "user", "User to ban", true))
            .add_option(opt(T::String, "reason", "Reason", false))
            .add_option(opt(T::Integer, "delete_days", "Days of messages to delete (0-7)", false)),
        command("unban", "Unban a user", Some(Permissions::BAN_MEMBERS))
            .add_option(opt(T::String, "user_id", "ID of the user to unban", true))
            .add_option(opt(T::String, "reason", "Reason", false)),
        command("timeout", "Timeout a member", Some(Permissions::MODERATE_MEMBERS))
            .add_option(opt(T::User, "user", "Member to timeout", true))
            .add_option(opt(T::Integer, "minutes", "Duration in minutes", true))
            .add_option(opt(T::String, "reason", "Reason", false)),
        command("untimeout", "Remove a member's timeout", Some(Permissions::MODERATE_MEMBERS))
            .add_option(opt(T::User, "user", "Member to untimeout", true)),
        command("warn", "Warn a member", Some(Permissions::MODERATE_MEMBERS))
            .add_option(opt(T::User, "user", "Member to warn", true))
            .add_option(opt(T::String, "reason", "Reason", true)),
        command("warns", "View a member's warnings", Some(Permissions::MODERATE_MEMBERS))
            .add_option(opt(T::User, "user", "Member to check", true)),
        command("clearwarns", "Clear a member's warnings", Some(Permissions::MODERATE_MEMBERS))
            .add_option(opt(T::User, "user", "Member to clear", true)),
        command("purge", "Delete recent messages in this channel", Some(Permissions::MANAGE_MESSAGES))
            .add_option(opt(T::Integer, "amount", "Number of messages (1-100)", true)),
        command("slowmode", "Set slowmode for this channel", Some(Permissions::MANAGE_CHANNELS))
            .add_option(opt(T::Integer, "seconds", "Seconds between messages (0 to disable)", true)),
        command("blockword", "Manage the blocked words list", Some(Permissions::MANAGE_GUILD))
            .add_option(sub("add", "Block a word").add_sub_option(opt(T::String, "word", "Word to block", true)))
            .add_option(sub("remove", "Unblock a word").add_sub_option(opt(T::String, "word", "Word to unblock", true)))
            .add_option(sub("list", "List blocked words")),
        command("panels", "Deploy the server panels", Some(Permissions::ADMINISTRATOR)),
        command("status", "Post or update the status panel", Some(Permissions::ADMINISTRATOR)),
        command("embed", "Send a Components V2 embed with the bot", Some(Permissions::ADMINISTRATOR))
            .add_option(opt(T::Channel, "channel", "Channel to send to (defaults to this one)", false)),
        command(
            "verifycheck",
            "Kick members without the Member role and DM them a new invite",
            Some(Permissions::ADMINISTRATOR),
        )
        .add_option(opt(T::Boolean, "confirm", "Actually kick (otherwise just preview)", false)),
        command("activitycheck", "Manage the staff activity check", Some(Permissions::ADMINISTRATOR))
            .add_option(
                sub("start", "Start a 24 hour staff activity check")
                    .add_sub_option(opt(T::Channel, "channel", "Channel to post in", false)),
            )
            .add_option(sub("end", "End the active check now"))
            .add_option(
                sub("strikes", "View a staff member's strikes")
                    .add_sub_option(opt(T::User, "user", "Staff member", true)),
            )
            .add_option(
                sub("clearstrikes", "Clear a staff member's strikes")
                    .add_sub_option(opt(T::User, "user", "Staff member", true)),
            ),
    ]
}
