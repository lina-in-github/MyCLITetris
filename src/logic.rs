use crate::{tools::{crashed, gen_block, l_rotate, r_rotate}, types::{Grid, IntPoint, SIZE_X, SIZE_Y}};
pub enum InputEvent{
    N,LM,RM,HF,TL,TR,H
}
#[derive(Debug)]
pub struct GameStatus{
    pub falling:Grid<bool>,
    pub stay:Grid<bool>,
    pub bias:IntPoint,
    pub stay_updated:bool,
    pub failed:bool,
    pub bias_arch:IntPoint,
    pub halted:bool
}

impl GameStatus{
    pub fn new()->Self{
        GameStatus{
        stay:vec![vec![false;SIZE_X];SIZE_Y],
        falling:gen_block(),
        bias:IntPoint::new((SIZE_X as i32)/2-1,-4),
        stay_updated:true,
        failed:false,
        bias_arch:IntPoint::new(0,0),
        halted:false
        }
    }
    fn try_fall(&mut self)->bool{
        self.bias.y+=1;
        if crashed(&self.falling,& self.stay,self.bias){
            self.bias.y-=1;
            return false;
        };
        true 
    }
    fn try_move(&mut self,dx:i8)->bool{

        self.bias.x+=dx as i32;
        if(crashed(&self.falling,& self.stay,self.bias)){
            self.bias.x-=dx as i32;
            return false;
        };
        true
    }
    fn block_regen(&mut self){
        self.falling=gen_block();
        self.bias=IntPoint::new((SIZE_X as i32)/2-1,-4);
    }
    fn i_on_fall_crash(&mut self)->Option<()>{
    for i in 0..self.falling.len(){
        for j in 0..self.falling[0].len(){
            if self.falling[i][j]{

                *self.stay.get_mut(i+self.bias.y as usize)?.get_mut(j+self.bias.x as usize)?=true;
            }
        }
        self.stay_updated=true;
    };
    self.block_regen();
    self.del_full_line();
    if self.check_fail(){
        self.halted=true;
        self.failed=true;
    }

    Some(())
}
fn check_fail(&self)->bool{
    let mut p=false;
    for i in &self.stay[0]{
        p=p||*i;

    }
    return p
}
fn del_full_line(&mut self){
    let mut idx=0;
    let mut dls:Vec<usize>=vec![];
    for i in &self.stay{
        let mut k=true;
        for j in i{
            k=k&&*j;

        }
        if k{
            dls.push(idx);
        }
        idx+=1;
    }
    let mut cdl=0;
    for i in dls{
        self.stay.remove(i-cdl as usize);
        cdl+=1;
    }
    self.stay=vec![vec![vec![false;SIZE_X];cdl],self.stay.clone()].concat();
}
fn on_fall_crash(&mut self){
    self.i_on_fall_crash();
}
    pub fn process_event(&mut self,event:InputEvent){
        self.stay_updated=false;
        match event{
            InputEvent::H =>{
                self.halted=true;
            }
            InputEvent::N => {
                if !self.try_fall() {
                    self.on_fall_crash()
                };
            },
            InputEvent::LM => {
                self.try_move(-1);

                if !self.try_fall() {
                    self.on_fall_crash()
                };
            },
            InputEvent::RM => {

                self.try_move(1);

                if !self.try_fall() {
                    self.on_fall_crash()
                };
            },
            InputEvent::HF => {
                loop{
                    if !self.try_fall(){break;}
                };
                self.on_fall_crash()
            },
            InputEvent::TL => {
                let i=l_rotate(&self.falling);
                if !crashed(&i, &self.stay, self.bias){
                    self.falling=i;


                };
                if !self.try_fall() {
                    self.on_fall_crash()
                };

            },
            InputEvent::TR => {


                let i=r_rotate(&self.falling);
                if !crashed(&i, &self.stay, self.bias){
                    self.falling=i;
                };
                if !self.try_fall() {
                    self.on_fall_crash()
                };


            },
        }
    }

}mod test{
    use super::*;
    #[test]
    fn t1(){
        let mut a=GameStatus::new();
        
        

    }
    
}