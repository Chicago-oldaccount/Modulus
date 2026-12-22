mod activity;
mod admin;
mod api;
mod automod;
mod commands;
mod components;
mod config;
mod info;
mod moderation;
mod panels;
mod register;
mod store;
mod tickets;
mod util;

use serenity::all::*;
use serenity::async_trait;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Instant;
use tokio::sync::Mutex;

pub struct Handler {
    pub api: api::Api,
    pub store: Arc<Mutex<store::Store>>,
    pub started: Instant,
    pub watcher_started: AtomicBool,
}

#[async_trait]
impl EventHandler for Handler {
    async fn ready(&self, ctx: Context, ready: Ready) {
        println!("{} is online", ready.user.name);

        let gid = GuildId::new(config::GUILD_ID);
        match gid.set_commands(&ctx.http, register::all()).await {
            Ok(commands) => println!("Registered {} commands", commands.len()),
            Err(e) => eprintln!("Failed to register commands: {e:?}"),
        }

        if !self.watcher_started.swap(true, Ordering::SeqCst) {
            tokio::spawn(activity::watcher(ctx.clone(), self.store.clone()));
        }
    }

    async fn interaction_create(&self, ctx: Context, interaction: Interaction) {
        match interaction {
            Interaction::Command(cmd) => commands::dispatch(self, &ctx, &cmd).await,
            Interaction::Component(component) => components::handle(self, &ctx, &component).await,
            Interaction::Modal(modal) => admin::embed_modal(self, &ctx, &modal).await,
            _ => {}
        }
    }

    async fn message(&self, ctx: Context, msg: Message) {
        automod::on_message(self, &ctx, &msg).await;
    }

    async fn reaction_add(&self, ctx: Context, reaction: Reaction) {
        activity::on_reaction(self, &ctx, reaction).await;
    }
}

#[tokio::main]
async fn main() {
    let token = std::env::var("DISCORD_TOKEN").unwrap_or_else(|_| config::TOKEN.to_string());

    let intents = GatewayIntents::GUILDS
        | GatewayIntents::GUILD_MEMBERS
        | GatewayIntents::GUILD_MESSAGES
        | GatewayIntents::GUILD_MESSAGE_REACTIONS
        | GatewayIntents::MESSAGE_CONTENT;

    let handler = Handler {
        api: api::Api::new(&token),
        store: Arc::new(Mutex::new(store::Store::load())),
        started: Instant::now(),
        watcher_started: AtomicBool::new(false),
    };

    let mut client = Client::builder(&token, intents)
        .event_handler(handler)
        .await
        .expect("Failed to create client");

    if let Err(e) = client.start().await {
        eprintln!("Client error: {e:?}");
    }
}
