use poise::serenity_prelude as serenity;
use poise::serenity_prelude::{FullEvent, Member, RoleId, UserId};
use std::collections::HashSet;
use std::sync::Arc;
use tokio::sync::Mutex;
use std::time::Duration;

struct Data {
    collected_messages: Arc<Mutex<HashSet<UserId>>>
} // todo

type Error = Box<dyn std::error::Error + Send + Sync>;
type Context<'a> = poise::Context<'a, Data, Error>;

#[poise::command(slash_command, prefix_command)]
async fn test(ctx: Context<'_>) -> Result<(), Error> {
    ctx.say("hi").await?;
    Ok(())
}

#[poise::command(prefix_command, slash_command, guild_only)]
async fn grant_media_permissions(ctx: Context<'_>, member: Member) -> Result<(), Error> {
    let role_ids: &Vec<RoleId> = &member.roles;
    let _user_id: i64 = i64::from(member.user.id);
    let mut output_string: String = "user's role ids: ".to_string();
    for role_id in role_ids {
        output_string.push_str(&role_id.to_string());
        output_string.push_str(", ");
    }
    ctx.say(output_string).await?;
    Ok(())
}

async fn event_handler(
    _ctx: &serenity::Context,
    event: &FullEvent,
    _framework: poise::FrameworkContext<'_, Data, Error>,
    data: &Data,
    // excluded_channels: &HashSet<ChannelId>
)  -> Result<(), Error> {
    if let FullEvent::Message { new_message } = event {
        if new_message.author.bot {
            return Ok(());
        }

        let mut collected_msgs = data.collected_messages.lock().await;

        collected_msgs.insert(new_message.author.id);

        println!("[{}] in {}", new_message.author.id, new_message.channel_id);
    }
    Ok(())
}

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    let token = std::env::var("DISCORD_TOKEN").expect("DISCORD_TOKEN was not provided.");
    let prefix: String = std::env::var("PREFIX").expect("PREFIX was not provided.");
    let _excluded_channel_string: String = std::env::var("EXCLUDED_CHANNELS").expect("EXCLUDED_CHANNELS was not provided.");
    let _target_server: String = std::env::var("TARGET_SERVER").expect("TARGET_SERVER was not provided.");

    let intents = serenity::GatewayIntents::non_privileged()
        | serenity::GatewayIntents::MESSAGE_CONTENT;

    println!("starting bot...");

    let options: poise::FrameworkOptions<Data, Error> = poise::FrameworkOptions {
        commands: vec![test(), grant_media_permissions()],
        prefix_options: poise::PrefixFrameworkOptions {
            prefix: Some(prefix),
            ..Default::default()  // dunno why this is needed here ngl
        },
        event_handler: |ctx, event: &FullEvent, framework, data: &Data| {
            Box::pin(event_handler(ctx, event, framework, data/*, excluded_channels */))  // i hate looking at this
        },
        ..Default::default()
    };

    let framework = poise::Framework::builder()
        .options(options)
        .setup(|ctx, _ready, framework| {
            Box::pin(async move {
                poise::builtins::register_globally(ctx, &framework.options().commands).await?;

                let collected_messages = Arc::new(Mutex::new(HashSet::new()));
                let timer_job = Arc::clone(&collected_messages);

                tokio::spawn(async move {  // youtube.com/watch?v=QGk9mHxObH0
                    let mut interval = tokio::time::interval(Duration::from_secs(60));

                    loop {
                        interval.tick().await;

                        let messages_to_commit: HashSet<UserId> = {
                            let mut lock = timer_job.lock().await;
                            std::mem::take(&mut *lock)
                        };

                        if messages_to_commit.is_empty() {
                            continue;
                        }

                        println!("{} messages committed", messages_to_commit.len());  // simulated for now, no db

                        for user_id in messages_to_commit {
                            let count_this_minute = 1;  // simulated, all of this is, just to prove it works
                            // todo

                            let db_total = 499 + count_this_minute;
                            println!("user {} now has {} messages", user_id, db_total);

                            if db_total == 500 {
                                println!("user {} has 500 messages, granting role (when it's implemented)", user_id);
                                // todo
                            }
                        }
                    }
                });
                Ok(Data { collected_messages })
            })
        })
        .build();

    let mut client = serenity::ClientBuilder::new(token, intents)
        .framework(framework)
        .await
        .unwrap();

    println!("bot is running.");
    if let Err(why) = client.start().await {
        eprintln!("Client error: {:?}", why);
    }
}