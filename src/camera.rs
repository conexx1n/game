use glam::Vec2;
use std::f32::consts::TAU;

#[derive(Default)]
pub struct Camera { pub yaw:f32, pending:f32 }
impl Camera {
    pub fn motion(&mut self, dx:f64, sensitivity:u8){
        if dx.is_finite(){self.pending += dx as f32 * (0.00045+0.00405*sensitivity as f32/100.);}
    }
    pub fn advance(&mut self,dt:f32){
        let turn=self.pending*(1.-(-dt*58.).exp());
        self.pending-=turn;
        self.yaw=(self.yaw+turn).rem_euclid(TAU);
    }
    pub fn stop(&mut self){self.pending=0.;}
    pub fn basis(&self)->Basis{let (s,c)=self.yaw.sin_cos();Basis{right:Vec2::new(c,s),down:Vec2::new(-s,c)}}
}
#[derive(Clone,Copy)]
pub struct Basis {pub right:Vec2,pub down:Vec2}
impl Basis{
    pub fn world(self,x:f32,z:f32)->Vec2{self.right*x+self.down*z}
    pub fn local(self,x:f32,z:f32)->Vec2{let p=Vec2::new(x,z);Vec2::new(p.dot(self.right),p.dot(self.down))}
}
