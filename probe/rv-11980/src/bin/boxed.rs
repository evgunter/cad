#![allow(clippy::all, missing_docs)]
//! A box of one length against its members through a Boolean, whole records: chosen touching poses. boxed <from> <to>
use rvlab::R; use geom_core::{Tol,Point2,Decide,Bounds,Interval,Sym,SymBudget,ParamSymbol,sym::with_session,k_stats::{Bracket,Verdict}}; use sweep::test_support::prism_at; use topo::{test_support::finished,BooleanResult};
use core::f64::consts::PI;
#[derive(Clone,Debug)] struct S{scene:usize,move_:usize,op:usize,at:f64,rad:f64,z:usize,short:f64}
fn run<T:topo::AtRestPolicy+Decide+Bounds>(s:&S,by:T)->(String,Vec<Verdict>,usize) where T::Finished: std::ops::Deref<Target=topo::Body<T>>{
 let tol=Tol::witness(); let k=T::from_f64; let o=k(0.0); let by=k(s.at)+by; let sq=0.5; let r=s.rad;
 let blocks:[&[(f64,f64)];5]=[&[(0.0,0.0),(sq,0.0),(sq,sq),(0.0,sq)],&[(0.0,0.0),(-sq,0.0),(-sq,-sq),(0.0,-sq)],&[(0.0,0.0),(0.7,-0.4),(0.7,0.8),(0.0,0.8)],&[(0.0,0.0),(0.0,-0.7),(0.8,-0.7),(0.8,0.7),(-0.8,0.7),(-0.8,0.0)],&[(0.0,0.0),(0.0,sq),(-sq,sq),(-sq,0.0)]];
 let ((ra,rb),(ba,bb))=[((0.0,1.0),(0.0,1.0)),((0.5,1.0),(0.0,1.0)),((1.0,0.5),(0.0,1.0)),((0.0,2.0),(0.5,1.0))][s.z];
 let (gx,gy,gz,gr)=match s.move_{0=>(by,o,o,o),1=>(o,by,o,o),2=>(o,o,by,o),3=>(by*k(0.6),by*k(0.8),o,o),4=>(-by*k(0.8),o,by*k(0.6),o),_=>(o,o,o,by)};
 // rod about (r,0) if odd else (-r,0): its rim touches x = 0 at the origin
 let q=if s.scene%2==0{-1.0}else{1.0}; let rad=k(r)+gr; let base=if q<0.0{0.0}else{PI};
 let angs:Vec<f64>=if s.short>0.0{vec![0.0,s.short,2.0,4.0]}else{vec![0.0,PI/2.0,PI,1.5*PI]}; let n=angs.len();
 let ring:Vec<_>=(0..n).map(|i|{let b=if i+1<n{angs[i+1]}else{2.0*PI}; let (c,sn)=((angs[i]+base).cos(),(angs[i]+base).sin()); let sn=if s.short>0.0{sn}else{sn.round()}; let c=if s.short>0.0&&i>0{c}else{c.round()}; (Point2::new(k(q)*rad+rad*k(c)+gx,rad*k(sn)+gy),k(((b-angs[i])/4.0).tan()))}).collect();
 let bracket=Bracket::open();
 let rod=finished("rod",prism_at::<T>(ring,k(ra)+gz,k(rb),tol),tol); let block=finished("block",prism_at::<T>(blocks[s.scene/2].iter().map(|&(x,y)|(Point2::new(k(x),k(y)),o)).collect(),k(ba),k(bb),tol),tol);
 let pre=bracket.finish(); let _=pre; let bracket=Bracket::open();
 let got=match s.op{0=>topo::subtract(&rod,&block,tol),1=>topo::subtract(&block,&rod,tol),2=>topo::intersect(&rod,&block,tol),3=>topo::union(&rod,&block,tol),_=>topo::union(&block,&rod,tol)};
 let log=bracket.finish(); let a=match got{Ok(BooleanResult::Body(b))=>format!("BODY s{} f{} e{} v{} c{}",b.body.solids().count(),b.body.faces().count(),b.body.edges().count(),b.body.vertices().count(),b.contacts().len()),Ok(_)=>"EMPTY".into(),Err(e)=>format!("ERR {}",format!("{e:?}").split(|c:char|!c.is_alphanumeric()).next().unwrap())};
 (a,log.verdicts,log.escalations.len()) }
