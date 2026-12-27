#![allow(clippy::all, missing_docs)]
//! The least document whose record is lost, and what is done with its body next.
use rvlab::*; use topo::BooleanOp::*;
fn say(r:Result<topo::BooleanBody<f64>,String>)->String{ match r{Err(e)=>e.chars().take(170).collect(),Ok(x)=>{let(g,bad,lost,_)=audit(&x);format!("{} BODY f{} e{} s{} rec {:?} V{:.5} bad{} LOST {:?}",census(&x),g.f.len(),g.e.len(),x.body.solids().count(),x.contacts().rows().iter().map(|r|{let[a,b]=r.record.cells();format!("{}|{}",said(&g,a).chars().take(60).collect::<String>(),said(&g,b).chars().take(60).collect::<String>())}).collect::<Vec<_>>(),vol(&x.body),bad.len(),lost)}} }
fn main(){ std::panic::set_hook(Box::new(|_|{})); std::thread::Builder::new().stack_size(512<<20).spawn(||{
 let sq=[(0.0,0.0),(4.0,0.0),(4.0,4.0),(0.0,4.0)]; let plate=poly(&sq,(0.0,1.0)).unwrap();
 let v=poly(&[(1.5,0.0),(3.0,0.5),(2.0,1.5)],(-1.0,3.0)).unwrap(); let w=along_x(&[(0.0,0.5),(1.0,0.25),(1.0,0.75)],(0.5,1.5)).unwrap();
 let t=run(Union,&w,&v).unwrap().body; let r=run(Subtract,&plate,&t).unwrap(); println!("plate∖(w∪v): {}",say(run(Subtract,&plate,&t)));
 eprintln!("--");
 let r=r.body; let b=|x:(f64,f64),y:(f64,f64),z:(f64,f64)|poly(&[(x.0,y.0),(x.1,y.0),(x.1,y.1),(x.0,y.1)],z).unwrap();
 for (n,c) in [("half in x",b((1.5,9.0),(-1.0,9.0),(-1.0,3.0))),("across the edge",b((1.0,2.0),(-1.0,0.25),(-1.0,3.0))),("above .7",b((-1.0,9.0),(-1.0,9.0),(0.7,3.0))),("flush y=0",b((1.0,2.0),(-1.0,0.0),(0.0,1.0))),("flush y=0 above",b((1.0,2.0),(-1.0,0.0),(0.6,1.0))),("fills",v.clone()),("w",w.clone()),("the tool",t.clone()),("plate",plate.clone()),("on top",b((1.0,2.0),(0.0,1.0),(1.0,2.0))),("box far",b((3.0,3.5),(2.0,3.0),(-1.0,2.0)))] {
  for (o,on) in [(Union,"∪"),(Intersect,"∩"),(Subtract,"∖")]{ println!("R {on} {n}: {}",say(run(o,&r,&c))); println!("{n} {on} R: {}",say(run(o,&c,&r))); } }
}).unwrap().join().unwrap(); }
