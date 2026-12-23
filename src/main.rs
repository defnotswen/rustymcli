use std::{env, io::{self, Write}, process::exit};
use ratatui::
{DefaultTerminal, Frame,
     crossterm::
     {self, event::
    {   self, KeyCode::{self}, KeyEvent, KeyEventKind}}, 
    layout::
    {Alignment, HorizontalAlignment::{self}, Rect}, style::{Style , Stylize as style}, symbols::border, text::{Line, Span, Text}, widgets::{Block, Paragraph, Wrap}}; 
use ratatui_textarea::TextArea;
use serde::
    {Deserialize, Serialize};
#[tokio::main]
async fn main()
{
    match second_main().await
    {
        Ok(_) => {},
        Err(e) => {
            ratatui::run(|terminal|Pages::rum_emergency(terminal, &*e));
            println!("{e:#?}");
            ratatui::restore();
        }
    };
}
async fn second_main() -> Result<(), Box<dyn std::error::Error>> 
{
    // println!("Starting app");
    let mut debug  = false;
    let mut times = 0;
    let _client = match Helpers::new() {
        Ok(h) => h,
        Err(e) => 
        {
            eprintln!("An Error occured trying to read .env file for values 'TMDB_API_KEY' and 'BASE_URl' , Please check hat all three of these exist in the root directory of the project or executable");
            eprintln!("Refer to the following Error: {e}");
            exit(-1);
        }
    };  
    let _task   = _client.make_tcp_con();
    // println!("Made Connection with TMBD servers");
    loop 
    {
        let client = _client.clone();
        let mut query: String;
        let args: Vec<_> = env::args().collect();
        match args.len()
        {
            0 => {query = "".to_string();let _ = Helpers::textbox(&mut query);}
            1 => {query = "".to_string();let _ = Helpers::textbox(&mut query);},
            2 => if times < 1 {query = args[1].clone()} else {query = "".to_ascii_lowercase();},
            _ => if times < 1 {
                query = args[1].clone();
                if args.iter().any(|f|{f == "--debug"}){debug = true}
            } else {
                query = " ".to_ascii_lowercase();
            },
        }
         for chr in unsafe { query.as_mut_vec() }
         {
            if *chr as char == ' '
            {
                *chr = '+' as u8;
            }
         }  ;    
        ratatui::restore();
        // println!("Query : {}" , &query);
        // if _task.is_finished(){println!("Finished Establishing TCP connection before search");}
        // else {println!("By the time of completion of user input ,the request wasnt fullfilled , Maybe itll finish while doing the query");};
        let a= client.query(query);
        // println!("Fired off query to Server");
        ratatui::run(|f| 
        {
            while !a.is_finished()
            {
                Pages::tips(f);
                match crossterm::event::read().unwrap()
                {
                    event::Event::Key(key_event) => 
                    {
                        match key_event.code
                        {
                            KeyCode::Char('q') =>
                            {
                                ratatui::restore();
                                exit(-1);
                            }                             
                            KeyCode::Char('Q') =>
                            {
                                ratatui::restore();
                                exit(-1);
                            } 
                            _ => {},
                        }
                    },
                    _ => {}
                }
            }
        });
        let mut data = Helpers::parse_data(&mut a.await??.text().await?)?;
        data.fill_url(debug);
        // println!("Finished filling in URL's for Data");
        let mut pages = Pages::new(&data);
        let _ = ratatui::run(|terminal| pages.run(terminal));
        if !pages.re
        {
            break;
        }
        else{times+=1;}
    }
    Ok(())
}


