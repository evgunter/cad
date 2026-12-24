use std::sync::Arc;
use geom::{Curve3,NurbsCurve3,Surface,Frame};
use geom_core::{Band,Interval,Point3,Vec3,Tol,Real,Bounds};
use geom_core::spline::KnotVector;
use geom_brep::*;
use slotmap::SlotMap;
fn band()->Band{Band::linear(Tol::witness()).unwrap()}
fn cyl<T:geom_core::Decide>(r:f64,at:[f64;3],ax:[f64;3])->Surface<T>{ let a=Vec3::new(ax[0],ax[1],ax[2]).normalize(); let u=if a.x.abs()<0.9{Vec3::unit_x()}else{Vec3::unit_y()}; let u=(u-a*u.dot(a)).normalize();
  Surface::Cylinder{frame:Frame::new(Point3::new(at[0],at[1],at[2]),a,u),radius:geom::Radius::fixture(r,Tol::witness())}.fixture_at(geom_core::lift::Embed)}
fn ball(r:f64,at:[f64;3])->Surface<f64>{ Surface::Sphere{frame:Frame::new(Point3::new(at[0],at[1],at[2]),Vec3::unit_z(),Vec3::unit_x()),radius:geom::Radius::fixture(r,Tol::witness())}}
fn plane<T:geom_core::Decide>()->Surface<T>{ Surface::Plane{frame:Frame::new(Point3::origin(),Vec3::unit_z(),Vec3::unit_x())}.fixture_at(geom_core::lift::Embed)}
fn attach(c:&Curve3<f64>,(t0,t1):(f64,f64),s1:Surface<f64>,s2:Surface<f64>,kept:&[Kept<f64>])->Result<EdgeCurve<f64>,CertifyError>{
  let mut ar:SlotMap<SurfaceKey,Surface<f64>>=SlotMap::with_key(); let(k1,k2)=(ar.insert(s1),ar.insert(s2));
  EdgeCurve::attach(EdgeCurveSpec{description:EdgeDescriptionSpec::Intersection{pair:SurfacePair::new(k1,k2),selector:CurveSelector::Witness(c.mid_point(t0,t1))},carrier:c.clone(),param_start:t0,param_end:t1},
   c.eval(t0),c.eval(t1),|k|ar.get(k).cloned().ok_or(SurfaceMiss::Stale),ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),band(),None,kept)}
