#![allow(clippy::all, missing_docs)]
//! Records other than a line's on a face that a parting divides: pyramids' tips, V rings, faces that rest on faces.
use rvlab::*; use topo::{Assembled, BooleanOp::*}; use geom_core::{Point2, Vec3, Affine3, Point3};
type P2=(f64,f64);
fn both(a:&B,b:&B)->Option<B>{ let mut m=(**a).clone(); topo::graft_disjoint_all_keyed(&mut m,&**b).ok()?; let c=topo::finish_assembled(Assembled::of_solids(m),tol()).ok()?; if !c.findings.is_empty(){eprintln!("FINDINGS {:?}",c.findings.iter().map(|f|format!("{f:?}").chars().take(80).collect::<String>()).collect::<Vec<_>>());} Some(c.body) }
fn turn(b:&B,axis:Vec3<f64>,a:f64,by:Vec3<f64>)->Option<B>{ let m=geom_core::test_support::rigid(&Affine3::rotation_about_axis(Point3::new(0.0,0.0,0.0),axis,a),tol()); let t=topo::transform_rigid(b,&m).ok()?; let t=topo::transform_rigid(&t,&geom_core::RigidMotion::translation(by).ok()?).ok()?; fin(t) }
fn wx(y:f64,z:f64,s:f64,w:f64,x:P2)->B{ along_x(&if s<0.0{[(y,z),(y-w,z-1.5),(y+w,z-1.5)]}else{[(y,z),(y+w,z+1.5),(y-w,z+1.5)]},x).unwrap() }
fn wy(x:f64,z:f64,s:f64,w:f64,y:P2)->B{ let b=wx(-x,z,s,w,y); turn(&b,Vec3::new(0.0,0.0,1.0),core::f64::consts::FRAC_PI_2,Vec3::new(0.0,0.0,0.0)).unwrap() }
fn pyr(c:P2,z:f64,s:f64)->B{ run(Intersect,&wx(c.1,z,s,0.3,(c.0-2.0,c.0+2.0)),&wy(c.0,z,s,0.3,(c.1-2.0,c.1+2.0))).unwrap().body }
fn ring(r:f64,z:f64,s:f64,c:P2)->Option<B>{ let v=|x:f64,y:f64|(Point2::new(x,y),0.0); let p=if s<0.0{vec![v(r,0.0),v(r-0.15,-1.5),v(r+0.15,-1.5)]}else{vec![v(r,0.0),v(r+0.15,1.5),v(r-0.15,1.5)]};
  let b=fin(std::panic::catch_unwind(||sweep::test_support::revolved_about_y(p,sweep::Revolution::Full,tol())).ok()?)?; turn(&b,Vec3::new(1.0,0.0,0.0),core::f64::consts::FRAC_PI_2,Vec3::new(c.0,c.1,z)) }
fn show(n:&str,o:topo::BooleanOp,a:&B,b:&B){ let k=sites(o,a,b); let mut seen=std::collections::BTreeMap::<String,Vec<usize>>::new(); let step=(k/12).max(1);
  for by in (0..k.max(1)).step_by(step){ let r=if k>1{turned(o,a,b,k,by)}else{run(o,a,b)}; let s=match r{Err(e)=>format!("ERR {e}"),Ok(x)=>{let(g,bad,lost,skip)=audit(&x);let w=whole(&x,[a,b],&g);let kinds={let mut m=std::collections::BTreeMap::<String,usize>::new();for r in x.contacts().rows(){*m.entry(format!("{:?}",r.record.kind()).split('(').next().unwrap().to_owned()).or_default()+=1;}m}; let h=format!("{w:?}").bytes().fold(7u64,|h,c|h.wrapping_mul(1099511628211)^c as u64); format!("{} BODY f{} e{} s{} rec {kinds:?} skip{skip} V{:.6} h{:x} bad {bad:?} lost {lost:?}",census(&x),g.f.len(),g.e.len(),x.body.solids().count(),vol(&x.body),h&0xffffff)}}; seen.entry(s).or_default().push(by);}
  for (s,b) in seen{println!("{n} {o:?} of {k} turns {b:?}: {s}");} }
fn seq(n:&str,a:&B,ts:&[B]){ let mut l:Option<B>=None; for t in ts{ l=match l{None=>Some(t.clone()),Some(l)=>both(&l,t)}; if l.is_none(){println!("{n}: tool not assembled");break;} } if let Some(l)=&l{show(&format!("{n} [tool ⊔]"),Subtract,a,l);} 
  let mut l:Option<B>=None; for t in ts{ l=match l{None=>Some(t.clone()),Some(l)=>run(Union,&l,t).ok().map(|x|x.body)}; if l.is_none(){println!("{n}: tool not united");break;} } if let Some(l)=&l{show(&format!("{n} [tool ∪]"),Subtract,a,l);}
  let mut p=a.clone(); for (i,t) in ts.iter().enumerate(){ show(&format!("{n} [step {i}]"),Subtract,&p,t); match run(Subtract,&p,t){Ok(x)=>p=x.body,Err(_)=>break} } }
