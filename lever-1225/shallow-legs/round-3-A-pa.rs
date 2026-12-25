#![allow(warnings, clippy::all)]
use geom_core::{Interval,Real,Bounds};
use geom_core::test_support::RawEnds as _;
type I=Interval;
fn k(x:f64)->I{I::from_f64(x)}
fn leg(nm:&str,pen:f64,oy:f64,s:f64,sl:f64,wall:f64){
  // y of pen and heading through the stored frame rows (u.y=s, v.y=1, w.y=-s), x=0,z=0
  let n=(k(1.0)*k(1.0)+k(sl)*k(sl)).sqrt(); let (hx,hy)=(k(1.0)/n,k(sl)/n);
  let y=k(0.0)*k(s)+k(pen)*k(1.0)+k(0.0)*k(-s)+k(oy);
  let d=hx*k(s)+hy*k(1.0)+k(0.0)*k(-s);
  let q=(k(wall)-y)/d; println!("{nm}: [{:?},{:?}] width {:.3e} eps",q.lo(),q.hi(),(q.hi()-q.lo())/1e-9);
}
fn canal(y0:f64,rel:bool){
  let mut y=if rel{k(0.0)}else{k(y0)}; let mut t=y0;
  for j in 0..8{ let b=-(0.0001+1e-6*j as f64); y=y+k(b).sin()*k(100.0+0.137*j as f64); t+=b.sin()*(100.0+0.137*j as f64);}
  let tgt=((t-0.006)*1000.0).round()/1000.0;
  let g=if rel {(k(tgt)-k(y0))-y} else {k(tgt)-y}; let q=g*k(10000.0);
  println!("canal y0={y0} offset={rel}: half-width {:.3e} eps",(q.hi()-q.lo())/2e-9);
}
fn main(){
  leg("probe 1e-6",599.999999,-1.1368683772161603e-13,6.123233995736766e-17,1e-6,600.0);
  leg("probe 1e-5",599.99999,-1.1368683772161603e-13,6.123233995736766e-17,1e-5,600.0);
  leg("probe 1e-7",599.9999999,-1.1368683772161603e-13,6.123233995736766e-17,1e-7,600.0);
  leg("frame rounded, model near 0",-1e-6,-1.1368683772161603e-13,0.0,1e-6,0.0);
  canal(600.0,false);canal(600.0,true);
}
