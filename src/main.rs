use std::{env, io::{self, Write}, process::exit, time::Duration};
use ratatui::{DefaultTerminal, Frame, crossterm::{self, event::{self, KeyCode, KeyEvent, KeyEventKind}}, layout::{Alignment, HorizontalAlignment::Center}, style::{Style, Stylize as style}, symbols::border, text::{Line, Span, Text}, widgets::{Block, Clear, Paragraph, Wrap}}; 
use ratatui_textarea::{Key, TextArea};
use serde::{Deserialize, Serialize};
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> 
{  
    println!("Starting app");
    let mut debug  = false;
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
    let mut query: String;
    let args: Vec<_> = env::args().collect();
    if args.len() > 1
    {
        println!("{}" , &args[1]);
        query = args[1].clone();
        if args[2] == "--debug"
        {
            debug = true;
        }
    }
    else {
        query = "".to_string();
        ratatui::run(|terminal| 
        {
            let mut textarea = TextArea::default();
            textarea.set_alignment(Alignment::Center);
            textarea.set_placeholder_text("Enter Movie Query");
            let block: Block<'_> = Block::bordered().red().title("Enter Query").title_alignment(Center);
            textarea.set_block(block);
            loop {
                let _ = terminal.draw(|frane|
                    {
                    let area = frane.area().centered_vertically(ratatui::layout::Constraint::Length(frane.area().height));
                    frane.render_widget(&textarea,area);
                });

            let m = match crossterm::event::read().unwrap() {
                event::Event::Key(key_event) if key_event.kind == KeyEventKind::Press
                => {
                    match key_event.code
                    {
                        KeyCode::Esc => {exit(-1);}
                        KeyCode::Enter => {break;}
                        _ => {textarea.input(key_event);}
                    }
                },
                _ => {}
            };
            };
            query = textarea.lines()[0].to_owned();
        });
        std::io::stdout().flush()?;
    }
     for i in unsafe { query.as_mut_vec() }
     {
        if *i as char == ' '
        {
            *i = '+' as u8;
        }
     }  ;    
     println!("Query : {}" , &query);
    if _task.is_finished(){println!("Finished Establishing TCP connection before search");}
    else {println!("By the time of completion of user input ,the request wasnt fullfilled");};
    let a= _client.query(query);

    println!("Fired off query to Server");
    ratatui::run(|f| {
        while !a.is_finished()
        {
            Pages::tips(f)
        }
    });
    let mut b = Helpers::parse_data(a.await??.text().await?)?;
    b.fill_url(debug);
    println!("Finished filling in URL's for Data");
    let mut pages = Pages::new(&b);
    let _ = ratatui::run(|terminal| pages.run(terminal));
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
    fn fill_url(self : &mut Self , debug : bool)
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
        if debug
        {
            for i in &self.results
            {
                print!("Title: {} \nID: {} \nOverview: {} \nUrl: {}" , i.title , i.id , i.overview , i.url);
                std::io::stdout().flush().unwrap();
                println!("\n\n");
            }
        }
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
                if event::poll(Duration::from_secs(10))?
                {
                    if !self.popup().unwrap(){};
                    ()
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
    fn draw(self : &mut Self ,callack : &mut Frame )
    {
        let page = &self.data.results[self.page as usize];
        let _title = &page.title.clone();
        let _overview = &page.overview;
        let _id = &page.id;
        let uri = &page.url;
        let _mtype = page.media_type.to_uppercase();
        let title = ratatui::style::Stylize::red(ratatui::style::Stylize::bold(style::magenta(_title.clone()).into_centered_line()));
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
                    Span::from(" Show desc ").yellow(),
                    Span::from(" <Right> ").bold().green(),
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
        let block = Block::bordered().title(title.centered()).title_bottom(bottom.centered()).border_set(ratatui::symbols::border::HEAVY_DOUBLE_DASHED);
        
        let mut _text = vec!
            [
                Line::from(vec!
                    [
                        Span::from("Title: ").bold(),
                        Span::from(_title)
                    ])
                ,
                Line::from(vec!
                    [
                        Span::from("ID: ").bold(),
                        Span::from(_id.to_string())
                    ])
            ];
        if self.show_desc
        {
            _text.push(
                Line::from(vec![Span::from("Overview: ").bold() , Span::from(_overview).light_red()])
            );
        }
        else {
            _text.push(
                Line::from(vec![Span::from("Overview: ").bold() , Span::from(" Press ").yellow() , Span::from("D").light_red() , Span::from(" For seeing descprition! ").yellow()
                ]).dim()
            );
        }
        _text.push(Line::from(vec![Span::from("URL: ").bold() , Span::from(uri).red().underlined()]));
        let para = Paragraph::new(Text::from(_text).centered()).block(block).wrap(Wrap { trim: true });
        callack.render_widget(para, callack.area());
    }
    fn tips(term : &mut DefaultTerminal)
    {
        let _ =term.draw(|f|
            {
                let tip = "You can Press 'H' to show or Hide additional tooltips .. You can also HOLD Q to exit the app anytime!";
                let block = Block::bordered().title("While you wait!".red().into_centered_line()).border_set(border::HEAVY_DOUBLE_DASHED);
                let para = ratatui::widgets::Paragraph::new(Line::from(tip).red().centered()).block(block);
                f.render_widget(para, f.area());
            }
        );
    }
    fn popup(self : &mut Self) -> Result < bool , std::io::Error>
    {
        ratatui::run(|terminal| {
            loop 
            {
                terminal.draw(|frame|
                {
                    let area = frame.area().centered(
                        ratatui::layout::Constraint::Percentage(50), ratatui::layout::Constraint::Percentage(50));
                    frame.render_widget(Clear, frame.area());
                    let text = Line::from(vec![style::red(Span::from("Y")) , Span::from(" : ") , Span::from("Yes")]);
                    let block = Block::bordered().title(Line::from("Are tou sure you want to quit?").centered()).title_bottom(text.centered());
                    let _box = Paragraph::new("").block(block);
                    frame.render_widget(_box, area);
                } )?;
                match crossterm::event::read()? {
                    event::Event::Key(key_event) if key_event.kind == KeyEventKind::Press => 
                    {
                        match key_event.code
                        {
                            KeyCode::Char('y') => {self.quit = true ; break;}
                            _ => {}
                        }
                    },
                    _ => {}
                }
            };
            Ok(self.quit)
        })

    }
}

