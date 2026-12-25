use arh::*; use geom_core::test_support::RawEnds as _; use geom::{Curve3,StoresFoot}; use geom_brep::curve_pair::{meet,Span,Hit}; use geom_core::{Bounds,Band,Interval,Point3,Real,Size,Vec3,Sym,SymBudget,SymRetry,SymRules}; use geom_core::sym::{ParamSymbol,with_session_retry};
trait E2{fn e(&self)->(f64,f64);} impl E2 for f64{fn e(&self)->(f64,f64){(*self,*self)}} impl E2 for Interval{fn e(&self)->(f64,f64){(geom_core::test_support::RawEnds::lo(*self),geom_core::test_support::RawEnds::hi(*self))}} impl E2 for Sym<Interval>{fn e(&self)->(f64,f64){let i=self.ends().unwrap();(i.lo(),i.hi())}}
/// a over (-0.5, a1), b from b0 to b1 slid by s; second centre off by cy
fn go<T:StoresFoot+E2>(s:T,turn:bool,a1:f64,b:(f64,f64),cy:f64,down:bool)->String{let k=T::from_f64;let z=k(0.);
 let t=if turn{s}else{z};let sl=if turn{z}else{s};let(sn,cs)=t.sin_cos();
 let mk=|y:f64,d:bool|Curve3::circle(Point3::new(z,k(y),z),Vec3::new(z,z,k(if d{-1.}else{1.})),Size::fixture(k(0.5)),Vec3::new(cs,sn,z));
 let(c,d)=(mk(0.,false),mk(cy,down));let x=Span::new(&c,(k(-0.5),k(a1)));let (l,h)=(k(b.0)+sl,k(b.1)+sl);let y=Span::new(&d,if down{(z-h,z-l)}else{(l,h)});
 let band=Band::new(1e-9,1e-8).unwrap();
 [(&x,&y),(&y,&x)].map(|(p,q)|{let br=geom_core::k_stats::Bracket::open();let m=meet(p,q,band);let l=br.finish();let ar=l.verdicts.iter().filter(|v|v.predicate.to_string().contains("ArcsRun")).map(|v|format!("{:?}",v.sign)).collect::<Vec<_>>();
  format!("{} arcs_run={ar:?} open={}",match m{Ok(m)=>format!("run={} at={:?}",m.shares_a_run(),m.points.iter().find_map(|p|if let(Hit::On{t,..},Hit::On{..})=(p.on_a,p.on_b){Some(t.e())}else{None})),Err(_)=>"REF".into()},l.escalations.len())}).join(" | ")}
fn main(){for (turn,a1,b,cy,down,ws) in [(true,1.0,(1.5,5.7),-6e-10,false,vec![0.01,0.1,0.2,0.3,0.31]),(true,1.0,(1.5,5.7),0.0,false,vec![0.3]),(false,1.0,(1.5,5.7),0.0,false,vec![0.05,0.1,0.3]),(false,1.0,(1.6,5.3),0.0,false,vec![0.3,0.45,0.48]),(false,1.0,(1.6,5.3),6e-10,false,vec![0.3,0.45]),(false,1.0,(1.6,5.3),0.0,true,vec![0.3,0.45]),(false,1.0,(2.0,5.0),0.0,false,vec![0.6,0.7]),(false,1.0,(-1.4,-1.0),0.,false,vec![0.3,0.45])]{for w in ws{
  println!("turn {turn} a=(-0.5,{a1}) b={b:?} cy {cy:e} down {down} ±{w}\n  mem {} // {}\n  ival {}",go::<f64>(-w,turn,a1,b,cy,down),go::<f64>(w,turn,a1,b,cy,down),go::<Interval>(Interval::from_bounds(-w,w),turn,a1,b,cy,down));
  println!("  sym  {}",with_session_retry(SymBudget{max_terms:4096,max_degree:128},SymRules::shipped(),SymRetry::kept_atom(),||go(Sym::param_over(ParamSymbol::new(1),Interval::from_bounds(-w,w),-w,w),turn,a1,b,cy,down)).0);}}}
