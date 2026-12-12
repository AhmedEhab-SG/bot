mod prayer;

use std::path::Path;

use disaity::{prelude::*, tokio};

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
                        .from_file_over(info_path)
                        .expect("failed to load config/info.toml"),
                )
                .build(),
        )
        .build()
        .await?;

    Client::new()
        .with_tracing()
        .with_commands(Commands::all())
        .with_handlers(Handlers::all())
        .with_subscriptions(Subscriptions::all().with(PrayerSubscription))
        .with_data(data)
        .run()
        .await
}
