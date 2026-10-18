
    use std::ops::{Index, IndexMut};

use crate::types::{Grid, IntPoint, SIZE_X};

    fn spread(count:i8)->Vec<IntPoint>{
        if count<0{
            panic!("disallowed argument")
        }
        if count==0{
            let ret:Vec<IntPoint>=vec![];
            ret
        }
        else if count==1{
            vec![IntPoint::new(0,0)]
        }else{
            let m=spread(count-1);
            let k=m[m.len()-1];
            let rc=rand::random_range(0..4);
            let dx=(rc%2)*(if(rc/2==0){1}else{-1});
            let dy=(((rc%2)+1)%2)*(if(rc/2==0){1}else{-1});
            //println!("{}:{},{}",rc,dx,dy);

            vec![m,vec![IntPoint{x:k.x+dx,y:k.y+dy}]].concat()
        }
    }
pub fn gen_block()->Grid<bool>{
    let p=spread(4);
    //println!("{:?}",p);
    let (mut mx,mut my,mut lx,mut ly)=(0,0,0,0);
    let mut flg_init=true;
    for i in &p{
        if flg_init{
            mx=i.x;
            lx=i.x;
            my=i.y;
            ly=i.y;
            flg_init=false;
        }else{
            mx=if i.x>mx {i.x} else {mx}; 
            lx=if i.x>lx {lx} else {i.x};
            
            my=if i.y>my {i.y} else {my}; 
            ly=if i.y>ly {ly} else {i.y};
        }
    }
    //println!("{}--{},{}--{}",mx,lx,my,ly);
    let mut res=vec![vec![false;(mx-lx+1) as usize];(my-ly+1) as usize];
    for i in p{
        res[IntPoint::new(i.x-lx,i.y-ly)]=true;
    }
    res



}
pub fn r_rotate(g:&Grid<bool>)->Grid<bool>{
    let mut p:Grid<bool>=vec![vec![false;g.len()];g[0].len()];
    for i in 0..g.len(){
        for j in 0..g[0].len(){
            p[j][g.len()-i-1]=g[i][j];
            //println!("{:?}",g[i][j]);
        }
    };
    p
}
pub fn l_rotate(g:&Grid<bool>)->Grid<bool>{
    let mut p:Grid<bool>=vec![vec![false;g.len()];g[0].len()];
    for i in 0..g.len(){
        for j in 0..g[0].len(){
            p[g[0].len()-j-1][i]=g[i][j];
        }
    };
    p
}
fn i_crashed(g:&Grid<bool>,mp:&Grid<bool>,bias:IntPoint)->Option<bool>{
    for i in 0..g.len(){
        for j in 0..g[0].len(){
            if g[i][j]{
                if *mp.get(i+bias.y as usize)?.get(j+bias.x as usize)?{
                    return Some(true);
                }
            }
        }
    }
    Some(false)

}

pub fn crashed(g:&Grid<bool>,mp:&Grid<bool>,bias:IntPoint)->bool{
match i_crashed(g, mp, bias){
    Some(v) => v,
    None => (bias.y>=0)||(bias.x<0)
        ||((bias.x as usize+g[0].len())>=SIZE_X),
}
}

pub fn init_input() {
    crossterm::terminal::enable_raw_mode().ok();
}
pub fn disable_input() {
    crossterm::terminal::disable_raw_mode().ok();
}
#[cfg(test)]
mod test{
    use super::*;
    #[test]
    fn t1(){
        let a=gen_block();
        println!("{:?}",a);
        println!("{:?}",l_rotate(&a));
        

    }
    
}