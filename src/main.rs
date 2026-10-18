use std::{io::{Write, stdout}, sync::mpsc, thread::{self, sleep}, time};

use crossterm::{ExecutableCommand, terminal::Clear};

use crate::{logic::{GameStatus, InputEvent::{self, N}}, tools::{disable_input, init_input}, tui::{read_input, render}};

//use types::self;
mod types;
mod tools;
mod logic;
mod tui;
fn main(){
    init_input();
    let mut stdout=stdout();
    stdout.execute(Clear(crossterm::terminal::ClearType::All));
    let mut gs=GameStatus::new();
    let (tx, rx) = mpsc::channel::<InputEvent>();
    thread::spawn(move || loop {
        match read_input(){
            N=>{}
            v=>{tx.send(v);}
        }
    });
    loop{
        render(&gs);
        let input=rx.try_recv().ok();
        match input{
            Some(ie)=>{
                gs.process_event(ie);
                loop{
                    if let None=rx.try_recv().ok(){
                        break;
                    }
                }
            },
            None => {
                gs.process_event(N);
            },
        }
        if gs.halted{break;}
        sleep(time::Duration::from_millis(200));
    }
    disable_input();
    if gs.failed{
        println!("failed!");
    }
    stdout.flush();
}