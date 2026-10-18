use std::{
    ops::Index,
    sync::mpsc::{self},
    thread::{self, sleep},
    time,
};

use crossterm::event::{
    self, Event,
    KeyCode::{self},
};
trait Reset {
    fn reset(&mut self);
}
#[derive(Copy, Clone, PartialEq, Eq)]
struct Point {
    x: i8,
    y: i8,
}
impl Point {
    fn new(x: i8, y: i8) -> Point {
        Point { x, y }
    }
}
impl Reset for Point {
    fn reset(&mut self) {
        self.x = rand::random_range(1..(sizeX - 1) as i8);
        self.y = rand::random_range(1..(sizeY - 1) as i8);
    }
}
//struct Point(i8,i8);
impl<T> Index<Point> for Vec<Vec<T>> {
    type Output = T;

    fn index(&self, p: Point) -> &Self::Output {
        &self[p.y as usize][p.x as usize]
    }
}
struct Snake {
    bd: Vec<Point>,
    hd: Point,
}
impl Snake {
    fn mv(&mut self, dx: i8, dy: i8) -> () {
        self.bd.push(self.hd);
        self.hd.x += dx;
        self.hd.y += dy;
    }
    fn dt(&mut self) -> () {
        self.bd.remove(0);
    }
}
impl Reset for Snake {
    fn reset(&mut self) {
        //let t:i16=rand::random();
        self.hd.reset();
        self.bd = vec![];
    }
}
#[derive(Copy, Clone)]
enum GameObj {
    Head,
    Body,
    Ground,
    Wall,
    Food,
}
const sizeX: usize = 80;
const sizeY: usize = 40;
struct Game {
    sn: Snake,
    fd: Point,
}
struct GameMap {
    mp: Vec<Vec<GameObj>>,
}
impl Reset for GameMap {
    fn reset(&mut self) {
        self.mp = vec![vec![GameObj::Ground; sizeX]; sizeY - 2];
        self.mp.insert(0, vec![GameObj::Wall; sizeX]);
        self.mp.push(vec![GameObj::Wall; sizeX]);
        for i in &mut self.mp {
            i[0] = GameObj::Wall;
            i[sizeX - 1] = GameObj::Wall;
        }
    }
}
struct Fail {
    len: usize,
    reason: FailReason,
}
#[derive(Debug)]
enum FailReason {
    CrashedBody,
    CrashedWall,
}
impl Game {
    fn render(&self) -> GameMap {
        let mut res: GameMap = GameMap { mp: vec![vec![]] };
        res.reset();
        for i in &self.sn.bd {
            res.mp[i.y as usize][i.x as usize] = GameObj::Body;
        }
        res.mp[self.sn.hd.y as usize][self.sn.hd.x as usize] = GameObj::Head;
        res.mp[self.fd.y as usize][self.fd.x as usize] = GameObj::Food;
        res
    }

