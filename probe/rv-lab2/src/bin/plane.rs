#![allow(clippy::all, missing_docs)]
//! `plane <from> <to> <turns>`: a plate with holes less V-rings and V-grooves, their solids counted from the drawing.
use rvlab::*; use topo::BooleanOp::*; use std::fmt::Write as _;
#[derive(Clone,Debug)] enum D{Ring(P2,f64),Groove(P2,P2,f64),Poly(Vec<P2>),Round(P2,f64)}
fn within(p:P2,d:&D,z:f64)->bool{ let k=(1.0-z)/1.5; match d{D::Ring(c,r)=>((((p.0-c.0).powi(2)+(p.1-c.1).powi(2)).sqrt())-r).abs()<0.15*k,D::Round(c,r)=>(p.0-c.0).powi(2)+(p.1-c.1).powi(2)<r*r,
  D::Groove(a,b,w)=>{let l=((b.0-a.0).powi(2)+(b.1-a.1).powi(2)).sqrt();let u=((b.0-a.0)/l,(b.1-a.1)/l);let q=(p.0-a.0,p.1-a.1);let t=q.0*u.0+q.1*u.1;t>0.0&&t<l&&(q.1*u.0-q.0*u.1).abs()<w*k},
  D::Poly(v)=>{let mut o=false;for i in 0..v.len(){let(a,b)=(v[i],v[(i+1)%v.len()]);if(a.1>p.1)!=(b.1>p.1)&&p.0<a.0+(p.1-a.1)*(b.0-a.0)/(b.1-a.1){o=!o;}}o}} }