fn main(){ std::panic::set_hook(Box::new(|_|{})); std::thread::Builder::new().stack_size(512<<20).spawn(||{
  let sq=[(0.0,0.0),(4.0,0.0),(4.0,4.0),(0.0,4.0)]; let bot=poly(&sq,(0.0,1.0)).unwrap(); let top=poly(&sq,(1.0,2.0)).unwrap(); let x=(-1.0,5.0);
  let g=|y:f64|wx(y,1.0,-1.0,0.2,x); let gx=|c:f64|wy(c,1.0,-1.0,0.2,x);
  seq("two grooves",&bot,&[g(1.0),g(3.0)]);
  seq("three grooves",&bot,&[g(1.0),g(2.0),g(3.0)]);
  seq("cross grooves",&bot,&[g(1.0),gx(2.0)]);
  seq("cross grooves 2+1",&bot,&[g(1.0),g(3.0),gx(2.0)]);
  seq("groove+pyr",&bot,&[g(2.0),pyr((2.0,1.0),1.0,-1.0)]);
  seq("groove+2pyr",&bot,&[g(2.0),pyr((2.0,1.0),1.0,-1.0),pyr((2.0,3.0),1.0,-1.0)]);
  seq("2groove+3pyr",&bot,&[g(1.0),g(3.0),pyr((2.0,2.0),1.0,-1.0),pyr((3.0,0.5),1.0,-1.0),pyr((3.0,3.5),1.0,-1.0)]);
  seq("2pyr",&bot,&[pyr((2.0,1.0),1.0,-1.0),pyr((2.0,3.0),1.0,-1.0)]);
  for c in [(2.0,2.0),(2.0,2.1)]{
  if let (Some(r1),Some(r2))=(ring(0.5,1.0,-1.0,c),ring(1.2,1.0,-1.0,c)){
    seq("one ring",&bot,&[r1.clone()]); seq("two rings",&bot,&[r1.clone(),r2.clone()]); seq("ring+pyr in",&bot,&[r2.clone(),pyr(c,1.0,-1.0)]); seq("ring+pyr out",&bot,&[r1.clone(),pyr((3.5,3.5),1.0,-1.0)]); seq("ring+groove",&bot,&[r1.clone(),g(0.5)]); seq("ring+2groove",&bot,&[r1.clone(),g(0.5),g(3.5)]); seq("ring in,groove in",&bot,&[r2.clone(),wx(c.1,1.0,-1.0,0.1,(c.0-0.5,c.0+0.5))]);} else {println!("no ring")} }
  let rest=both(&bot,&top).unwrap(); println!("rest records {:?}",topo::test_support::brick::<f64>((0.0,1.0),(0.0,1.0),(0.0,1.0),tol()).faces().count());
  let u=|y:f64|wx(y,1.0,1.0,0.2,x); let ux=|c:f64|wy(c,1.0,1.0,0.2,x);
  seq("rest groove",&rest,&[g(1.0)]);
  seq("rest groove both faces parallel",&rest,&[g(1.0),u(3.0)]);
  seq("rest grooves both faces crossing",&rest,&[g(1.0),ux(2.0)]);
  seq("rest grooves both short crossing",&rest,&[wx(1.0,1.0,-1.0,0.2,(1.0,3.0)),wy(2.0,1.0,1.0,0.2,(0.5,1.5))]);
  seq("rest two grooves",&rest,&[g(1.0),g(3.0)]);
  seq("rest 2+1 crossing",&rest,&[g(1.0),g(3.0),ux(2.0)]);
  let small=both(&bot,&poly(&[(0.5,1.5),(3.5,1.5),(3.5,2.5),(0.5,2.5)],(1.0,2.0)).unwrap()).unwrap();
  seq("small on, grooves beside",&small,&[g(1.0),g(3.0)]);
  seq("small on, grooves under and beside",&small,&[g(1.0),g(2.0)]);
  let two=both(&small,&poly(&[(0.5,0.25),(3.5,0.25),(3.5,0.75),(0.5,0.75)],(1.0,2.0)).unwrap()).unwrap();
  seq("two on, groove between",&two,&[g(1.0)]); seq("two on, grooves",&two,&[g(1.0),g(3.0)]);
 }).unwrap().join().unwrap(); }
