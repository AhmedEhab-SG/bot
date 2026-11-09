use disaity::{Context, Error, poise::command, say};

use super::store::PrayerStore;

/// Shows where prayer times are posted in this server.
#[command(
    crate = "disaity::poise",
    slash_command,
    prefix_command,
    guild_only,
    required_bot_permissions = "SEND_MESSAGES | VIEW_CHANNEL"
)]
pub async fn status(ctx: Context<'_>) -> Result<(), Error> {
    let typing = ctx.defer_or_broadcast().await.ok().flatten();

    let guild_id = ctx
        .guild_id()
        .ok_or("must be in guild to use that command")?;

    let db = ctx
        .data()
        .db
        .as_ref()
        .ok_or("Subscriptions are not configured on this bot.")?;

    let Some(info) = PrayerStore::new(db.pool.clone()).get(guild_id).await? else {
        return Err(
            "⚠️ Prayer times aren't set up in this server. Use `prayer set` to start.".into(),
        );
    };

    // the role's name, not a mention, so checking doesn't ping anyone
    let role = info
        .role_id
        .and_then(|id| Some(ctx.guild()?.roles.get(&id)?.name.clone()))
        .map_or("no role".to_string(), |name| format!("the **{name}** role"));

    drop(typing);

    say!(
        ctx,
        format!(
            "🕌 Prayer times for **{}, {}** are posted in <#{}> and ping {role}.",
            info.city, info.country, info.channel_id
        )
    );

    Ok(())
}