fn main(){
  // P1: is limb 2 of a deriving edge read over the edge's span or over the net's whole domain?
  let n=24; let ps:Vec<f64>=(0..=n).map(|i|i as f64/n as f64).collect();
  let pts:Vec<_>=ps.iter().map(|&s|{let a=1.5*s;let z=if s>0.7{0.05*(s-0.7)}else{0.0};Point3::new(a.cos(),a.sin(),z)}).collect();
  let net=NurbsCurve3::interpolate_with_params(&pts,3,&ps).unwrap();
  let good:Vec<_>=ps.iter().map(|&s|{let a=1.5*s;Point3::new(a.cos(),a.sin(),0.0)}).collect();
  let gnet=NurbsCurve3::interpolate_with_params(&good,3,&ps).unwrap();
  for (what,c) in [("clean net, piece [0,.25]",Curve3::Nurbs(Arc::new(gnet.clone()))),("same net leaving the plane past .7, piece [0,.25]",Curve3::Nurbs(Arc::new(net.clone()))),("that net cut to [0,.25]",Curve3::Nurbs(Arc::new(net.split_at(0.25).unwrap().0)))]{
    let r=attach(&c,(0.0,0.25),cyl(1.0,[0.;3],[0.,0.,1.]),plane(),&[]); println!("P1 {what}: {}",match r{Ok(_)=>"attached".into(),Err(e)=>format!("{e:?}").chars().take(200).collect::<String>()});
  }
  let _=KnotVector::clamped(vec![0.,0.,1.,1.],1);
  // P2 exact run back
  let fr=Frame::new(Point3::new(0.1,-0.0,0.0),Vec3::unit_z(),Vec3::unit_x());
  for off in [0.0,-0.0,0.3]{ let c=Curve3::Spiric{frame:fr.clone(),ring:geom::RingTorus::fixture(2.0,0.5,Tol::witness()),offset:off};
    let b=carrier_run_back(&c); let bb=carrier_run_back(&b);
    println!("P2 spiric offset {off:?}: twice same bits {} ; same_content {}",bb.same_content_by(&c,f64::same_value),bb.same_content(&c));
    for t in [0.1,1.0,3.0]{ assert!((b.eval(-t)-c.eval(t)).norm()<1e-14); } }
  for (what,c) in [("line",Curve3::line(Point3::new(0.0,-0.0,1.0),geom::stated_direction(Vec3::new(0.6,-0.0,0.8)))),("circle",Curve3::circle(Point3::new(0.,-0.,1.),Vec3::unit_z(),geom_core::Size::fixture(1.3),Vec3::unit_x())),("net",Curve3::Nurbs(Arc::new(gnet.clone())))]{
    let b=carrier_run_back(&c); println!("P2 {what}: twice same bits {}",carrier_run_back(&b).same_content_by(&c,f64::same_value));
    let ci=c.fixture_at::<Interval>(geom_core::lift::Embed); let bi=carrier_run_back(&ci); println!("P2 {what}: at Interval twice same {} ; run back of lift is lift of run back {}",carrier_run_back(&bi).same_content_by(&ci,Interval::same_value),bi.same_content_by(&b.fixture_at::<Interval>(geom_core::lift::Embed),Interval::same_value)); }
  for (a,b) in [(0.1,0.3),(1e-300,1.0/3.0),(-0.7,0.123456789)]{ let t=Interval::from_bounds(a,b); let m=Interval::zero()-t; let e=m.ends().unwrap(); println!("P2 0-[{a},{b}] = [{},{}] exact {}",e.lo(),e.hi(),e.lo()== -b&&e.hi()== -a); }
  // P4 loop certificate
  let (w,s)=(cyl::<f64>(0.3,[0.1,0.,0.],[0.,0.,1.]),ball(1.0,[0.;3]));
  let SectionRead::Built(sec)=pair_section(&w,&s,None,None::<geom_core::NoLane>,band()).unwrap() else {panic!()};
  let car=sec.carry(Some(SsiLane::marched()),band()).unwrap();
  println!("P4 components {}",car.components().len());
  let c=&car.components()[0]; let cert=c.certificate().unwrap(); let Curve3::Periodic(p)=c.carrier() else {panic!()};
  let (b0,b1)=p.base_span(); let (w0,w1)=p.view_window(); println!("base {b0} {b1} window {w0} {w1} period {}",b1-b0);
  let q=|a:f64,b:f64|(cert.covers(c.carrier(),(a,b),[&w,&s],band()), p.clamped_view((a,b)).is_ok());
  let t=b1-b0; for (what,a,b) in [("ulp below the opening",b0.next_down(),b0+0.5*t),("at it",b0,b0+0.5*t),("whole",b0,b1),("whole, an ulp more",b0,b1.next_up()),("across",b0+0.7*t,b0+1.4*t),("to window end",w1-0.5*t,w1),("an ulp past the window",w1-0.5*t,w1.next_up()),("1.4 turns",b0+0.1*t,b0+1.5*t),("two turns",w0,w1),("third turn",w1+0.1*t,w1+0.5*t),("reversed ends",b0+0.5*t,b0+0.2*t),("nan",f64::NAN,1.0)]{ println!("P4 {what}: (covers, has a view) = {:?}",q(a,b)); }
  // max deviation of a view past the turn against the base opening
  let v=p.clamped_view((b0+0.7*t,b0+1.4*t)).unwrap(); let bo=p.base_opening(); let mut m=0.0f64; for i in 0..=2000{ let x=b0+t*(0.7+0.7*i as f64/2000.0); let y=if x>b1{x-t}else{x}; m=m.max((v.eval(x)-bo.eval(y)).norm()); } println!("P4 view past the turn stands off the opening by {m:e}");
  // P5 same surface stated differently
  let w2=cyl::<f64>(0.3,[0.1,0.,0.5],[0.,0.,1.]); println!("P5 same cylinder, frame moved along its axis: covers {}",cert.covers(c.carrier(),(b0,b1),[&w2,&s],band()));
  println!("P5 swapped {} twice {}",cert.covers(c.carrier(),(b0,b1),[&s,&w],band()),cert.covers(c.carrier(),(b0,b1),[&s,&s],band()));
  let b2=Band::linear(Tol::new(1e-8).unwrap()).unwrap(); println!("P5 wider band {}",cert.covers(c.carrier(),(b0,b1),[&w,&s],b2));

  // P6: what a deriving edge on a cone costs, whole net and a span against its cut net
  { let k=Surface::Cone{frame:Frame::new(Point3::new(0.,0.,1.2),Vec3::unit_z(),Vec3::unit_x()),half_angle:geom::HalfAngle::fixture(0.5)};
    let wc=cyl::<f64>(0.35,[0.15,0.05,0.],[1.,0.2,0.1]);
    match pair_section(&wc,&k,Some(ExtentBall::fixture(Point3::new(0.4,0.1,0.1),0.45)),None::<geom_core::NoLane>,band()) { Ok(SectionRead::Built(sec))=>match sec.carry(Some(SsiLane::marched()),band()) { Ok(car)=>for (i,c) in car.components().iter().enumerate(){
      let Some(cert)=c.certificate() else {println!("P6 {i} closed form");continue}; let (lo,hi)=c.span(); println!("P6 component {i} kind {:?} closed {} knots {:?} covers a cone edge: {}",c.carrier().kind(),c.closed(),c.carrier().whole_net().map(|n|n.control().len()),cert.covers(c.carrier(),(lo,hi),[&wc,&k],band()));
      if let Curve3::Nurbs(n)=c.carrier(){ for parts in [1,2,4]{ let mut tw=0.0; let mut tc=0.0; for j in 0..parts { let (a,b)=(lo+(hi-lo)*j as f64/parts as f64, if j+1==parts {hi} else {lo+(hi-lo)*(j+1) as f64/parts as f64});
         let cutn={let mut x=(**n).clone(); if b<hi {x=x.split_at(b).unwrap().0;} if a>lo {x=x.split_at(a).unwrap().1;} Curve3::Nurbs(Arc::new(x))};
         let t=std::time::Instant::now(); let r1=attach(c.carrier(),(a,b),wc.clone(),k.clone(),&[]).is_ok(); tw+=t.elapsed().as_secs_f64(); let t=std::time::Instant::now(); let r2=attach(&cutn,(a,b),wc.clone(),k.clone(),&[]).is_ok(); tc+=t.elapsed().as_secs_f64(); assert!(r1&&r2,"{r1} {r2}"); } println!("P6   {parts} chords: whole net {tw:.3}s, cut nets {tc:.3}s"); } } },
      Err(e)=>println!("P6 carry {e:?}")}, other=>println!("P6 {:?}",other.map(|_|()))} }
}
