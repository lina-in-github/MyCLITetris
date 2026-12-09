use crate::types::{Grid, IntPoint};

pub fn gen_block() -> Grid<bool> {
    let v = [
        vec!["####"],
        vec![" # ", "###"],
        vec!["#  ", "###"],
        vec!["## ", " ##"],
        vec!["##", "##"],
    ];
    let gv: Vec<Grid<bool>> = v
        .iter()
        .map(|x| {
            x.iter()
                .map(|y| {
                    y.as_bytes()
                        .iter()
                        .map(|c| match c {
                            b'#' => true,
                            b' ' => false,
                            _ => panic!("error"),
                        })
                        .collect()
                })
                .collect()
        })
        .collect();
    let mut raw_block = gv[rand::random_range(0..gv.len())].clone();
    for _ in 0..rand::random_range(0..4) {
        raw_block = r_rotate(&raw_block);
    }
    if rand::random_bool(0.5) {
        raw_block = flip(&raw_block);
    }
    raw_block
}
pub fn flip(g: &Grid<bool>) -> Grid<bool> {
    let mut p: Grid<bool> = vec![vec![false; g.len()]; g[0].len()];
    for i in 0..g.len() {
        for j in 0..g[0].len() {
            p[j][i] = g[i][j];
            //println!("{:?}",g[i][j]);
        }
    }
    p
}
pub fn r_rotate(g: &Grid<bool>) -> Grid<bool> {
    let mut p: Grid<bool> = vec![vec![false; g.len()]; g[0].len()];
    for i in 0..g.len() {
        for j in 0..g[0].len() {
            p[j][g.len() - i - 1] = g[i][j];
            //println!("{:?}",g[i][j]);
        }
    }
    p
}
pub fn l_rotate(g: &Grid<bool>) -> Grid<bool> {
    let mut p: Grid<bool> = vec![vec![false; g.len()]; g[0].len()];
    for i in 0..g.len() {
        for j in 0..g[0].len() {
            p[g[0].len() - j - 1][i] = g[i][j];
        }
    }
    p
}
fn i_crashed(g: &Grid<bool>, mp: &Grid<bool>, bias: IntPoint) -> bool {
    for i in 0..g.len() {
        for j in 0..g[0].len() {
            if g[i][j] {
                let iy = usize::try_from(bias.y).ok();
                let ix = usize::try_from(bias.x).ok();
                match (ix, iy) {
                    (Some(x), Some(y)) => {
                        if let Some(&v) = mp.get(i + y).and_then(|n| n.get(j + x)) {
                            if v {
                                return true;
                            }
                        } else {
                            return true;
                        }
                    }
                    (None, Some(_)) => {
                        return true;
                    }
                    (_, _) => {}
                }
            }
        }
    }
    false
}

pub fn crashed(g: &Grid<bool>, mp: &Grid<bool>, bias: IntPoint) -> bool {
    i_crashed(g, mp, bias)
}

pub fn init_input() {
    crossterm::terminal::enable_raw_mode().ok();
}
pub fn disable_input() {
    crossterm::terminal::disable_raw_mode().ok();
}
#[cfg(test)]
mod test {
    use super::*;
    #[test]
    fn t1() {
        let a = gen_block();
        println!("{:?}", a);
        println!("{:?}", l_rotate(&a));
    }
}
