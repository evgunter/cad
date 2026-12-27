#![allow(clippy::all, missing_docs)]
//! 5225's place alone: a square socket with a diamond plug, less the plate that holds it.
use rvlab::*; use topo::BooleanOp::*;
fn main(){ std::panic::set_hook(Box::new(|_|{})); std::thread::Builder::new().stack_size(512<<20).spawn(||{
 let o=(0.0,1.0); let t=(-2.0,5.0); let sq=|x:f64,y:f64,s:f64,z|poly(&[(x,y),(x+s,y),(x+s,y+s),(x,y+s)],z).unwrap();
 let a=run(Subtract,&sq(0.5,0.5,4.0,o),&sq(2.0,2.5,0.5,t)).unwrap().body; let a=run(Union,&a,&poly(&[(2.25,2.5),(2.5,2.75),(2.25,3.0),(2.0,2.75)],o).unwrap()).unwrap().body;
 for (n,b) in [("whole plate",sq(0.0,1.0,4.0,o)),("less a triangle",run(Subtract,&sq(0.0,1.0,4.0,o),&poly(&[(1.5,2.0),(2.5,2.5),(2.0,3.0)],t).unwrap()).unwrap().body)] {
  for (o,on,x,y) in [(Subtract,"b∖a",&b,&a),(Subtract,"a∖b",&a,&b),(Intersect,"a∩b",&a,&b)]{ let k=sites(o,x,y); let mut m=std::collections::BTreeMap::<String,Vec<usize>>::new(); for by in 0..k.max(1){ let r=if k>1{turned(o,x,y,k,by)}else{run(o,x,y)}; m.entry(match r{Err(e)=>e.chars().take(140).collect(),Ok(r)=>{let(g,bad,lost,_)=audit(&r);format!("{} f{} s{} V{:.5} bad{bad:?} lost{lost:?}",census(&r),g.f.len(),r.body.solids().count(),vol(&r.body))}}).or_default().push(by);} for (s,t) in m{println!("{n} {on} of {k} {t:?} {s}");} } }
}).unwrap().join().unwrap(); }
