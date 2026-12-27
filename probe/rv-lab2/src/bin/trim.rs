#![allow(clippy::all, missing_docs)]
//! work/parting/a-hole-beside-a-groove…: the block, the hole on either side and both, from every first corner.
use rvlab::*; use topo::BooleanOp::*;
fn main(){ std::panic::set_hook(Box::new(|_|{})); std::thread::Builder::new().stack_size(1<<30).spawn(||{ let prof=[(0.0,0.0),(1.5,0.0),(2.0,1.0),(2.5,0.0),(4.0,0.0),(4.0,1.5),(0.0,1.5)]; let tool=poly(&[(-1.0,-1.0),(5.0,-1.0),(5.0,5.0),(-1.0,5.0)],(1.0,3.0)).unwrap();
 for (n,hs) in [("y 3",vec![3.0]),("y .5",vec![0.5]),("both",vec![0.5,3.0])]{ for k in 0..7{ let mut p=prof.to_vec(); p.rotate_left(k); let mut b=along_x(&p,(0.0,2.0)).unwrap(); for &y in &hs{b=run(Subtract,&b,&poly(&[(0.5,y),(1.0,y),(1.0,y+0.5),(0.5,y+0.5)],(-1.0,3.0)).unwrap()).unwrap().body;} let mut o=String::new(); turns(&format!("{n} corner {k}"),Subtract,&b,&tool,99,Some(2),&mut o); let l:std::collections::BTreeSet<String>=o.lines().map(|l|l.splitn(2," n").nth(1).unwrap().chars().take(110).collect()).collect(); println!("{n} corner {k}: {l:?}"); } }
 }).unwrap().join().unwrap(); }
