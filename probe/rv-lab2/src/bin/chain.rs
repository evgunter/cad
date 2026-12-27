#![allow(clippy::all, missing_docs)]
//! Two edges in one face that share an end: records by route and order.
use rvlab::*; use topo::BooleanOp::{self,*};
fn show(n:&str,o:BooleanOp,a:&B,b:&B){ let k=sites(o,a,b); let mut m=std::collections::BTreeMap::<String,Vec<usize>>::new(); for by in 0..k.max(1){ let r=if k>1{turned(o,a,b,k,by)}else{run(o,a,b)}; m.entry(match r{Err(e)=>format!("ERR {}",&e[..e.len().min(110)]),Ok(x)=>{let(g,bad,lost,_)=audit(&x);format!("{} BODY f{} e{} s{} rec {} V{:.4} bad{} LOST {:?}",census(&x),g.f.len(),g.e.len(),x.body.solids().count(),x.contacts().len(),vol(&x.body),bad.len(),lost)}}).or_default().push(by);} for (s,t) in m{println!("{n} of {k} {t:?}: {s}");} }
fn main(){ std::panic::set_hook(Box::new(|_|{})); std::thread::Builder::new().stack_size(512<<20).spawn(||{
 let plate=poly(&[(0.0,0.0),(4.0,0.0),(4.0,4.0),(0.0,4.0)],(0.0,1.0)).unwrap();
 let v=poly(&[(1.5,0.0),(3.0,0.5),(2.0,1.5)],(-1.0,3.0)).unwrap();
 let v2=poly(&[(1.5,0.0),(2.0,1.0),(1.0,1.0)],(-1.0,3.0)).unwrap();
 for (vn,v) in [("skew",&v),("even",&v2)]{ for (wn,w) in [("ends at it",along_x(&[(0.0,0.75),(1.0,0.5),(1.0,1.0)],(0.0,1.5))),("ends at it, from 0.5",along_x(&[(0.0,0.75),(1.0,0.5),(1.0,1.0)],(0.5,1.5))),("mid",along_x(&[(0.0,0.5),(1.0,0.25),(1.0,0.75)],(0.5,1.5))),("through",along_x(&[(0.0,0.5),(1.0,0.25),(1.0,0.75)],(0.5,2.5))),("through all",along_x(&[(0.0,0.5),(1.0,0.25),(1.0,0.75)],(-1.0,5.0)))]{ let w=w.unwrap();
  for (un,a,b) in [("v∪w",v,&w),("w∪v",&w,v)]{ match run(Union,a,b){Err(e)=>println!("{vn} {wn} {un} union {e}"),Ok(t)=>{ show(&format!("{vn}/{wn}/{un} plate∖T"),Subtract,&plate,&t.body); } } }
  match run(Subtract,&plate,v){Ok(p)=>show(&format!("{vn}/{wn} (plate∖v)∖w"),Subtract,&p.body,&w),Err(e)=>println!("{e}")}
  match run(Subtract,&plate,&w){Ok(p)=>show(&format!("{vn}/{wn} (plate∖w)∖v"),Subtract,&p.body,v),Err(e)=>println!("{vn}/{wn} plate∖w {}",&e[..90])}
 } }
}).unwrap().join().unwrap(); }
