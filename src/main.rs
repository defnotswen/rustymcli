use reqwest::Error;
use serde::{Serialize , Deserialize};

#[derive(Serialize , Deserialize)]
struct Inner
{
    #[serde(alias = "name")]
    title : String,
    media_type : String,
    #[serde[default]]
    overview : String,
    id : i32,
}
#[derive(Serialize , Deserialize)]
struct Data
{
    results : Vec<Inner>,
    total_results : i32,
}

#[tokio::main]
async fn main() -> Result<(), std::io::Error>
{
    let _client = Helpers::new();
    _client.make_tcp_con();
    Ok(())
}




struct Helpers{
    client : reqwest::Client
}
impl Helpers
{
    fn input() -> Result<String , std::io::Error>
    {
        let mut _buffer = String::new();
        std::io::stdin().read_line(&mut _buffer)?;
        Ok(_buffer)
    }
    fn new() -> Self
    {Self{client : reqwest::Client::new()}}

    async fn make_tcp_con(self : Self) -> Result<() , Error>
    {
        const _URL : &str = "https://api.themoviedb.org/3/search/multi";
        self.client.get(_URL).header("Connection", "keep-alive").send().await?;
        Ok(())
    }
}
