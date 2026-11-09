mod prayer;

use std::{
    path::Path,
    sync::atomic::{AtomicU64, Ordering},
};

use disaity::{
    AiAccess, Env, FreeGamesSubscription, StatusHandler, WelcomeHandler, commands::Check,
    core::CommandMeta, poise::command, prelude::*, tokio,
};

use prayer::PrayerSubscription;

static PINGS: AtomicU64 = AtomicU64::new(0);

#[command(
    crate = "disaity::poise",
    slash_command,
    prefix_command,
    rename = "ping",
    aliases("pg"),
    category = "fun",
    guild_only,
    broadcast_typing,
    required_bot_permissions = "SEND_MESSAGES | VIEW_CHANNEL | CONNECT",
    check = "Check::dm_with_auth",
    custom_data = "CommandMeta::new().ai(AiAccess::General)"
)]
pub async fn ping(ctx: Context<'_>) -> Result<(), Error> {
    let typing = ctx.defer_or_broadcast().await.ok().flatten();

    // use can use call to take any actions
    // let call = ctx.utils().get_or_join_voice().await?;

    let count = PINGS.fetch_add(1, Ordering::Relaxed) + 1;

    say!(ctx, format!("Pong #{count}"));

    drop(typing);

    Ok(())
}

#[tokio::main(crate = "disaity::tokio")]
async fn main() -> Result<(), Error> {
    Binaries::ensure().await?;

    let info_path = Path::new("config/info.toml");

    let data = DataBuilder::new()
        .with_config(
            ConfigBuilder::new()
                .with_persona(Persona::new(Preset::Emilia))
                .with_info(
                    Info::new()
                        .from_file_over(info_path)
                        .expect("failed to load config/info.toml"),
                )
                .build(),
        )
        .build()
        .await?;

    let client = Client::new()
        .with_tracing()
        .with_feature(Commands::music())
        .with_feature(Commands::chat())
        .with_feature(Commands::other())
        .with_raw_commands([ping()])
        .with_handler(WelcomeHandler)
        .with_handler(StatusHandler)
        .with_subscription(PrayerSubscription)
        .with_subscription(FreeGamesSubscription)
        .with_data(data);

    let data_alt = DataBuilder::new()
        .with_config(
            ConfigBuilder::new()
                .with_env(Env::new().with_client_token("CLIENT_TOKEN_ALT"))
                .with_info(
                    Info::new()
                        .with_prefix("~")
                        .from_file_over(info_path)
                        .expect("failed to load config/info.toml"),
                )
                .with_persona(Persona::new(Preset::Rem))
                .build(),
        )
        .build()
        .await?;

    let client_alt = Client::new()
        .with_tracing()
        .with_feature(Commands::manage())
        .with_feature(Commands::chat())
        .with_feature(Commands::other())
        .with_handler(StatusHandler)
        .with_data(data_alt);

    let handle_emilia = tokio::spawn(client.run());
    let handle_rem = tokio::spawn(client_alt.run());

    let (thread_emilia, thread_rem) = tokio::try_join!(handle_emilia, handle_rem)?;
    thread_emilia?;
    thread_rem?;

    Ok(())
}