/// Pieces of a section, by a flood fill.
fn count(f:&dyn Fn(P2)->bool)->usize{ let n=520usize; let h=6.4/n as f64; let g:Vec<bool>=(0..n*n).map(|i|f((-1.2003+h*(i%n)as f64,-1.2007+h*(i/n)as f64))).collect(); let mut s=vec![false;n*n]; let mut c=0; for i in 0..n*n{ if !g[i]||s[i]{continue;} let mut size=0; let mut st=vec![i]; s[i]=true; while let Some(j)=st.pop(){size+=1;let(x,y)=(j%n,j/n);for(a,b)in[(x.wrapping_sub(1),y),(x+1,y),(x,y.wrapping_sub(1)),(x,y+1)]{if a<n&&b<n&&g[b*n+a]&&!s[b*n+a]{s[b*n+a]=true;st.push(b*n+a);}}} if size>3{c+=1;} } c }
fn solid(d:&D,s:f64)->Option<B>{ match d{D::Ring(c,r)=>vring(*c,*r,s),D::Groove(a,b,w)=>groove(*a,*b,*w,1.0),D::Poly(v)=>poly(v,(-1.0,3.0)),D::Round(c,r)=>round(*c,*r,(-1.0,3.0))} }
fn doc(seed:u64,max:usize)->String{ let mut out=String::new(); let r=&mut R(seed.wrapping_mul(0x9234_5678_9abc_def1)^4242); let _=(||->Option<()>{
  let u=|r:&mut R,a:f64,b:f64|a+(b-a)*(r.k(4001) as f64)/4000.0;
  let plate=vec![(0.0,0.0),(4.0,0.0),(4.0,4.0),(0.0,4.0)]; let mut p=poly(&plate,(0.0,1.0))?; let mut cut:Vec<D>=vec![];
  let c=(u(r,1.5,2.5),u(r,1.5,2.5)); let rad=u(r,0.7,1.3); let mut tools=vec![D::Ring(c,rad)];
  for _ in 0..1+r.k(3){ let t=match r.k(6){
    0=>D::Ring(c,if rad>1.0{rad-0.55}else{rad+0.4}),
    1=>{let(x,y)=(u(r,0.3,3.7),u(r,0.3,3.7));let z=r.of(&[0.05,0.12]);if (x-c.0).hypot(y-c.1)<0.6{D::Ring((x,y),z+0.2)}else{D::Ring((x,y),0.25)}}
    2=>{let y=if r.k(2)==0{c.1-rad-u(r,0.2,0.4)}else{c.1+rad+u(r,0.2,0.4)};D::Groove((-1.0,y),(5.0,y),0.12)}
    3=>{let x=if r.k(2)==0{c.0-rad-u(r,0.2,0.4)}else{c.0+rad+u(r,0.2,0.4)};D::Groove((x,-1.0),(x,5.0),0.12)}
    4=>{let a=u(r,0.0,3.1);let l=u(r,0.1,0.5*rad);let o=(c.0+u(r,-0.2,0.2),c.1+u(r,-0.2,0.2));D::Groove((o.0-l*a.cos(),o.1-l*a.sin()),(o.0+l*a.cos(),o.1+l*a.sin()),0.08)}
    _=>{let a=u(r,0.0,6.2);let m=rad+u(r,0.25,0.5);D::Groove((c.0+m*a.cos(),c.1+m*a.sin()),(c.0+m*a.cos()-0.4*a.sin(),c.1+m*a.sin()+0.4*a.cos()),0.08)} }; tools.push(t); }
  let pts=|d:&D|->Vec<P2>{match d{D::Ring(c,r)=>(0..200).map(|i|{let t=i as f64*0.0314159;(c.0+r*t.cos(),c.1+r*t.sin())}).collect(),D::Groove(a,b,_)=>(0..=100).map(|i|{let t=i as f64/100.0;(a.0+t*(b.0-a.0),a.1+t*(b.1-a.1))}).collect(),_=>vec![]}};
  let mut kept:Vec<D>=vec![]; for t in &tools{ if kept.iter().all(|k|pts(k).iter().all(|p|pts(t).iter().all(|q|(p.0-q.0).hypot(p.1-q.1)>0.33))){kept.push(t.clone());} } let tools=kept; if tools.len()<2{return None;}
  let mut holes=vec![]; for _ in 0..r.k(4){ let a=u(r,0.0,6.2); let m=match r.k(3){0=>u(r,0.0,0.5*rad),1=>u(r,0.0,rad-0.3),_=>rad+u(r,0.3,0.9)}; let q=(c.0+m*a.cos(),c.1+m*a.sin()); let s=u(r,0.05,0.17); if q.0<0.25||q.1<0.25||q.0>3.75||q.1>3.75{continue;} holes.push(if r.k(3)==0{D::Round(q,s)}else{D::Poly((0..3+r.k(3)).map(|i|{let t=a+6.283185307*i as f64/ 3.0f64.max(3.0+0.0);t}).take(3).map(|t|(q.0+s*t.cos(),q.1+s*t.sin())).collect())}); }
  if std::env::var_os("SHOW").is_some(){eprintln!("{seed} tools {tools:?} holes {holes:?}");}
  for (i,h) in holes.iter().enumerate(){ match run(Subtract,&p,&solid(h,0.0)?){Ok(x)=>{p=x.body;cut.push(h.clone());},Err(e)=>{writeln!(out,"{seed}/h{i} ERR {}",&e[..60.min(e.len())]).unwrap();}} }
  let bored=p.clone(); let seam=u(r,0.0,6.2);
  // one after the other, from either end
  for rev in [false,true]{ let mut ts=tools.clone(); if rev{ts.reverse();} let mut p=bored.clone(); let mut done=cut.clone(); for (i,t) in ts.iter().enumerate().take(2){ done.push(t.clone()); let w=count(&|q|q.0>0.0&&q.0<4.0&&q.1>0.0&&q.1<4.0&&!done.iter().any(|d|within(q,d,0.013))); match turns(&format!("{seed}/step{rev}{i}"),Subtract,&p,&solid(t,seam)?,max,Some(w),&mut out){Some(x)=>p=x,None=>{done.pop();}} } }
  // as one tool
  let mut tool:Option<B>=None; for t in &tools{ let s=solid(t,seam)?; tool=match tool{None=>Some(s),Some(l)=>run(Union,&l,&s).ok().map(|x|x.body)}; if tool.is_none(){break;} } let tool=tool?;
  let sect=|q:P2|q.0>0.0&&q.0<4.0&&q.1>0.0&&q.1<4.0&&!cut.iter().chain(&tools).any(|d|within(q,d,0.013)); let w=count(&sect); if w!=count(&|q:P2|q.0>0.0&&q.0<4.0&&q.1>0.0&&q.1<4.0&&!cut.iter().chain(&tools).any(|d|within(q,d,0.5))){return None;}
  let x=turns(&format!("{seed}/one"),Subtract,&bored,&tool,max,Some(w),&mut out);
  let wide=poly(&[(-1.0,-1.0),(5.0,-1.0),(5.0,5.0),(-1.0,5.0)],(0.0,1.0))?;
  if let Ok(m)=run(Subtract,&wide,&tool){ turns(&format!("{seed}/meet"),Intersect,&bored,&m.body,max,Some(w),&mut out); turns(&format!("{seed}/teem"),Intersect,&m.body,&bored,max,Some(w),&mut out); }
  if let Some(x)=x.filter(|_|seed%2==0){ let bx=(u(r,0.4,3.0),u(r,0.4,3.0)); let v=vec![bx,(bx.0+u(r,0.3,2.0),bx.1),(bx.0+1.1,bx.1+u(r,0.4,2.0)),(bx.0,bx.1+0.9)]; let b=poly(&v,(0.0,1.0))?; let d=D::Poly(v); let full=poly(&match &d{D::Poly(v)=>v.clone(),_=>vec![]},(-1.0,3.0))?;
    turns(&format!("{seed}/then∖"),Subtract,&x,&full,max,Some(count(&|q|sect(q)&&!within(q,&d,0.013))),&mut out);
    turns(&format!("{seed}/then∩"),Intersect,&x,&full,max,Some(count(&|q|sect(q)&&within(q,&d,0.013))),&mut out);
    turns(&format!("{seed}/then∪"),Union,&x,&b,max,Some(count(&|q|sect(q)||within(q,&d,0.013))),&mut out); }
  Some(()) })(); out }
fn main(){ let a:Vec<u64>=std::env::args().skip(1).map(|s|s.parse().unwrap()).collect(); std::panic::set_hook(Box::new(|_|{})); let next=std::sync::Arc::new(std::sync::atomic::AtomicU64::new(a[0])); let(to,t)=(a[1],a[2]as usize);
  let hs:Vec<_>=(0..4).map(|_|{let next=next.clone();std::thread::Builder::new().stack_size(256<<20).spawn(move||loop{let s=next.fetch_add(1,std::sync::atomic::Ordering::SeqCst);if s>=to{break}let d=std::panic::catch_unwind(||doc(s,t)).unwrap_or_else(|_|format!("{s} DOCPANIC\n"));print!("{d}");}).unwrap()}).collect(); for h in hs{h.join().unwrap();} }
