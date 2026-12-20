use std::{env, io::{self, Write}, process::exit, time::Duration};
use ratatui::{DefaultTerminal, Frame, crossterm::{self, event::{self, KeyCode, KeyEvent, KeyEventKind}}, style::Stylize, text::Span};
use serde::{Deserialize, Serialize, de::IntoDeserializer};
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
    let query: String;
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
    let  mut _pages = Pages::new(&b);
    ratatui::run(|terminal|  _pages.run(terminal))?;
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

struct Pages<'a>
{
    data : &'a Data,
    page : i32,
    max_page: i32,
    show_desc : bool,
    quit: bool,
    disable_tools : bool
}
impl<'a>Pages<'a>
{
    fn new(data : &'a Data) -> Self
    {
        Self{
            data:   data,
            page :  0,
            max_page: data.results.len() as i32,
            show_desc: false,
            quit: false,
            disable_tools : false
        }
    }
    fn run(self : &mut Self , term :&mut  DefaultTerminal) -> Result<(), Box<dyn std::error::Error>>
    {
        while !self.quit
        {
            let _ = term.draw(|callback|{self.draw(callback);});
            self.handle()?;
        };
        Ok(())
    }

    fn handle(self : &mut Self ) -> io::Result<()>
    {
        match crossterm::event::read()?
        {
            crossterm::event::Event::Key(key_event) if key_event.kind == KeyEventKind::Press => 
            {
                self.handle_key(key_event)?;
            },
            _ => {}
        }
        Ok(())
    }
    fn handle_key(self : &mut Self,e: KeyEvent) -> Result<() ,std::io::Error>
    {
        match e.code
        {
            KeyCode::Char('q') => 
            {
                if event::poll(Duration::from_secs(1))?
                {
                    self.quit = true;
                }
            }
            KeyCode::Left =>
            {
                if self.page == 0
                {
                    self.page = self.max_page;
                }
                self.page -= 1;
            }
            KeyCode::Right =>
            {
                if self.page == self.max_page - 1
                {
                    self.page = -1;
                }
                self.page+=1;
            }
            KeyCode::Char('d') =>
            {
                self.show_desc = !self.show_desc;
            }
            KeyCode::Down =>
            {
                self.show_desc = true;
            }
            KeyCode::Up => self.show_desc = false,
            KeyCode::Char('h') =>self.disable_tools = !self.disable_tools,
            _ => ()
        }
        Ok(())
    }
    fn draw(self : &Self , frame : &mut Frame)
    {
        let page = &self.data.results[self.page as usize];
        let _title = &page.title;
        let _overview = &page.overview;
        let id = &page.id;
        let uri = &page.url;

        let title = ratatui::style::Stylize::red(ratatui::style::Stylize::bold(ratatui::text::Span::from(_title).into_centered_line()));
        let bottom: ratatui::prelude::Line<'_> = match self.disable_tools 
        {
            false => {
                ratatui::text::Line::from(vec![
                    Span::from(" Prev ").bold(),
                    Span::from(" <Left> ").bold().green(),
                    Span::from(" Hide desc ").yellow(),
                    Span::from(" <Up> ").bold(),
                    Span::from(format!(" Page: {} " , self.page +1 )).red(),
                    Span::from(" <Down> ").bold(),
                    Span::from(" Show desc").yellow(),
                    Span::from("< <Right> ").bold().green(),
                    Span::from(" Next ").bold()
                ])
            }
            true => {
                ratatui::text::Line::from(vec![
                    Span::from(" <Left> ").bold().green(),
                    Span::from(format!(" Page: {} " , self.page +1 )).red(),
                    Span::from("< <Right> ").bold().green(),
                ])
            },
        };
    }
}