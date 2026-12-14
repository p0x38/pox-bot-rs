use anyhow::{Context as _, Result};
use poise::serenity_prelude as serenity;
use tracing::info;

use crate::config::Config;

type BotError = anyhow::Error;
type CommandContext<'a> = poise::Context<'a, (), BotError>;

#[poise::command(slash_command)]
async fn ping(ctx: CommandContext<'_>) -> Result<()> {
    ctx.say("Pong!").await?;

    Ok(())
}

pub(crate) async fn run(config: Config) -> Result<()> {
    let intents = serenity::GatewayIntents::non_privileged();

    let framework = poise::Framework::<(), BotError>::builder()
        .options(poise::FrameworkOptions {
            commands: vec![ping()],
            ..Default::default()
        })
        .setup(|ctx, ready, framework| {
            let bot_name = ready.user.name.clone();
            let bot_id = ready.user.id;

            Box::pin(async move {
                poise::builtins::register_globally(ctx, &framework.options().commands)
                    .await
                    .context("Failed to register global application commands")?;

                info!(
                    bot = %bot_name,
                    user_id = %bot_id,
                    "Discord bot is ready"
                );

                Ok(())
            })
        })
        .build();

    let mut client = serenity::ClientBuilder::new(&config.discord_token, intents)
        .framework(framework)
        .await
        .context("Failed to create Discord client")?;

    let shard_manager = client.shard_manager.clone();

    info!("Starting Discord Gateway connection...");

    tokio::select! {
        result = client.start() => {
            result.context("Discord Gateway connection failed")?;
        }

        signal = tokio::signal::ctrl_c() => {
            signal.context("Failed to listen for Ctrl+C signal")?;

            info!("Shutdown signal received");

            shard_manager.shutdown_all().await;
        }
    }

    info!("Discord bot stopped");

    Ok(())
}
