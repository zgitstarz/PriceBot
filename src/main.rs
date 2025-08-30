use std::error::Error;
use teloxide::{
    dispatching::{dialogue::{self, serializer::Json, Dialogue, ErasedStorage, SqliteStorage, Storage},
    UpdateHandler}, dptree::{case, deps}, prelude::*, utils::command::BotCommands
};

use std::sync::Arc;

mod api_handler;
use api_handler::{fetch_price};



type StorageDep = Arc<ErasedStorage<State>>;
type ResultHandler = Result<(), Box<dyn Error + Sync + Send + 'static>>;
type BotDialogue = Dialogue<State, ErasedStorage<State>>;


// The state of conversation with a user
#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
enum State{
    #[default]
    StartState,
    PriceState
}


// Commands for this bot
#[derive(BotCommands, Clone)]
#[command(rename_rule = "lowercase")]
enum Command{
    #[command(description = "help message")]
    Help,
    #[command(description = "start the bot")]
    Start,
    #[command(description = "get the current btc price")]
    Price
}



#[tokio::main]
async fn main() {

    pretty_env_logger::init();
    log::info!("Starting pricebot...");

    // gets bot token from environment variables
    let bot: Bot = Bot::from_env();

    // The state of conversation is stored in this sqlite connection
    let storage: StorageDep = SqliteStorage::open("./statedb.sqlite", Json).await.unwrap().erase();

    Dispatcher::builder(bot, bot_handler())
    .enable_ctrlc_handler()
    .dependencies(deps![storage])
    .build()
    .dispatch()
    .await;





}


fn bot_handler() -> UpdateHandler<Box<dyn Error + Sync + Send + 'static>> {
    let command_handler = teloxide::filter_command::<Command, _>()
            
        // If State == StartState then run start_handler or help_handler
        .branch(case![Command::Start].endpoint(start_handler))
            
        // If state == PriceState then run price_handler
        .branch(case![Command::Price].endpoint(price_handler))

        .branch(dptree::endpoint(help_handler));

    let message_handler = Update::filter_message()
    .branch(command_handler);



    dialogue::enter::<Update, ErasedStorage<State>, State, _>()
    .branch(message_handler)


}

async fn help_handler(bot: Bot, msg: Message) -> ResultHandler {

    // send commands descriptions to the user
    bot.send_message(msg.chat.id, Command::descriptions().to_string()).await?;


    Ok(())

}

async fn start_handler(bot: Bot, msg: Message, dialogue: BotDialogue) -> ResultHandler {


    
    bot.send_message(msg.chat.id, "type /price to get the current btc price").await?;

    dialogue.update(State::PriceState).await?;

    Ok(())

}





async fn price_handler(bot: Bot, msg: Message, dialogue: BotDialogue) -> ResultHandler {


    let p: String = fetch_price().await;

    
    bot.send_message(msg.chat.id, format!("BTC: {}", p.as_str())).await?;


    dialogue.exit().await?;

    Ok(())
}