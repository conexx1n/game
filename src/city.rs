//! One footprint classifier for the street atlas, saves and navigation. Coordinates are in world units.
use crate::world::{ALLEY,BLOCK,NORTH};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Tile{Block,Street,Alley,Square,Island,Court,Canal,Bridge,Footbridge,Quay,Edge}
impl Tile{pub fn open(self)->bool{!matches!(self,Self::Block|Self::Island|Self::Canal|Self::Edge)}}
pub fn canal(row:i32)->bool{row==2||row==16}
pub fn crossing(n:i32)->Option<f32>{match n.rem_euclid(5){0|3=>Some(90.),1=>Some(31.),_=>None}}
pub fn plaza(row:i32,n:i32)->bool{!canal(row)&&row>=1&&(n+row*2).rem_euclid(5)==2}
pub fn style(row:i32,n:i32)->i32{(n+3*row).rem_euclid(6)}
pub fn tile(x:f32,z:f32)->Tile{
 use Tile::*;
 if !(-575. ..=6080.).contains(&x)||!(NORTH..=145.).contains(&z){return Edge;}
 let row=(-z/BLOCK).floor() as i32;let d=-z-row as f32*BLOCK;
 if d<=145.||d>=BLOCK-145.{return Street;}
 if !(0..29).contains(&row){return Edge;}
 let n=(x/ALLEY).round()as i32;let u=x-n as f32*ALLEY;let v=d-400.;
 if canal(row){if v.abs()>150.{return Quay;}
 return match crossing(n){Some(w) if u.abs()<=w=>if w>40.{Bridge}else{Footbridge},_=>Canal};}
 if plaza(row,n){let r=u*u+v*v;return if r<53.*53.{Island}else if r<194.*194.{Square}else if u.abs()<77.{Alley}else{Block};}
 let col=(x/ALLEY).floor()as i32;let offset=x-col as f32*ALLEY;
 if !plaza(row,col)&&!plaza(row,col+1)&&style(row,col)==2 && (offset/ALLEY-(d-145.)/510.).abs()<0.145{return Alley;}
 if row==0&&(n==0||n==1)||row==1&&n==1{return if u.abs()<=72.{Alley}else{Block};}
 match style(row,n){
  0|5=>{let t=(d-145.)/510.;let bend=if style(row,n)==0{109.}else{-85.};if (u-bend*4.*t*(1.-t)).abs()<62.{return Alley;}},
  1=>{if d<356.&&u.abs()<42.||u.abs()<139.&&(330. ..520.).contains(&d){return Court;}},
  4=>{if d>343.&&u.abs()<41.||d<268.&&u.abs()<52.{return Alley;}},
  _=>if u.abs()<=72.{return Alley;},
 }Block
}
pub fn open(area:u8,x:f32,z:f32)->bool{if area==0{tile(x,z).open()}else{crate::world::pavement(x,z)}}
pub fn line(area:u8,x:f32,z:f32,u:f32,v:f32)->bool{
 if area!=0{return crate::world::passage(x,z,u,v);}
 let count=((x-u).hypot(z-v)/7.).ceil().clamp(1.,4096.)as i32;
 (1..=count).all(|i|{let k=i as f32/count as f32;open(area,x+(u-x)*k,z+(v-z)*k)})
}
pub fn shore(x:f32,z:f32)->f32{if open(0,x,z){return z;}for i in 1..=205{for s in [-1.,1.]{let v=z+s*4.*i as f32;if open(0,x,v){return v;}}}crate::world::street(z)}
pub fn label(x:f32,z:f32)->Option<&'static str>{match tile(x,z){Tile::Square=>Some("Площадь памяти"),Tile::Court=>Some("Глухой двор"),Tile::Bridge=>Some("Автомост"),Tile::Footbridge=>Some("Пешеходный мост"),Tile::Quay=>Some("Набережная канала"),_=>None}}
