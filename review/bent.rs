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
  // P6: what a deriving edge on a cone costs, whole net and a span against its cut net
  { let k=Surface::Cone{frame:Frame::new(Point3::new(0.,0.,1.2),Vec3::unit_z(),Vec3::unit_x()),half_angle:geom::HalfAngle::fixture(0.5)};
    let wc=cyl::<f64>(0.35,[0.15,0.05,0.],[1.,0.2,0.1]);
    match pair_section(&wc,&k,Some(ExtentBall::fixture(Point3::new(0.4,0.1,0.1),0.45)),None::<geom_core::NoLane>,band()) { Ok(SectionRead::Built(sec))=>match sec.carry(Some(SsiLane::marched()),band()) { Ok(car)=>for (i,c) in car.components().iter().enumerate(){
      let Some(cert)=c.certificate() else {println!("P6 {i} closed form");continue}; let (lo,hi)=c.span(); println!("P6 component {i} kind {:?} closed {} knots {:?} covers a cone edge: {}",c.carrier().kind(),c.closed(),c.carrier().whole_net().map(|n|n.control().len()),cert.covers(c.carrier(),(lo,hi),[&wc,&k],band()));
      if let Curve3::Nurbs(n)=c.carrier(){ { let mut pts=n.control().to_vec(); let m=pts.len(); let at=m*9/10; pts[at]=pts[at]+Vec3::new(1e-3,0.,0.);
   let bent=NurbsCurve3::new(n.knot_values().clone(),pts,n.weights().to_vec()).unwrap(); let b=lo+(hi-lo)*0.25;
   let cut=bent.split_at(b).unwrap().0; let sh=|r:Result<_,_>|{ let r:Result<(),String>=r; match r {Ok(())=>"ACCEPTED".to_string(),Err(e)=>e.chars().take(230).collect()}};
   let same=(0..400).all(|j|{let t=lo+(b-lo)*j as f64/400.0; (bent.eval(t)-n.eval(t)).norm()==0.0});
   println!("P7 bent net over its whole span: {}; greatest change {:.1e}",sh(attach(&Curve3::Nurbs(Arc::new(bent.clone())),(lo,hi),wc.clone(),k.clone(),&[]).map(|_|()).map_err(|e|format!("{e:?}"))),(0..4000).map(|j|{let t=lo+(hi-lo)*j as f64/4000.0;(bent.eval(t)-n.eval(t)).norm()}).fold(0.0,f64::max));
   println!("P7 bent past 0.88 of the net; equals the marched net on [0,.25] bit for bit: {same}");
   println!("P7 marched net, piece: {}",sh(attach(c.carrier(),(lo,b),wc.clone(),k.clone(),&[]).map(|_|()).map_err(|e|format!("{e:?}"))));
   println!("P7 bent net, piece: {}",sh(attach(&Curve3::Nurbs(Arc::new(bent.clone())),(lo,b),wc.clone(),k.clone(),&[]).map(|_|()).map_err(|e|format!("{e:?}"))));
   println!("P7 bent net cut to the piece: {}",sh(attach(&Curve3::Nurbs(Arc::new(cut)),(lo,b),wc.clone(),k.clone(),&[]).map(|_|()).map_err(|e|format!("{e:?}"))));
 }  } },
      Err(e)=>println!("P6 carry {e:?}")}, other=>println!("P6 {:?}",other.map(|_|()))} }
}