struct Helpers{
    client : reqwest::Client,
    api_key : String,
    base_url: String
}
impl Helpers
{
    //For CLI mode only
    fn _input() -> Result<String , std::io::Error>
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
    fn clone(self :  &Self) -> Self
    {
        Self
        {
            client : self.client.clone(),
            api_key : self.api_key.clone(),
            base_url : self.base_url.clone()
        }
    }
    fn get_uri() -> Result<std::string::String, dotenv::Error>
    {dotenv::var("BASE_URL")}
    fn get_key() -> Result<std::string::String, dotenv::Error>
    {dotenv::var("TMDB_API_KEY")}
    fn make_tcp_con(self : &Self) -> tokio::task::JoinHandle<Result<reqwest::Response, reqwest::Error>>
    {
        // println!("Initialisng Con with TMBD API");
        tokio::spawn(
             {
                //  println!("Sent Request");
                  self.client.get(self.base_url.clone()).header("Connection", "keep-alive").send()
                //  println!("Finished sending request");
            }
        )
    }
    fn parse_data(_a : &mut String) -> Result<Data , serde_json::Error>
    {
        // println!("{}" , _a);
        let data:Result<Data, serde_json::Error> =  serde_json::from_str(&_a);
        match data
        {
            Ok(something) => Ok(something),
            Err(e) => Err(e)
        }
    }
    fn query(self : Self ,_query : String) -> tokio::task::JoinHandle<Result<reqwest::Response, reqwest::Error>> 
    {
        // println!("Trying to make a request");
        let full_query = self.base_url + "/3/search/multi?query=" + &_query.trim_end() + "&include_adult=false";
        // println!("Url => {}" , full_query);
        tokio::spawn(
            self.client.get(full_query).header("Authorization", self.api_key).send()
        )
    }
    fn textbox (query : &mut String) -> Result<() , std::io::Error>
    {
        ratatui::run(|terminal| 
            {
                let mut textarea = TextArea::default();
                textarea.set_alignment(Alignment::Left);
                textarea.set_placeholder_text("Enter Movie Query");
                textarea.set_style(Style::default());
                textarea.wrap_mode();
                let rect = Rect::new(0, 0, 300, 3);
                let block: Block<'_> = Block::bordered().red().title("Enter Query").title_alignment(HorizontalAlignment::Center);
                textarea.set_block(block);
                loop {
                    let _ = terminal.draw(|frane|
                        {
                            frane.render_widget(&textarea,rect);
                        });
                    match crossterm::event::read()?
                    {
                        event::Event::Key(key_event) if key_event.kind == KeyEventKind::Press => 
                        {
                            match key_event.code
                            {
                                KeyCode::Esc => {
                                    ratatui::restore();
                                    exit(-1);
                                }
                                KeyCode::Enter => {break;}
                                _ => {textarea.input(key_event);}
                            }
                        },
                        _ => {}
                    };
                };
                *query = textarea.lines()[0].clone();
                Ok(())
            }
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
            // println!("{}" ,&i.url);
        }
        self.total_results = self.results.len() as i32;
        if debug
        {
            for i in &self.results
            {
                print!("Title: {} \nID: {} \nOverview: {} \nUrl: {}" , i.title , i.id , i.overview , i.url);
                std::io::stdout().flush().unwrap();
                // println!("\n\n");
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
    quit_menu : bool,
    disable_tools : bool,
    re : bool,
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
            quit_menu : false,
            disable_tools : false,
            re : false
        }
    }
    fn rum_emergency<T: std::error::Error>(terminal : &mut DefaultTerminal , e : T)
    {
        loop
        {
            let _ = terminal.draw(|frame|
                {
                    let text = Line::from("An unexpected Error has occured!");
                    let refer = Line::from("Refer to the Error below: ");
                    let error = Line::from(e.to_string().to_owned().to_uppercase()).red();
                    let para_in_middle = Text::from(vec![text,refer,error , Line::from("you can close the app to see the full error").dim()]).centered();
                    let block = Block::bordered().title(Line::from(" Error ").red().centered()).title_bottom(Line::from(" Enter ANY Key to Exit ").centered());
                    frame.render_widget(block, frame.area());
                    let mut area = frame.area();
                    area.y = (area.height/2) - 2;
                    area.width = 300;
                    frame.render_widget(para_in_middle, area);
                }
            );
            match crossterm::event::read().unwrap()
                {
                    event::Event::Key(_) => {break;},
                    event::Event::Mouse(_) => {break;},
                    _ => {}
                }
        }
    }
    fn run(self : &mut Self , term :&mut  DefaultTerminal) -> Result<(),  std::io::Error>
    {
        while !self.quit{
            match self.data.results.len() == 0
            {
                true => {
                    let _a = term.try_draw
                    (
                        |frame|
                            self.error(frame)
                    )?;
                    self.handle_no()?;
                },
                false =>{

                    let _ = term.draw(|callback| {
                        let _ = self.draw(callback);
                    });
        
                    match self.quit_menu
                    {
                        true =>
                        {
                            self.handle_popup()?;
                        }
                        false => 
                        {
                            self.handle()?;
                        }
                    };
                }
            }
                
            }
        Ok(())
    }

    fn error(self : &mut Self , frame : &mut Frame) -> Result<() , std::io::Error>
    {
        let frown = Line::from(":(").centered();
        let lines = Line::from("We couldnt find what you were looking for , please come back again later").centered();
        let text = Text::from(vec![frown ,"".into(), lines ,Line::from("( Would you like to search for another? )").dim().centered()]).centered();
        let block = Block::bordered().title_bottom(
            Line::from(vec![" Y : ".white() , "Search again ".green() , " N : ".white() , " Quit ".red()]).centered()
        ).title(Line::from(" Couldn't find what you were looking for :( ").centered());
        let widget = Paragraph::new("").block(block);
        frame.render_widget(widget, frame.area());
        let mut area = frame.area();
        area.x = 0;
        area.y = (area.height / 2) - 3;
        // area.centered(ratatui::layout::Constraint::Length(area.y), Length(area.x));
        frame.render_widget(text, area);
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
                {
                    self.quit_menu =  !self.quit_menu;
                }
            }            
            KeyCode::Char('Q') => 
            {
                {
                    self.quit_menu =  !self.quit_menu;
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
            KeyCode::Char('d') => self.show_desc = !self.show_desc,
            KeyCode::Char('D') => self.show_desc = !self.show_desc,
            KeyCode::Down =>
            {
                self.show_desc = true;
            }
            KeyCode::Up => self.show_desc = false,
            KeyCode::Char('h') =>self.disable_tools = !self.disable_tools,
            KeyCode::Char('H') =>self.disable_tools = !self.disable_tools,
            KeyCode::Enter =>
            {
                webbrowser::open(&self.data.results[self.page as usize].url)?;
            }
            KeyCode::Char('r') => {self.re = true;self.quit=true;ratatui::restore();},
            KeyCode::Char('R') => {self.re = true;self.quit=true;ratatui::restore();},
            _ => ()
        }
        Ok(())
    }
    fn draw(self : &mut Self ,callack : &mut Frame ) -> Result<() , std::io::Error>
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
                    Span::from(" <Prev> ").bold(),
                    Span::from(" <Left> ").bold().green(),
                    Span::from(" <Hide desc> ").yellow(),
                    Span::from(" <Up> ").bold(),
                    Span::from(format!(" Page: {} " , self.page +1 )).red(),
                    Span::from(" <Down> ").bold(),
                    Span::from(" <Show desc> ").yellow(),
                    Span::from(" <Right> ").bold().green(),
                    Span::from(" <Next> ").bold()
                ])
            }
            true => {
                ratatui::text::Line::from(vec![
                    Span::from(" <Left> ").bold().green(),
                    Span::from(format!(" Page: {} " , self.page +1 )).red(),
                    Span::from(" <Right> ").bold().green(),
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
        _text.push(Line::from(vec![Span::from("Type : ") , Span::from(&page.media_type).red()]));
        _text.push(Line::from(vec![Span::from("URL: ").bold() , Span::from(uri).red().underlined()]));
        let para = Paragraph::new(Text::from(_text).centered()).block(block).wrap(Wrap { trim: true });
        callack.render_widget(para, callack.area());
        if !self.disable_tools
        {
            let area = Rect { x: 0 , y : callack.area().height - 3 , width : callack.area().width  , height : 4};
            callack.render_widget(Line::from(vec![Span::from("Press ") , Span::from("<ENTER>").green() , Span::from(" to oepn URL")]).centered().dim() , area);
        }
        if self.quit_menu
        {
            self.popup(callack)?;
        }
        Ok(())
    }
    fn tips(term : &mut DefaultTerminal)
    {
        let _ =term.draw(|f|
            {
                let tip = Line::from("You can Press 'H' to show or Hide additional tooltips .. You can also HOLD Q to exit the app anytime!").centered().red();
                let block = Block::bordered().title(" While you wait! ".red().into_centered_line()).border_set(border::HEAVY_DOUBLE_DASHED).title_bottom(Line::from(" Press <Q> to exit ").centered());
                let para = ratatui::widgets::Paragraph::new("").block(block).wrap(Wrap{ trim : true});
                f.render_widget(para, f.area());
                let mut area = f.area();
                area.y = area.height / 2;
                area.x = 1;
                f.render_widget(tip, area);
            }
        );
    }
    fn popup(self : &mut Self , frame : &mut Frame) -> Result < () , std::io::Error>
    {
        let area = frame.area().centered(
        ratatui::layout::Constraint::Percentage(90), ratatui::layout::Constraint::Percentage(90));
        frame.render_widget(ratatui::widgets::Clear, area);
        let text = Line::from(vec![style::red(Span::from(" <Y> ")) , Span::from(": Yes") , Span::from(" | "), Span::from("No : "), Span::from(" <N> " ).red()]);
        let line = Line::from("Do you REALLY wish to exit?").centered().red();
        let block = Block::bordered().title(Line::from("Confirm").centered()).title_bottom(text.centered()).title(Line::from("-- [] X").right_aligned().red());
        let _box = Paragraph::new("").block(block);
        frame.render_widget(_box, area);
        let area = frame.area().centered(ratatui::layout::Constraint::Percentage(50), ratatui::layout::Constraint::Percentage(10));
        frame.render_widget(line, area);
        Ok(())
    }
    fn handle_no(self : &mut Self) -> Result<() , std::io::Error>
    {
        match event::read()? 
        {
            event::Event::Key(key) =>
            {
                match key.code
                {
                    KeyCode::Char('y') => {self.quit = true ; self.re = true},
                    KeyCode::Char('Y') => {self.quit = true ; self.re = true},
                    KeyCode::Char('n') => self.quit = true,
                    KeyCode::Char('N') => self.quit = true,
                    _ => {}
                }
            }
            _ => {}
        }
        Ok(())
    }
    fn handle_popup(self: &mut Self) -> Result<() , std::io::Error>
    {
        match event::read()? 
        {
            event::Event::Key(key) =>
            {
                match key.code
                {
                    KeyCode::Char('y') => {self.quit = true ; self.re = false},
                    KeyCode::Char('n') => self.quit_menu = false,
                    KeyCode::Char('Y') => self.quit = true,
                    KeyCode::Char('N') => self.quit_menu = false,
                    KeyCode::Char('q') => self.quit_menu = false,                    
                    KeyCode::Char('Q') => self.quit_menu = false,
                    _ => {}
                }
            }
            _ => {}
        }
        Ok(())
    }
}
