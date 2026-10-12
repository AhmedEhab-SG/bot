mod add;
mod clear;
mod handler;
mod store;

use std::sync::Arc;

use disaity::{Data, Error, Handler, SubscriptionModule, poise::Command};

pub struct PrayerSubscription;

impl SubscriptionModule for PrayerSubscription {
    fn add(&self) -> Command<Data, Error> {
        add::prayer()
    }
    fn clear(&self) -> Command<Data, Error> {
        clear::clear_prayer()
    }
    fn handler(&self) -> Arc<dyn Handler> {
        Arc::new(handler::PrayerHandler)
    }
}
