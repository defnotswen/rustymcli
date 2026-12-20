use std::{env, io::Write, process::exit};
use serde::{Serialize , Deserialize};
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> 
{  
    println!("Starting app");
    let _client = match Helpers::new() {
        Ok(h) => h,
        Err(e) => 
        {
            eprintln!("An Error occured trying to read .env file for values 'TMDB_API_KEY' and 'BASE_URl' , Please check hat all three of these exist in the root directory of the project or executable");
            eprintln!("Refer to the following Error: {e}");
            exit(-1);
        }
    };
    let _task = _client.make_tcp_con();
    println!("Made Connection with TMBD servers");
    let mut query = String::new();
    let args: Vec<_> = env::args().collect();
    if args.len() > 1
    {
        query = args[1].clone();
    }
    else {
        print!("Enter query: ");
        std::io::stdout().flush()?;
        query = Helpers::input()?;
    }
    if _task.is_finished(){println!("Finished Establishing TCP connection before search");}
    else {println!("By the time of completion of user input ,the request wasnt fullfilled");};
    let a= _client.query(query);
    println!("Fired off query to Server");
    let mut b = Helpers::parse_data(a.await??.text().await?)?;
    b.fill_url();
    b.print();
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
        let _ = _buffer.trim();
        Ok(_buffer)
    }
    fn new() -> Result<Self , dotenv::Error>
    {
       Ok
        ( 
            Self
            {
                client : reqwest::Client::new(),
                api_key : Self::get_key()?,
                base_url : Self::get_uri()?
            }
        )
    }
    fn get_uri() -> Result<std::string::String, dotenv::Error>
    {dotenv::var("BASE_URL")}
    fn get_key() -> Result<std::string::String, dotenv::Error>
    {dotenv::var("TMDB_API_KEY")}
    fn make_tcp_con(self : &Self) -> tokio::task::JoinHandle<Result<reqwest::Response, reqwest::Error>>
    {
        println!("Initialisng Con with TMBD API");
        tokio::spawn(self.client.get(self.base_url.clone()).header("Connection", "keep-alive").send())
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
    fn query(self : Self ,_query : String) -> tokio::task::JoinHandle<Result<reqwest::Response, reqwest::Error>> 
    {
        println!("Trying to make a request");
        let full_query = self.base_url + "/3/search/multi?query=" + &_query.trim_end() + "&include_adult=false";
        println!("Url => {}" , full_query);
        tokio::spawn(
            self.client.get(full_query).header("Authorization", self.api_key).send()
        )
    }
}
#[derive(Serialize , Deserialize , Debug)]
struct Inner
{
    #[serde(alias = "name")]
    title : String,
    media_type : String,
    #[serde[default]]
    overview : String,
    id : i32,
    #[serde(default)]
    url: String
}
#[derive(Serialize , Deserialize, Debug)]
struct Data
{
    results : Vec<Inner>,
    total_results : i32,
}

impl Data
{
    fn print(self : Self)
    {
        for i in self.results
        {
            print!("Title: {} \nID: {} \nOverview: {} \nUrl: {}" , i.title , i.id , i.overview , i.url);
            std::io::stdout().flush().unwrap();
            println!("\n\n");
        }
    }
    fn fill_url(self : &mut Self)
    {
        let base_uri = "https://stellar.rip/en/watch/embed/";
        for i in &mut self.results
        {
            i.url = base_uri.to_owned() + &i.media_type + "/" + &i.id.to_string();
            if &i.media_type == "tv"
            {
                i.url = i.url.to_owned() + "-1-1";
            }
            println!("{}" ,&i.url);
        }
        self.total_results = self.results.len() as i32;
    }
}
