use arh::*; use geom_brep::curve_pair::{meet,Span}; use geom_core::Band;
/// circles about as small as the zero, one's centre off by its radius: an end of the second on the first's axis
fn main(){for ratio in [1.5,2.0,3.0,10.0]{let mut why=std::collections::BTreeMap::<String,i32>::new();let (mut n,mut odd,mut runs)=(0,0,0);let mut ex=String::new();let mut g=Rng(5);let band=Band::new(1e-6,ratio*1e-6).unwrap();
 for _ in 0..20000{let r=g.r(0.05,1.0)*1e-6;let k1=Con{a:r,b:r,t0:0.,q:0,down:false,c:[0.;3],tilt:0.,da:0.};let ph=g.pick(&[0.,PI/2.,1.]);let k2=Con{c:[-r*ph.cos(),-r*ph.sin(),0.],down:g.n(2)==0,..k1};
  let(c1,c2)=(build::<f64>(&k1),build::<f64>(&k2));let ia=(0.3,0.3+g.r(0.2,6.));let ib=if g.n(2)==0{(ph,ph+g.r(0.2,6.))}else{(ph-g.r(0.2,6.),ph)};
  let(x,y)=(Span::new(&c1,own(&k1,ia)),Span::new(&c2,own(&k2,ib)));if let Err(e)=meet(&x,&y,band){*why.entry(format!("{:?}",e.fault).chars().take(18).collect::<String>()+&format!("{:?}",if let geom_brep::curve_pair::MeetFault::Escalated(d)=e.fault{d.predicate.map(|p|p.to_string())}else{None})).or_insert(0)+=1;}else{*why.entry("answered".to_string()).or_insert(0)+=1;} let a=meet(&x,&y,band).ok().map(|m|m.shares_a_run());let b=meet(&y,&x,band).ok().map(|m|m.shares_a_run());n+=1;
  let mx=overlaps(ia,ib).iter().map(|o|(o.1-o.0)*r).fold(0.,f64::max);
  if a==Some(true)||b==Some(true){runs+=1;if mx<=0.{odd+=1;if ex.is_empty(){ex=format!("r={:.2}e {ia:?} {ib:?} ph {ph} {a:?} {b:?}",r/1e-6)}}}}
 println!("escalation {ratio} zeros: {n} pairs, runs {runs}, of arcs with no common angle {odd} {ex} {why:?}");}}