fn main(){ std::panic::set_hook(Box::new(|_|{})); let a:Vec<u64>=std::env::args().skip(1).map(|s|s.parse().unwrap()).collect(); let next=std::sync::Arc::new(std::sync::atomic::AtomicU64::new(a[0])); let to=a[1];
 let hs:Vec<_>=(0..4).map(|_|{let next=next.clone();std::thread::Builder::new().stack_size(256<<20).spawn(move||loop{let i=next.fetch_add(1,std::sync::atomic::Ordering::SeqCst);if i>=to{break} println!("{i} {}",std::panic::catch_unwind(||one(i)).unwrap_or("PANIC".into()));}).unwrap()}).collect(); for h in hs{h.join().unwrap();} }
fn one(i:u64)->String{ let r=&mut R(i.wrapping_mul(0x9234_5678_9abc_def1)^99); let e=Tol::witness().eps(); let rad=r.of(&[0.5,0.25,2.0]);
 let short=if r.k(3)==0{let h=r.of(&[10.3,10.8,11.5,14.0])*e; 2.0*(h/(2.0*rad)).sqrt().asin()}else{0.0};
 let s=S{scene:r.k(10),move_:r.k(6),op:r.k(5),at:r.of(&[0.0,0.0,0.4*e,-0.4*e,0.7*e]),rad,z:r.k(4),short}; let w:f64=r.of(&[1e-10,2e-10,1e-9,1e-7,1e-6,1e-5]); let w=if s.at!=0.0{w.min(2e-10)}else{w};
 let mem:Vec<_>=[-1.0,0.0,1.0,0.37,-0.71].iter().map(|z|run::<f64>(&s,z*w)).collect(); let alike=mem.iter().all(|m|*m==mem[0]);
 let mut o=format!("{s:?} w{w:e} | alike {alike} {}",mem[0].0); let fin=|b:std::thread::Result<(String,Vec<Verdict>,usize)>|match b{Err(_)=>"PANIC".to_owned(),Ok(b)=>{ let same=mem.iter().all(|m|m.0==b.0&&m.1==b.1); format!("{}{}{}",if b.2>0{"open"}else{"closed"},if b.2>0{""}else if same{" same"}else if !alike{" PARTS members-differ"}else{" PARTS"},if b.2==0{format!(" {} {}/{}",b.0,b.1.len(),mem[0].1.len())}else{String::new()}) }};
 let c0=std::panic::catch_unwind(||with_session(SymBudget{max_terms:1024,max_degree:64},||run(&s,Sym::param_over(ParamSymbol::new(test_utils::symbol_id("z")),Interval::from_bounds(-w,w),-w,w))).0);
 if std::env::var_os("DIFF").is_some(){ if let Ok(b)=&c0{ for (j,m) in mem.iter().enumerate(){ let p=m.1.iter().zip(&b.1).position(|(x,y)|x!=y); eprintln!("member {j} len {} box {} open {} first at {p:?}",m.1.len(),b.1.len(),b.2); if let Some(p)=p{ for q in p.saturating_sub(3)..(p+4).min(m.1.len()).min(b.1.len()){eprintln!("   {:?}  ||  {:?}",m.1[q],b.1[q]);} } } } }
 let c=c0;
 o+=&format!(" | sym {}",fin(c)); let c=std::panic::catch_unwind(||run::<Interval>(&s,Interval::from_bounds(-w,w))); o+=&format!(" | iv {}",fin(c)); o }
