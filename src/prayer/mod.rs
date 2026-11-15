mod clear;
mod handler;
mod set;
mod status;
mod store;

use std::sync::Arc;

use disaity::{Data, Error, Handler, SubscriptionModule, poise::Command};

pub struct PrayerSubscription;

impl SubscriptionModule for PrayerSubscription {
    fn name(&self) -> &'static str {
        "prayer"
    }
    fn set(&self) -> Command<Data, Error> {
        set::set()
    }
    fn clear(&self) -> Command<Data, Error> {
        clear::clear()
    }
    fn status(&self) -> Command<Data, Error> {
        status::status()
    }
    fn handlers(&self) -> Vec<Arc<dyn Handler>> {
        vec![Arc::new(handler::PrayerHandler)]
    }
}
