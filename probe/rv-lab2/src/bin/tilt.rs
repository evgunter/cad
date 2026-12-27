#![allow(clippy::all, missing_docs)]
//! The two slabs of the PR's row, and drawn ones like them, their records by points.
use rvlab::*; use topo::{BooleanOp::*,test_support as fx}; use geom_core::{Vec3,Affine3,Point3};
fn tilted(h:f64,axis:Vec3<f64>,a:f64,at:Vec3<f64>)->Option<B>{ let s=fin(fx::brick::<f64>((-4.0,4.0),(-4.0,4.0),(0.0,h),tol()))?; let m=geom_core::test_support::rigid(&Affine3::rotation_about_axis(Point3::new(0.0,0.0,0.0),axis,a),tol()); let s=topo::transform_rigid(&s,&m).ok()?; let s=topo::transform_rigid(&s,&geom_core::RigidMotion::translation(at).ok()?).ok()?; fin(s) }
fn show(n:&str,a:&B,b:&B){ for (o,on) in [(Subtract,"∖"),(Intersect,"∩")]{ let k=sites(o,a,b); let mut m=std::collections::BTreeMap::<String,Vec<usize>>::new(); for by in 0..k.max(1).min(24){ let r=if k>1{turned(o,a,b,k,by)}else{run(o,a,b)}; m.entry(match r{Err(e)=>format!("ERR {}",&e[..e.len().min(150)]),Ok(x)=>{let(g,bad,lost,sk)=audit(&x);let w=whole(&x,[a,b],&g);let h=format!("{:?}",w.1).bytes().fold(7u64,|h,c|h.wrapping_mul(1099511628211)^c as u64)&0xffffff;format!("{} BODY f{} e{} rec {} {h:x} V{:.4} skip{sk} BAD {bad:?} LOST {lost:?}",census(&x),g.f.len(),g.e.len(),x.contacts().len(),vol(&x.body))}}).or_default().push(by);} for (s,t) in m{println!("{n} {on} of {k} {t:?}: {s}");} } }
fn main(){ std::panic::set_hook(Box::new(|_|{})); std::thread::Builder::new().stack_size(512<<20).spawn(||{
 let u=|a:&B,b:&B|run(Union,a,b).unwrap().body; let p=|c:&[(f64,f64)],t|poly(c,(0.0,t)).unwrap();
 let l=u(&u(&p(&[(2.0,0.5),(1.5,1.0),(1.5,0.5)],1.5),&p(&[(1.0,1.0),(2.0,1.0),(2.0,1.5),(1.0,1.5)],1.0)),&tilted(4.0,Vec3::new(1.0,0.0,0.0),core::f64::consts::FRAC_PI_4,Vec3::new(1.0,1.0,1.0)).unwrap());
 show("1067",&tilted(0.3,Vec3::new(1.0,0.0,0.0),0.5f64.atan(),Vec3::new(2.0,1.5,1.0)).unwrap(),&l);
 let l=u(&p(&[(0.5,0.5),(0.0,1.5),(0.0,0.5)],1.5),&p(&[(1.0,0.0),(0.5,1.0),(0.5,0.0)],1.5));
 show("5158",&tilted(0.3,Vec3::new(0.0,1.0,0.0),0.5f64.atan(),Vec3::new(0.5,1.0,0.0)).unwrap(),&l);
}).unwrap().join().unwrap(); }
