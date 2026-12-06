mod prayer;

use std::path::Path;

use disaity::{Env, FreeGamesSubscription, StatusHandler, WelcomeHandler, prelude::*, tokio};

use prayer::PrayerSubscription;

#[tokio::main(crate = "disaity::tokio")]
async fn main() -> Result<(), Error> {
    let info_path = Path::new("config/info.toml");

    let data = DataBuilder::new()
        .with_config(
            ConfigBuilder::new()
                .with_persona(Persona::new(Preset::Beatrice))
                .with_info(
                    Info::new()
                        .with_prefix("-")
                        .from_file_over(info_path)
                        .expect("failed to load config/info.toml"),
                )
                .build(),
        )
        .build()
        .await?;

    let client = Client::new()
        .with_tracing()
        .with_commands(Commands::new().with_categories([
            Category::Music,
            Category::Chat,
            Category::Other,
        ]))
        .with_handlers(Handlers::new().with(StatusHandler).with(WelcomeHandler))
        .with_subscriptions(
            Subscriptions::new()
                .with(PrayerSubscription)
                .with(FreeGamesSubscription),
        )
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
        .with_commands(Commands::new().with_categories([
            Category::Manage,
            Category::Chat,
            Category::Other,
        ]))
        .with_handler(StatusHandler)
        .with_data(data_alt);

    let handle_emilia = tokio::spawn(client.run());
    let handle_rem = tokio::spawn(client_alt.run());

    let (thread_emilia, thread_rem) = tokio::try_join!(handle_emilia, handle_rem)?;
    thread_emilia?;
    thread_rem?;

    Ok(())
}
