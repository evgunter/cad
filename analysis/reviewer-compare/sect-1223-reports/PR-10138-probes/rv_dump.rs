#![allow(clippy::all, clippy::pedantic)]
use super::*;
use geom_core::{Interval, Point3};
use geom_core::spline::compose::{canonical_composite, CurveCertData};
use std::fmt::Write;
pub(super) struct R(pub u64);
impl R { pub fn u(&mut self)->u64{ self.0^=self.0<<13; self.0^=self.0>>7; self.0^=self.0<<17; self.0 }
 pub fn f(&mut self)->f64{ (self.u()>>11) as f64/(1u64<<53) as f64 } pub fn n(&mut self,n:usize)->usize{(self.u()%n as u64) as usize}}
fn iv(lo:f64,hi:f64)->Interval{Interval::from_bounds(lo,hi)}
fn dump(sectx:bool)->String{
    let mut out=String::new(); let mut r=R(0x1234567);
    let fr=||geom::Frame::new(Point3::new(0.0,0.0,0.0),Vec3::new(0.0,0.0,1.0),Vec3::new(1.0,0.0,0.0));
    let tol=geom_core::Tol::witness();
    let surfs:Vec<Surface<f64>>=vec![
        Surface::Plane{frame:fr()},
        Surface::Cylinder{frame:fr(),radius:geom::Radius::fixture(1.0,tol)},
        Surface::Sphere{frame:fr(),radius:geom::Radius::fixture(1.0,tol)},
        Surface::Cone{frame:fr(),half_angle:geom::HalfAngle::fixture(0.5)},
        Surface::Torus{frame:fr(),ring:geom::RingTorus::fixture(2.0,0.5,tol)}];
    for case in 0..1200 { let p=1+r.n(5);
        let mut k=vec![0.0;p+1]; let mut x=0.0; for _ in 0..r.n(6){ x+=[0.3,1.0,1e-9,3.0][r.n(4)]*(0.1+r.f()); for _ in 0..1+r.n(p){k.push(x);} } x+=0.2+r.f(); k.extend(vec![x;p+1]);
        let kv=KnotVector::clamped(k,p).unwrap(); let c=kv.control_count();
        let wm=r.n(4);
        let w:Vec<f64>=(0..c).map(|_|match wm{0=>1.0,1=>0.5+r.f(),2=>1e6*(r.f()+1e-3),_=>[1e-6,1.0][r.n(2)]}).collect();
        let sweep=[0.05,1.0,3.0][r.n(3)]; let wide=[0.0,1e-12,1e-3][r.n(3)]; let rr=[1.0,0.01,2.4][r.n(3)];
        let mut ctl:Vec<geom_core::Point3<Interval>>=(0..c).map(|i|{let a=sweep*i as f64/c as f64; let v=[rr*a.cos(),rr*a.sin(),0.3*a]; let q=|v:f64|iv(v,v+wide); geom_core::Point3::new(q(v[0]),q(v[1]),q(v[2]))}).collect();
        let bad=r.n(6); let i=r.n(c);
        if bad==0 { ctl[i].x=geom_core::test_support::refused_point(0.4);} if bad==1 {ctl[i].z=iv(f64::NAN,f64::NAN);} 
        let wi:Vec<Interval>=w.iter().map(|&w|iv(w,w)).collect();
        let net={let base=NurbsCurve3::<f64>::new(kv.clone(),vec![geom_core::Point3::new(0.0,0.0,0.0);c],w.clone()).unwrap().fixture_at(Interval::from_f64); NurbsCurve3::<Interval>::new(base.knot_values().clone(),ctl,wi).unwrap()};
        let bp:Vec<f64>=kv.breakpoints().collect();
        let mut cuts=vec![]; if r.n(2)==0 {for _ in 0..r.n(5){let q=bp[r.n(bp.len())]; cuts.push(match r.n(5){0=>q,1=>q.next_up(),2=>q.next_down(),3=>x+1.0,_=>x*r.f()});}}
        for (si,s) in surfs.iter().enumerate() { let parts=[Parts::ByTurn,Parts::Each(1),Parts::Each(3),Parts::Each(8)];
            for pt in parts { span_memo::clear();
                let loci=if si==3 {vec![projected::Locus::Carrier,projected::Locus::Nappe(crate::offset::Nappe::Opening)]} else {vec![projected::Locus::Carrier]};
                for l in loci { match twin_span_hulls(&net,s,l,pt,&cuts) {
                  Err(e)=>writeln!(out,"{case} b{bad} s{si} {pt:?} ERR {e:?}").unwrap(),
                  Ok(h)=>{ write!(out,"{case} b{bad} s{si} {pt:?} {} ",h.len()).unwrap(); for h in h { for v in [h.range.0,h.range.1,h.f_sup,h.rho_lo,h.rho_hi,h.z.0,h.z.1,h.meters,h.floors.0,h.floors.1,h.signed.0,h.signed.1]{ if v.is_nan(){write!(out,"n,")}else{write!(out,"{:x},",v.to_bits())}.unwrap(); } } out.push('\n'); } } } } }
        let co=net.certified_coords(); let d=CurveCertData::new(&kv,&w,&co).unwrap().with_breaks(&cuts); let at=|x|iv(x,x);
        if sectx { for f in [CanonicalSurface::Plane,CanonicalSurface::Cylinder{radius:at(0.4)},CanonicalSurface::Sphere{radius:at(0.6)},CanonicalSurface::Cone{cos2:at(0.7),sin2:at(0.3)},CanonicalSurface::Torus{major:at(0.5),minor:at(0.2)}]{
            let c=canonical_composite(&d,&f).unwrap(); write!(out,"{case} comp ").unwrap(); for b in [&c.num,&c.den]{ for x in b.spans().iter().flatten(){ write!(out,"{:?}",x.repr_bits()).unwrap(); } } out.push('\n'); } }
    } out }
