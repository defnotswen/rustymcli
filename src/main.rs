use std::{env, process::exit};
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
async fn main() -> Result<(), Box<dyn std::error::Error>> 
{  
    println!("Starting app");
    let _client = match Helpers::new() {
        Ok(Helpers) => Helpers,
        Err(e) => 
        {
            eprintln!("An Error occured trying to read .env file for values 'TMDB_API_KEY' and 'BASE_URl' , Please check hat all three of these exist in the root directory of the project or executable");
            eprintln!("Refer to the following Error: {e}");
            exit(-1);
        }
    };
    let _task = tokio::spawn(_client.make_tcp_con());
    println!("Made Connection with TMBD servers");
    let mut query = String::new();
    let args: Vec<_> = env::args().collect();
    if args.len() > 1
    {
        query = args[1].clone();
    }
    else {
        query = Helpers::input()?;
    }
    if _task.is_finished(){println!("Finished Establishing TCP connection before search");}
    else {println!("By the time of completion of user input ,the request wasnt fullfilled");};
    Ok(())
}




struct Helpers{
    client : reqwest::Client,
    api_key : String,
    base_url: String
}
impl Helpers
{
    fn input() -> Result<String , std::io::Error>
    {
        let mut _buffer = String::new();
        std::io::stdin().read_line(&mut _buffer)?;
        Ok(_buffer)
    }
    fn new() -> Result<Self , dotenv::Error>
    {
       Ok
        ( 
            Self
            {
                client : reqwest::Client::new(),
                api_key : dotenv::var("TMDB_API_KEY")? ,
                base_url : dotenv::var("BASE_URl")? + "3/search/multi"
            }
        )
    }

    async fn make_tcp_con(self : Self) -> Result<() , reqwest::Error>
    {
        self.client.get(self.base_url).header("Connection", "keep-alive").send().await?;
        println!("Initialised Con with TMBD API");
        Ok(())
    }
    fn parse_data(_a : String) -> Result<Data , serde_json::Error>
    {
        let data:Result<Data, serde_json::Error> =  serde_json::from_str(&_a);
        match data
        {
            Ok(something) => Ok(something),
            Err(e) => Err(e)
        }
    }
    async fn query(self : Self , _query : String)
    {
        
    }
}
