use std::io::{Write, stdout};

use crossterm::{
    ExecutableCommand,
    cursor::MoveTo,
    event::{self, Event, KeyCode},
};

use crate::{
    logic::{
        GameStatus,
        InputEvent::{self, H, HF, LM, N, RM, TL, TR},
    },
    tui::GameObject::Fall,
    types::{BIAS_UI, Grid, ROW_RENDER, SIZE_X},
};

pub fn read_input() -> InputEvent {
    if let Some(Event::Key(k)) = event::read().ok() {
        if let KeyCode::Char(c) = k.code {
            match c {
                'a' => LM,
                'd' => RM,
                's' => HF,
                'q' => TL,
                'e' => TR,
                _ => N,
            }
        } else {
            if let KeyCode::Esc = k.code { H } else { N }
        }
    } else {
        N
    }
}
#[derive(Copy, Clone, PartialEq, Eq)]
enum GameObject {
    Air,
    Block,
    Fall,
}

fn grd_render(gs: &GameStatus) -> Grid<GameObject> {
    let mut p: Grid<GameObject> = Vec::from_iter(gs.stay.iter().map(|i| {
        Vec::from_iter(i.iter().map(|j| {
            if *j {
                GameObject::Block
            } else {
                GameObject::Air
            }
        }))
    }));
    /*
    for i in &gs.stay{
        for j in i{
            if *j{
                print!("# ")
            }else{
                print!("  ")
            }
        }
        print!("\r\n")
    }

    stdout.execute(MoveTo(2*(gs.bias.x as u16),max(gs.bias.y+3,0) as u16))?;
    */
    for i in 0..gs.falling.len() {
        //stdout.execute(SavePosition)?;
        for j in 0..gs.falling[i].len() {
            if gs.falling[i][j] && gs.bias.y + i as i32 >= 0 && gs.bias.x + j as i32 >= 0 {
                if let Some(mi) = p.get_mut((gs.bias.y + i as i32) as usize) {
                    if let Some(mj) = mi.get_mut((gs.bias.x + j as i32) as usize) {
                        *mj = Fall;
                    }
                }
            }
        }
        //stdout.execute(RestorePosition)?;
        //stdout.execute(MoveDown(1))?;
    }
    //stdout.execute(MoveTo(0,0))?;

    p
}
fn i_render(gs: &GameStatus) -> Option<()> {
    let mut stdout = stdout();
    stdout.execute(MoveTo(0, ROW_RENDER as u16)).ok()?;
    let v = grd_render(gs);
    for i in &v {
        print!("|");
        for j in i {
            let k = match j {
                GameObject::Air => "  ",
                GameObject::Block => "# ",
                Fall => "\x1b[44m  \x1b[0m",
            };
            print!("{}", k);
        }
        print!("|\r\n")
    }
    stdout.flush().ok()?;

    Some(())
}
fn ui_render(gs: &GameStatus) -> Option<()> {
    let mut stdout = stdout();
    stdout
        .execute(MoveTo(
            (2 * SIZE_X + 2 * BIAS_UI) as u16,
            (ROW_RENDER) as u16,
        ))
        .ok()?;
    print!("\x1b[35mNextBlock:\x1b[0m");
    for i in 0..4 {
        stdout
            .execute(MoveTo(
                (2 * SIZE_X + 2 * BIAS_UI) as u16,
                (i + ROW_RENDER + 1) as u16,
            ))
            .ok()?;
        print!("|\x1b[35m");
        for j in 0..4 {
            gs.falling_cache
                .get(i)
                .and_then(|n| n.get(j))
                .and_then(|p| match *p {
                    true => {
                        print!("# ");
                        Some(())
                    }
                    false => None,
                })
                .or_else(|| {
                    print!("  ");
                    None
                });
        }
        print!("\x1b[0m|")
    }

    Some(())
}
pub fn render(gs: &GameStatus) -> Option<()> {
    let mut stdout = stdout();
    stdout.execute(MoveTo(0, 0)).ok();
    let score = gs.score;
    let drop = if gs.hard_drop {
        "\x1b[31m[HardDrop]\x1b[0m"
    } else {
        ""
    };
    let dl = gs.del_line;
    let delline = if dl > 0 {
        format!("\x1b[33m[DelLine:{dl}]\x1b[0m")
    } else {
        String::from("")
    };
    print!("\r\n[Tetris Game]\x1b[33mScore:{score}\x1b[0m\r\n                       \r\n");
    stdout.execute(MoveTo(0, 2)).ok();
    print!("{drop}{delline}");
    i_render(gs);
    ui_render(gs);
    Some(())
}
