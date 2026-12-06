use std::{collections::HashMap, time::Duration};

use chrono::{Local, Timelike};

use disaity::{
    Error, Handler, HandlerCtx,
    reqwest::Client,
    serde::Deserialize,
    serenity::{
        all::{Context as SerenityContext, CreateMessage},
        async_trait,
        builder::CreateAllowedMentions,
    },
    tokio,
};

use crate::prayer::store::PrayerStore;

pub struct PrayerHandler;

#[async_trait]
impl Handler for PrayerHandler {
    async fn setup(&self, ctx: &HandlerCtx<'_>) -> Result<(), Error> {
        // Same Arc the `prayer` command mutates → runtime subs reach the loop.
        let Some(db) = ctx.data.db.as_ref() else {
            return Ok(());
        };
        let prayer = PrayerStore::new(db.pool.clone());
        prayer.init().await?;
        start_prayer_loop(ctx.serenity.clone(), prayer, ctx.data.http.clone());
        Ok(())
    }
}

#[derive(Deserialize)]
#[serde(crate = "disaity::serde")]
struct AladhanResponse {
    data: PrayerData,
}

#[derive(Deserialize)]
#[serde(crate = "disaity::serde")]
struct PrayerData {
    timings: HashMap<String, String>,
}

fn start_prayer_loop(ctx: SerenityContext, prayer: PrayerStore, http: Client) {
    tokio::spawn(async move {
        let mut last_notified_minute = 99;

        loop {
            let now = Local::now();
            let current_minute = now.minute();

            if current_minute != last_notified_minute {
                let current_time_str = now.format("%H:%M").to_string();
                let subscriptions = prayer.get_all().await.unwrap_or_default();

                for sub in subscriptions {
                    let url = format!(
                        "https://api.aladhan.com/v1/timingsByCity?city={}&country={}&method=5",
                        sub.city, sub.country
                    );

                    if let Ok(res) = http.get(&url).send().await
                        && let Ok(json) = res.json::<AladhanResponse>().await
                    {
                        let timings = json.data.timings;
                        let prayers_to_check = ["Fajr", "Dhuhr", "Asr", "Maghrib", "Isha"];

                        for prayer in prayers_to_check {
                            if let Some(prayer_time) = timings.get(prayer) {
                                let clean_prayer_time =
                                    prayer_time.split_whitespace().next().unwrap_or("");

                                if clean_prayer_time == current_time_str {
                                    last_notified_minute = current_minute;

                                    let mention_prefix = match sub.role_id {
                                        Some(role_id) => format!("<@&{}> ", role_id),
                                        None => String::new(),
                                    };

                                    let text_content = format!(
                                        "{}🕌 **It's time for {}** in {}, {}!**",
                                        mention_prefix, prayer, sub.city, sub.country
                                    );

                                    let mut message_payload =
                                        CreateMessage::new().content(text_content);

                                    if let Some(role_id) = sub.role_id {
                                        let allowed_mentions =
                                            CreateAllowedMentions::new().roles(vec![role_id]);
                                        message_payload =
                                            message_payload.allowed_mentions(allowed_mentions);
                                    }

                                    sub.channel_id
                                        .send_message(&ctx.http, message_payload)
                                        .await
                                        .ok();
                                }
                            }
                        }
                    }
                }
            }

            tokio::time::sleep(Duration::from_secs(30)).await;
        }
    });
}
