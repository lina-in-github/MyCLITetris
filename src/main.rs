use std::{
    io::{self, Write, stdout},
    sync::mpsc::{self},
    thread::{self, sleep},
    time,
};

use crossterm::{
    ExecutableCommand,
    terminal::{Clear, ClearType},
};

use crate::{
    logic::{
        GameStatus,
        InputEvent::{self, N},
    },
    tools::{disable_input, init_input},
    tui::{read_input, render},
};

//use types::self;
mod logic;
mod tools;
mod tui;
mod types;

fn main() -> Result<(), io::Error> {
    init_input();
    let mut stdout = stdout();
    stdout.execute(Clear(crossterm::terminal::ClearType::All))?;
    let mut gs = GameStatus::new();
    let (tx, rx) = mpsc::channel::<InputEvent>();
    let (timer_tx, timer_rx) = mpsc::channel::<InputEvent>();
    thread::spawn(move || {
        loop {
            match read_input() {
                N => {}
                v => {
                    if let Err(_) = tx.send(v) {
                        break None::<()>;
                    }
                }
            }
        }
    });
    thread::spawn(move || {
        loop {
            sleep(time::Duration::from_millis(200));
            if let Err(_) = timer_tx.send(InputEvent::F) {
                return None::<()>;
            }
        }
    });
    loop {
        render(&gs);
        if gs.pause {
            gs.pause = false;
            sleep(time::Duration::from_millis(100));
        }
        let input = rx.try_recv().ok();
        match input {
            Some(ie) => {
                gs.process_event(ie);
            }
            None => {}
        }
        let input = timer_rx.try_recv().ok();
        match input {
            Some(ie) => {
                gs.process_event(ie);
            }
            None => {}
        }
        if gs.halted {
            break;
        }
        sleep(time::Duration::from_millis(50));
    }
    disable_input();
    stdout.execute(Clear(ClearType::All))?;
    if gs.failed {
        let score = gs.score;
        print!("\r\nfailed!\x1b[33mScore:{score}\r\n");
    }
    stdout.flush()?;
    print!("\r\n");
    Ok(())
}
