use serde_json::{json, Value};

pub struct StatusInfo {
    pub uptime: String,
    pub latency_ms: u128,
    pub members: u64,
    pub channels: usize,
    pub roles: usize,
    pub open_tickets: usize,
    pub updated: i64,
}

fn text(content: &str) -> Value {
    json!({ "type": 10, "content": content })
}

fn separator() -> Value {
    json!({ "type": 14, "divider": true, "spacing": 1 })
}

fn button(id: &str, label: &str) -> Value {
    json!({ "type": 2, "style": 2, "custom_id": id, "label": label })
}

fn link_button(label: &str, url: &str) -> Value {
    json!({ "type": 2, "style": 5, "label": label, "url": url })
}

fn row(buttons: Vec<Value>) -> Value {
    json!({ "type": 1, "components": buttons })
}

fn container(children: Vec<Value>, accent: Option<u32>) -> Value {
    let mut value = json!({ "type": 17, "components": children });
    if let Some(color) = accent {
        value["accent_color"] = json!(color);
    }
    value
}

pub fn rules() -> Value {
    container(
        vec![
            text(&[
                "## MODULUS // SERVER RULES",
                "Read and accept the guidelines below to unlock full access to the community and modding channels.",
            ]
            .join("\n")),
            separator(),
            text(&[
                "**01. Platform Compliance**",
                "Follow Discord Terms of Service and Community Guidelines at all times. No malware, token loggers, cracked clients, or illegal tools.",
                "",
                "**02. Respect & Conduct**",
                "No harassment, hate speech, doxxing, or targeted drama. Keep technical debates constructive.",
                "",
                "**03. Clean Channels**",
                "Post Java mods, Bedrock add-ons, crash logs, and support questions in their dedicated channels.",
                "",
                "**04. Safe Downloads & Code**",
                "Only share verified source code, open-source repositories, and clean builds. Obfuscated binaries without source review will be removed.",
                "",
                "**05. No Spam or Unsolicited Ads**",
                "Do not spam pings, flood chats, or advertise unrelated servers and paid services without staff approval.",
                "",
                "**06. No Links or Pinging the Founder**",
                "Links and server invites are blocked. Do not ping the founder or owner.",
            ]
            .join("\n")),
            separator(),
            row(vec![button("modulus_verify", "Accept & Verify")]),
        ],
        None,
    )
}

pub fn roles() -> Value {
    container(
        vec![
            text(&[
                "## MODULUS // SELF-ASSIGN ROLES",
                "Select your Minecraft edition and notification preferences below. Click a button again to remove the role.",
            ]
            .join("\n")),
            separator(),
            text(&[
                "**Platform Editions**",
                "`Java Edition` — Fabric, Forge, NeoForge, and JVM client development",
                "`Bedrock Edition` — Scripting APIs, behavior/resource packs, and add-ons",
                "",
                "**Notification Pings**",
                "`Release Ping` — Notified when stable Modulus builds and mods drop",
                "`Beta Ping` — Notified when experimental builds open for testing",
            ]
            .join("\n")),
            separator(),
            row(vec![
                button("role_java", "Java Edition"),
                button("role_bedrock", "Bedrock Edition"),
                button("role_release", "Release Ping"),
                button("role_beta", "Beta Ping"),
            ]),
        ],
        None,
    )
}

pub fn faq() -> Value {
    container(
        vec![
            text(&[
                "## MODULUS // FREQUENTLY ASKED QUESTIONS",
                "Quick answers about Modulus, Minecraft modding support, and contributing.",
            ]
            .join("\n")),
            separator(),
            text(&[
                "**What is Modulus?**",
                "Modulus is a development hub focused on custom Rust clients, modular plugin engines, and Minecraft Java & Bedrock modding.",
                "",
                "**Where do I get help with crashes or code?**",
                "Post stack traces in `crash-logs` or ask scripting and loader questions in `dev-help`.",
                "",
                "**Can I showcase my own Minecraft mods or add-ons?**",
                "Yes — share your builds, screenshots, and open-source repositories in `mod-showcase`.",
            ]
            .join("\n")),
        ],
        None,
    )
}

pub fn tickets() -> Value {
    container(
        vec![
            text(&[
                "## MODULUS // SUPPORT & TICKETS",
                "Need private assistance with a build, bug report, collaboration, or moderation issue? Open a private ticket below.",
                "",
                "**Keep your DMs enabled.** A transcript of your ticket is sent to your DMs when it is closed.",
            ]
            .join("\n")),
            separator(),
            row(vec![button("ticket_open", "Open Ticket")]),
        ],
        None,
    )
}

pub fn ticket_control(user_id: u64) -> Value {
    container(
        vec![
            text(&format!(
                "## PRIVATE SUPPORT TICKET\nOpened by <@{user_id}>. Describe your issue, crash log, or inquiry clearly so staff can assist you.\n\n**Important:** Keep your **Direct Messages enabled** for this server. When the ticket is closed, a transcript is sent to your DMs. If your DMs are closed, you will not receive it."
            )),
            separator(),
            row(vec![button("ticket_close", "Close Ticket")]),
        ],
        None,
    )
}

pub fn ticket_closed(channel_name: &str, opener: u64, closer: u64, dm_ok: bool) -> Value {
    let dm = if dm_ok { "Delivered" } else { "Failed (DMs closed)" };
    container(
        vec![text(&format!(
            "## TICKET CLOSED\n**Channel:** #{channel_name}\n**Opened by:** <@{opener}>\n**Closed by:** <@{closer}>\n**DM transcript:** {dm}"
        ))],
        None,
    )
}

pub fn status(info: &StatusInfo) -> Value {
    container(
        vec![
            text("## MODULUS // PROJECT STATUS\nLive overview of active Modulus builds, engines, and modding toolchains."),
            separator(),
            text(&[
                "**Modulus Core & Client:** `ACTIVE DEVELOPMENT`",
                "**Plugin Engine & APIs:** `OPERATIONAL`",
                "**Minecraft Java Tooling:** `SUPPORTED`",
                "**Minecraft Bedrock Add-ons:** `SUPPORTED`",
            ]
            .join("\n")),
            separator(),
            text(&format!(
                "**Bot Uptime:** `{}`\n**API Latency:** `{}ms`\n**Members:** `{}`\n**Channels:** `{}`\n**Roles:** `{}`\n**Open Tickets:** `{}`\n**Last Refreshed:** <t:{}:R>",
                info.uptime, info.latency_ms, info.members, info.channels, info.roles, info.open_tickets, info.updated
            )),
            separator(),
            row(vec![button("status_refresh", "Refresh")]),
        ],
        None,
    )
}

pub fn custom(
    title: &str,
    description: &str,
    image: Option<&str>,
    button_spec: Option<(&str, &str)>,
    color: Option<u32>,
) -> Value {
    let head = if title.is_empty() {
        description.to_string()
    } else {
        format!("## {title}\n{description}")
    };

    let mut children = vec![text(&head)];

    if let Some(url) = image {
        children.push(json!({ "type": 12, "items": [{ "media": { "url": url } }] }));
    }

    if let Some((label, url)) = button_spec {
        children.push(separator());
        children.push(row(vec![link_button(label, url)]));
    }

    container(children, color)
}