    fn exec(&mut self, dx: i8, dy: i8) -> Result<GameMap, Fail> {
        let f = self.render();
        self.sn.mv(dx, dy);
        //assert!(0<self.sn.hd.x<sizeX);
        match f.mp[self.sn.hd] {
            GameObj::Ground => {
                self.sn.dt();
            }
            GameObj::Body => {
                return Err(Fail {
                    len: self.sn.bd.len(),
                    reason: FailReason::CrashedBody,
                });
            }
            GameObj::Head => {
                panic!("snake crashed the head!")
            }
            GameObj::Wall => {
                return Err(Fail {
                    len: self.sn.bd.len(),
                    reason: FailReason::CrashedWall,
                });
            }
            GameObj::Food => {
                self.fd.reset();
            }
        }

        Ok(f)
    }
}
fn gameRender(m: GameMap, cx: i8, cy: i8) {
    println!("\x1b[1;1H 贪吃蛇 \r\n 移动方式： <W><A><S><D>||方向键\r\n");
    println!(
        "{}",
        if ((cx, cy) == (0, 0)) {
            "等待敲击键盘中..\x1b[6m.\x1b[0m\r\n"
        } else {
            "                         \r\n"
        }
    );
    for i in &m.mp {
        for j in i {
            {
                print!(
                    "\x1b[{}\x1b[0m",
                    match j {
                        GameObj::Head => match (cx, cy) {
                            (1, 0) => "0m➡️",
                            (0, 1) => "0m⬇️",
                            (0, -1) => "0m⬆️",
                            (-1, 0) => "0m⬅️",
                            (0, 0) => "0m🔴",
                            _ => panic!("impossible!"),
                        },
                        GameObj::Body => "0m🟥",
                        GameObj::Ground => "0m  ",
                        GameObj::Wall => "0m🧱",
                        GameObj::Food => "0m🍊",
                    }
                );
            };
        }
        print!("\r\n");
    }
}
fn initInput() {
    crossterm::terminal::enable_raw_mode().ok();
}
fn disableInput() {
    crossterm::terminal::disable_raw_mode().ok();
}
fn getInput() -> Option<(i8, i8)> {
    if let Some(Event::Key(k)) = event::read().ok() {
        if let KeyCode::Char(c) = k.code {
            match c {
                'w' => Some((0, -1)),
                'a' => Some((-1, 0)),
                's' => Some((0, 1)),
                'd' => Some((1, 0)),
                _ => None,
            }
        } else {
            match k.code {
                KeyCode::Up => Some((0, -1)),
                KeyCode::Left => Some((-1, 0)),
                KeyCode::Down => Some((0, 1)),
                KeyCode::Right => Some((1, 0)),
                _ => None,
            }
        }
    } else {
        None
    }
}
impl Reset for Game {
    fn reset(&mut self) {
        self.sn.reset();
        self.fd.reset();
    }
}
fn main() {
    initInput();
    println!("\x1b[2J\x1b[?25l");
    let mut game = Game {
        sn: Snake {
            bd: vec![],
            hd: Point::new(0, 0),
        },
        fd: Point::new(0, 0),
    };
    //game.reset();
    let mut cx: i8 = 0;
    let mut cy: i8 = 0;
    let (tx, rx) = mpsc::channel::<(i8, i8)>();
    thread::spawn(move || loop {
        if let Some(k) = getInput() {
            tx.send(k);
        } else {
        }
    });
    loop {
        game.reset();
        let mut inc = 0;

        let r = loop {
            let m = (match rx.try_recv().ok() {
                Some(p) => {
                    inc += 1;
                    if p == (-cx, -cy) {
                        (cx, cy)
                    } else {
                        cx = p.0;
                        cy = p.1;
                        p
                    }
                }
                None => (cx, cy),
            });
            match (if inc >= 1 {
                if let Err(e) = game.exec(m.0, m.1) {
                    break e;
                };
                Ok(game.render())
            } else {
                Ok(game.render())
            }) {
                Ok(map) => gameRender(map, cx, cy),
                Err(reason) => {
                    break reason;
                }
            }
            sleep(time::Duration::from_secs_f64(0.1));
        };
        println!(
            "\x1b[2J\x1b[1;1H你死了！\r\n  {} \r\n  分数：{}",
            match r.reason {
                FailReason::CrashedBody => "原因：撞到自己了",
                FailReason::CrashedWall => "原因：撞到墙了",
            },
            r.len
        );
        println!("\r\n");
        sleep(time::Duration::from_secs(1));
        println!("按下<W>以重新开始或按下<S>退出");
        let m = loop {
            sleep(time::Duration::from_secs_f64(0.1));
            (match rx.try_recv().ok() {
                Some(p) => break p,
                None => {}
            });
        };
        if let (0, -1) = m {
            println!("\x1b[2J");
            continue;
        } else {
            break;
        }
    }
    disableInput();
    println!("\x1b[2J\x1b[?25h\x1b[1;1H再会！")
}
