#![allow(clippy::all, missing_docs)]
//! A bored plate less a V-ring that cuts a disc free, and what is done with the result next.
use rvlab::*; use topo::BooleanOp::*;
fn main(){ std::panic::set_hook(Box::new(|_|{})); std::thread::Builder::new().stack_size(1<<30).spawn(||{ let up=(-1.0,3.0); let bx=|x:P2,y:P2,z:P2|poly(&[(x.0,y.0),(x.1,y.0),(x.1,y.1),(x.0,y.1)],z).unwrap();
 for (hn,hs) in [("no hole",vec![]),("hole outside",vec![(0.4,0.4)]),("hole inside",vec![(2.0,2.0)]),("both",vec![(0.4,0.4),(2.0,2.0)])]{ let mut p=bx((0.0,4.0),(0.0,4.0),(0.0,1.0)); for h in &hs{p=run(Subtract,&p,&bx((h.0-0.1,h.0+0.1),(h.1-0.1,h.1+0.1),up)).unwrap().body;}
  let r=match run(Subtract,&p,&vring((2.0,2.0),1.0,0.3).unwrap()){Ok(r)=>{println!("{hn}: ring {}",state(&r));r.body},Err(e)=>{println!("{hn}: ring ERR {e}");continue}};
  for (tn,o,t) in [("∖ all of the disc",Subtract,bx((0.8,3.2),(0.8,3.2),up)),("∩ a square within the disc",Intersect,bx((1.6,2.4),(1.6,2.4),up)),("∩ a far corner",Intersect,bx((3.5,5.0),(3.5,5.0),up)),("∖ a far corner",Subtract,bx((3.5,5.0),(3.5,5.0),up)),("∖ a square hole far off",Subtract,bx((3.4,3.6),(3.4,3.6),up)),("∪ a box far off",Union,bx((6.0,7.0),(6.0,7.0),(0.0,1.0))),("∪ a box on its side",Union,bx((4.0,5.0),(0.0,4.0),(0.0,1.0))),("∖ the lower half",Subtract,bx((-1.0,5.0),(-1.0,5.0),(-1.0,0.5))),("∖ the upper half",Subtract,bx((-1.0,5.0),(-1.0,5.0),(0.5,2.0))),("∖ half the plate",Subtract,bx((2.0,5.0),(-1.0,5.0),up))]{
   for (d,x,y) in [("",&r,&t),(" (turned about)",&t,&r)]{ if !d.is_empty()&&o==Subtract{continue;} println!("{hn}: then {tn}{d}: {}",match run(o,x,y){Ok(b)=>state(&b),Err(e)=>format!("ERR {}",e.chars().take(150).collect::<String>())}); } } }
 }).unwrap().join().unwrap(); }