#[test]
fn rv_dump(){ let s=dump(true); std::fs::write(std::env::var("RV_OUT").unwrap(),&s).unwrap(); println!("{} lines",s.lines().count()); }

#[test]
fn rv_spans(){ for (nm,n,sweep) in [("short",500usize,1.5f64),("long",12,6.0)] { let fr=||geom::Frame::new(Point3::new(0.0,0.0,0.0),Vec3::new(0.0,0.0,1.0),Vec3::new(1.0,0.0,0.0)); let _=&fr;
  let k:Vec<f64>=[0.0;4].into_iter().chain((1..n).map(|i|i as f64/n as f64)).chain([1.0;4]).collect(); let ctl:Vec<_>=(0..n+3).map(|i|{let a=sweep*i as f64/(n+2) as f64;Point3::new(a.cos(),a.sin(),0.5*a)}).collect();
  let net=NurbsCurve3::<f64>::new(KnotVector::clamped(k,3).unwrap(),ctl,vec![1.0;n+3]).unwrap().fixture_at(Interval::from_f64);
  let s=Surface::Cylinder{frame:fr(),radius:geom::Radius::fixture(1.0,geom_core::Tol::witness())};
  let t=std::time::Instant::now(); let mut m=0; for _ in 0..20 { span_memo::clear(); m=twin_span_hulls(&net,&s,projected::Locus::Carrier,Parts::ByTurn,&[]).unwrap().len(); } println!("SPANS {nm} {n}: {m} parts {:?}",t.elapsed()/20);
  let c=NurbsCurve3::<f64>::new(KnotVector::clamped(vec![0.0,0.0,0.0,0.0,1.0,1.0,1.0,1.0],3).unwrap(),vec![Point3::new(0.0,0.0,0.0);4],vec![1.0;4]).unwrap(); let t=std::time::Instant::now(); for _ in 0..200000{std::hint::black_box(NurbsCurve3::<f64>::new(c.knot_values().clone(),c.control().to_vec(),vec![1.0;4]).unwrap());} println!("SPANS new() {:?}",t.elapsed()/200000); } }
