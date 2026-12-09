use std::mem;

use crate::{
    tools::{crashed, gen_block, l_rotate, r_rotate},
    types::{Grid, IntPoint, SIZE_X, SIZE_Y},
};
pub enum InputEvent {
    N,
    F,
    LM,
    RM,
    HF,
    TL,
    TR,
    H,
}
#[derive(Debug)]
pub struct GameStatus {
    pub falling: Grid<bool>,
    pub stay: Grid<bool>,
    pub bias: IntPoint,
    pub stay_updated: bool,
    pub failed: bool,
    pub falling_cache: Grid<bool>,
    pub halted: bool,
    pub score: i32,
    pub del_line: i32,
    pub hard_drop: bool,
    pub pause: bool,
}

impl GameStatus {
    pub fn new() -> Self {
        GameStatus {
            stay: vec![vec![false; SIZE_X]; SIZE_Y],
            falling: gen_block(),
            bias: IntPoint::new((SIZE_X as i32) / 2 - 1, -4),
            stay_updated: true,
            failed: false,
            falling_cache: gen_block(),
            halted: false,
            score: 0,
            del_line: 0,
            hard_drop: false,
            pause: false,
        }
    }
    fn try_fall(&mut self) -> bool {
        self.del_line = 0;
        self.hard_drop = false;
        self.bias.y += 1;
        if crashed(&self.falling, &self.stay, self.bias) {
            self.bias.y -= 1;
            if self.bias.y < 0 {
                self.halted = true;
                self.failed = true;
            }
            return false;
        };
        true
    }
    fn try_move(&mut self, dx: i8) -> bool {
        self.bias.x += dx as i32;
        if crashed(&self.falling, &self.stay, self.bias) {
            self.bias.x -= dx as i32;
            return false;
        };
        true
    }
    fn block_regen(&mut self) {
        mem::swap(&mut self.falling, &mut self.falling_cache);
        self.falling_cache = gen_block();
        self.bias = IntPoint::new((SIZE_X as i32) / 2 - 1, -4);
    }
    fn i_on_fall_crash(&mut self) -> Option<()> {
        for i in 0..self.falling.len() {
            for j in 0..self.falling[0].len() {
                if self.falling[i][j] {
                    *self
                        .stay
                        .get_mut(i + self.bias.y as usize)?
                        .get_mut(j + self.bias.x as usize)? = true;
                }
            }
            self.stay_updated = true;
        }
        self.block_regen();
        let v = self.del_full_line();
        self.score += 10 * v * v;
        self.del_line = v;
        self.pause = true;

        Some(())
    }

    fn del_full_line(&mut self) -> i32 {
        let mut idx = 0;
        let mut dls: Vec<usize> = vec![];
        for i in &self.stay {
            let mut k = true;
            for j in i {
                k = k && *j;
            }
            if k {
                dls.push(idx);
            }
            idx += 1;
        }
        let mut cdl = 0;
        for i in dls {
            self.stay.remove(i - cdl as usize);
            cdl += 1;
        }
        self.stay = vec![vec![vec![false; SIZE_X]; cdl], self.stay.clone()].concat();
        return cdl as i32;
    }
    fn on_fall_crash(&mut self) {
        self.i_on_fall_crash();
    }
    pub fn process_event(&mut self, event: InputEvent) {
        self.stay_updated = false;
        match event {
            InputEvent::H => {
                self.halted = true;
            }
            InputEvent::N => {}
            InputEvent::F => {
                if !self.try_fall() {
                    self.on_fall_crash()
                };
            }
            InputEvent::LM => {
                self.try_move(-1);
            }
            InputEvent::RM => {
                self.try_move(1);
            }
            InputEvent::HF => {
                loop {
                    if !self.try_fall() {
                        break;
                    }
                }
                self.on_fall_crash();
                self.score += 2;
                self.hard_drop = true;
            }
            InputEvent::TL => {
                let i = l_rotate(&self.falling);
                if !crashed(&i, &self.stay, self.bias) {
                    self.falling = i;
                };
            }
            InputEvent::TR => {
                let i = r_rotate(&self.falling);
                if !crashed(&i, &self.stay, self.bias) {
                    self.falling = i;
                };
            }
        }
    }
}
