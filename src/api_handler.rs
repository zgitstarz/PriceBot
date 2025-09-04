pub use std::collections::HashMap;


const PRICE_API_URL: &'static str = "https://api.coingecko.com/api/v3/simple/price?ids=bitcoin&vs_currencies=usd";



type Currency = HashMap<String, f64>;
type CPrice = HashMap<String, Currency>;


pub async fn fetch_price() -> String {



    let res = reqwest::get(PRICE_API_URL).await
    .unwrap().json::<CPrice>().await.unwrap();

    res["bitcoin"]["usd"].to_string()
}



