#![allow(clippy::all, clippy::pedantic, dead_code)]
use super::*;
use super::super::rv_dump::R;
use geom_core::{Dual, Interval};
use geom_core::spline::restrictions;
impl<T: SpanLocate> ProjectedImage<T> {
    pub(super) fn old_sweep(&self, t0: T, t1: T) -> ChartWindow<T> {
        let knots = self.breaks.knots();
        let pieces = self.pieces();
        let mut fine = Vec::with_capacity(pieces * SWEEP_CUTS + 2 * usize::from(SWEEP_GRADE) + 1);
        fine.push(knots[1]);
        for k in 0..pieces {
            let (a, b) = (knots[k + 1], knots[k + 2]);
            #[allow(clippy::cast_precision_loss)]
            let step = (b - a) / SWEEP_CUTS as f64;
            // The partition's two ends are graded geometrically, so the
            // parts there are short enough that their boxes read the
            // sweep's ends tightly.
            if k == 0 {
                fine.extend(
                    (1..=SWEEP_GRADE)
                        .rev()
                        .map(|j| a + step * 0.5f64.powi(i32::from(j))),
                );
            }
            for c in 1..SWEEP_CUTS {
                #[allow(clippy::cast_precision_loss)]
                fine.push(a + step * c as f64);
            }
            if k + 1 == pieces {
                fine.extend((1..=SWEEP_GRADE).map(|j| b - step * 0.5f64.powi(i32::from(j))));
            }
            fine.push(b);
        }
        fine.dedup();
        let fine = breaks_vector(&fine);
        let (Some(lo), Some(hi)) = (
            self.carrier.piece_param(t0).locate_spans(&fine),
            self.carrier.piece_param(t1).locate_spans(&fine),
        ) else {
            return Self::poison_window(t0 + t1);
        };
        let first = lo.first.index().min(hi.first.index()) - 1;
        let last = lo.last.index().max(hi.last.index()) - 1;
        let cuts = fine.knots();
        let part = |j: usize| {
            // The cuts are a knot vector's, so a part's ends are ordered
            // numbers; a pair that is not names no part, and reads as
            // poison.
            let Some(part) = ParamRange::new(cuts[j + 1], cuts[j + 2]) else {
                return Self::poison_window(t0 + t1);
            };
            // The piece holding the part is the one its start locates
            // in: the start is inside it and the part does not cross a
            // break.
            let k = self.breaks.span_range(part).0.index() - 1;
            self.window(k, &self.frame_box_on(k, part, t0, t1))
        };
        self.placed_hull(part(first), (first + 1..=last).map(part))
    }
}
fn frame()->geom::Frame<f64>{geom::Frame::new(Point3::new(0.0,0.0,0.0),Vec3::new(0.0,0.0,1.0),Vec3::new(1.0,0.0,0.0))}
fn surfs()->Vec<(&'static str,Surface<f64>)>{let tol=geom_core::Tol::witness();vec![
 ("cyl",Surface::Cylinder{frame:frame(),radius:geom::Radius::fixture(1.0,tol)}),
 ("sph",Surface::Sphere{frame:frame(),radius:geom::Radius::fixture(1.0,tol)}),
 ("cone",Surface::Cone{frame:frame(),half_angle:geom::HalfAngle::fixture(0.5)}),
 ("tor",Surface::Torus{frame:frame(),ring:geom::RingTorus::fixture(2.0,0.5,tol)}),
 ("plane",Surface::Plane{frame:frame()})]}
fn on(name:&str,a:f64,b:f64)->Point3<f64>{match name{
 "cyl"=>Point3::new(a.cos(),a.sin(),b),"sph"=>Point3::new(b.cos()*a.cos(),b.cos()*a.sin(),b.sin()),
 "cone"=>{let h=2.0+b;let t=h*0.5f64.tan();Point3::new(t*a.cos(),t*a.sin(),h)}
 "tor"=>{let q=2.0+0.5*(3.0*b).cos();Point3::new(q*a.cos(),q*a.sin(),0.5*(3.0*b).sin())} _=>Point3::new(a,b,0.0)}}
fn rat(r:&mut R,name:&str,flat:bool)->Curve3<f64>{ let p=1+r.n(4); let spans=1+r.n(40); let mut k=vec![0.0;p+1]; let mut x=0.0;
 for _ in 1..spans {x+=0.2+r.f(); for _ in 0..(if r.n(6)==0{1+r.n(p)}else{1}){k.push(x);}} x+=0.5; k.extend(vec![x;p+1]);
 let kv=KnotVector::clamped(k,p).unwrap(); let c=kv.control_count(); let turns=[0.2,0.95,1.0,1.7,-0.9,3.0][r.n(6)]; let ph=6.3*r.f(); let (f1,f2,am)=(9.0*r.f(),r.f()*6.0,if flat{0.0}else{0.6*r.f()});
 let ctl=(0..c).map(|i|{let s=i as f64/(c-1).max(1) as f64; on(name,ph+turns*6.283185307179586*s,am*(f1*s+f2).sin())}).collect();
 let w=if r.n(2)==0{vec![1.0;c]}else{(0..c).map(|_|0.7+r.f()).collect()};
 Curve3::Nurbs(Arc::new(NurbsCurve3::new(kv,ctl,w).unwrap()))}
fn sd<T:SpanLocate>(w:&ChartWindow<T>)->Option<[(f64,f64);4]>{outward(w)}
#[derive(Default,Debug)] struct S{n:usize,refused:usize,eqbits:usize,wider:usize,maxshort:f64,poison_mis:usize,slower:usize,oldc:u64,newc:u64,worst:f64,ptout:f64,verdict:usize,short_i:usize}
fn go<T:Decide>(at:impl Fn(f64)->T+Copy,seed:u64,cases:usize,mode:usize)->S{ let band=Band::new(1e-9,1e-8).unwrap(); let mut r=R(seed); let mut s=S::default();
 for _ in 0..cases { let ss=surfs(); let (name,surf)=&ss[r.n(ss.len())];
  let (car,span)= if mode%2==0 && mode>=2 && *name!="plane" { // circle in a tilted plane / line
     let t0=6.0*r.f()-3.0; let t1=t0+[0.3,3.0,6.2831,7.0,12.0][r.n(5)]*r.f().max(0.1);
     let tilt=0.5*r.f(); let n=Vec3::new(0.0,-tilt.sin(),tilt.cos()); let u=Vec3::new(1.0,0.0,0.0);
     let c=Curve3::Circle(geom::Circle::new(geom::Frame::new(Point3::new(0.1*r.f(),0.0,0.2+2.0*(if *name=="cone"{1.0}else{0.0})),n,u),geom_core::Size::fixture(if *name=="tor"{2.5}else{0.8}))); (c,Some((t0,t1))) }
     else { let flat=mode==1; (rat(&mut r,name,flat),None) };
  let (c,sf)=(car.fixture_at(geom_core::lift::Stated(at)),surf.fixture_at(geom_core::lift::Stated(&at)));
  let Ok(img)=project(&c,span.map(|(a,b)|(at(a),at(b))),&sf,band) else {s.refused+=1;continue};
  let dom=match &car{Curve3::Nurbs(n)=>n.domain(),_=>span.unwrap()};
  let bks:Vec<f64>=match &car{Curve3::Nurbs(_)=>img.breaks.breakpoints().collect(),_=>img.breaks.breakpoints().map(|b|dom.0+(dom.1-dom.0)*b).collect()};
  for q in 0..7 { let mut e=|r:&mut R|match r.n(4){0=>bks[r.n(bks.len())],1=>{let b=bks[r.n(bks.len())];if r.n(2)==0{b.next_up().min(dom.1)}else{b.next_down().max(dom.0)}},_=>dom.0+(dom.1-dom.0)*r.f()};
   let (mut a,mut b)=if q==0{dom}else{(e(&mut r),e(&mut r))}; if mode<3 &&  a>b {(a,b)=(b,a);} 
   let (ta,tb)=(at(a),at(b)); let (nc,new)=restrictions::taken_by(||img.sweep_box(ta,tb)); let (oc,old)=restrictions::taken_by(||img.old_sweep(ta,tb)); s.n+=1; s.oldc+=oc; s.newc+=nc; if nc>oc{s.slower+=1; s.worst=s.worst.max(nc as f64/oc as f64);}
   match (sd(&new),sd(&old)) {(None,None)=>{},(Some(x),Some(y))=>{ let mut eq=true; for i in 0..4 { if x[i].1>y[i].1 {s.wider+=1;} if x[i]!=y[i]{eq=false;} let sh=y[i].1-x[i].1; s.maxshort=s.maxshort.max(sh); if x[i].1<y[i].0 {s.short_i+=1;} } if eq{s.eqbits+=1;}
     for j in 0..=60 {let t=a+(b-a)*j as f64/60.0; let uv=img.eval(at(t)); let p=ChartWindow{u_min:uv.x,u_max:uv.x,v_min:uv.y,v_max:uv.y}; if let Some(p)=sd(&p){for i in 0..4{ s.ptout=s.ptout.max(p[i].0-x[i].1);}}}
     let tau=6.283185307179586; let ex=|z:&[(f64,f64);4]|z[0].1+z[1].1; if (ex(&x)<=tau)!=(ex(&y)<=tau){s.verdict+=1;} } _=>s.poison_mis+=1}
  } } s }
#[test] fn rv_sweep(){ for (m,l) in [(0,"nets"),(1,"flat v nets"),(2,"circles"),(3,"nets, reversed allowed")] {
  println!("{l} f64  {:?}",go::<f64>(|x|x,11+m as u64,400,m)); println!("{l} Intv {:?}",go::<Interval>(Interval::from_f64,11+m as u64,250,m));
  println!("{l} wideI {:?}",go::<Interval>(|x|Interval::from_bounds(x-1e-7,x+1e-7),31+m as u64,60,m)); } }
#[test] fn rv_dual(){ // tangent of the tied side
  let band=Band::new(1e-9,1e-8).unwrap(); let mut r=R(5); let (mut n,mut d)=(0,0); let (mut ni,mut di)=(0,0);
  for _ in 0..300 { let c=rat(&mut r,"cyl",true); let s=&surfs()[0].1; let q=std::cell::Cell::new(0.3f64);
   let nx=||{let v=(q.get()*997.13+0.371).fract();q.set(v);v};
   let at=|x:f64|Dual::<f64>{value:x,deriv:nx()}; 
   let _=&at; let cd=c.fixture_at(geom_core::lift::Stated(at)); let _=&s; let sd_=dcyl(|x:f64|Dual::<f64>{value:x,deriv:0.0});
   if let Ok(img)=project(&cd,None,&sd_,band){ let (a,b)=match &c{Curve3::Nurbs(n)=>n.domain(),_=>unreachable!()}; let k=|x|Dual::<f64>{value:x,deriv:0.0}; let (x,y)=(img.sweep_box(k(a),k(b)),img.old_sweep(k(a),k(b))); n+=1; if x.v_max.deriv.to_bits()!=y.v_max.deriv.to_bits() {d+=1; if d<3{println!("v_max new {:?} old {:?}",x.v_max,y.v_max);}} }
   let at=|x:f64|Dual::<Interval>{value:Interval::from_f64(x),deriv:Interval::from_f64(nx())}; let cd=c.fixture_at(geom_core::lift::Stated(at)); let z=|x:f64|Dual::<Interval>{value:Interval::from_f64(x),deriv:Interval::from_f64(0.0)}; let sd_=dcyl(z);
   if let Ok(img)=project(&cd,None,&sd_,band){ let (a,b)=match &c{Curve3::Nurbs(n)=>n.domain(),_=>unreachable!()}; let (x,y)=(img.sweep_box(z(a),z(b)),img.old_sweep(z(a),z(b))); ni+=1; use geom_core::Bounds; if x.v_max.deriv.lo()>y.v_max.deriv.lo()||x.v_max.deriv.hi()<y.v_max.deriv.hi(){di+=1; if di<3{println!("I v_max new {:?} old {:?}",x.v_max,y.v_max);}} }
  } println!("dual f64 {d}/{n} tangents differ; dual Interval {di}/{ni} narrower"); }

fn dcyl<T:Decide>(k:impl Fn(f64)->T)->Surface<T>{Surface::Cylinder{frame:geom::Frame::new(Point3::new(k(0.0),k(0.0),k(0.0)),Vec3::new(k(0.0),k(0.0),k(1.0)),Vec3::new(k(1.0),k(0.0),k(0.0))),radius:geom::Radius::fixture(k(1.0),geom_core::Tol::witness())}}
#[test] fn rv_revcirc(){ println!("rev circ f64 {:?}",go::<f64>(|x|x,15,400,4)); println!("rev circ Intv {:?}",go::<Interval>(Interval::from_f64,15,250,4)); }
/// Out past a turn and back: the azimuth's extreme lies in a middle piece.
fn back(turns:f64)->Curve3<f64>{ let n=200; let ctl=(0..n+3).map(|i|{let s=i as f64/(n+2) as f64; let a=turns*6.283185307179586*(core::f64::consts::PI*s).sin(); Point3::new(a.cos(),a.sin(),4.0*s)}).collect();
 let k=[0.0;4].into_iter().chain((1..n).map(|i|i as f64/n as f64)).chain([1.0;4]).collect(); Curve3::Nurbs(Arc::new(NurbsCurve3::new(KnotVector::clamped(k,3).unwrap(),ctl,vec![1.0;n+3]).unwrap()))}
#[test] fn rv_back(){ let band=Band::new(1e-2,2e-2).unwrap(); let s=&surfs()[0].1; for t in [0.9,1.3]{ let c=back(t); let img=project(&c,None,s,band).unwrap(); let (x,y)=(img.sweep_box(0.0,1.0),img.old_sweep(0.0,1.0));
  let p=super::super::Pcurve::Projected(Box::new(img)); let v=run_projected_checks(&p,0.0,1.0,&c,s,band,None::<geom_core::NoLane>);
  println!("turns {t}: sweep new {:.4} old {:.4} verdict {}",x.u_max-x.u_min,y.u_max-y.u_min,match v{Ok(_)=>"CERTIFIED".into(),Err(e)=>format!("{e:?}").chars().take(60).collect::<String>()}); } }
#[test] fn rv_time(){ use std::time::Instant; for sp in [40usize,500]{ let n=sp; let ctl:Vec<_>=(0..n+3).map(|i|{let a=1.5*i as f64/(n+2) as f64;Point3::new(a.cos(),a.sin(),0.5*a)}).collect(); let flat:Vec<_>=ctl.iter().map(|p|Point3::new(p.x,p.y,0.3)).collect();
  for (nm,q,rw) in [("rising",ctl,false),("flat",flat.clone(),false),("flat rational",flat,true)] { let k:Vec<f64>=[0.0;4].into_iter().chain((1..n).map(|i|i as f64/n as f64)).chain([1.0;4]).collect(); let c=Curve3::Nurbs(Arc::new(NurbsCurve3::new(KnotVector::clamped(k,3).unwrap(),q,(0..n+3).map(|i|if rw{[1.0,1.1,0.9][i%3]}else{1.0}).collect()).unwrap()));
   let s=surfs().remove(0).1; let band=Band::new(1e-4,1e-3).unwrap(); let img=project(&c,None,&s,band).unwrap(); 
   let t=Instant::now(); let (a,_)=restrictions::taken_by(||for _ in 0..20{std::hint::black_box(img.sweep_box(0.0,1.0));}); let t1=t.elapsed(); let t=Instant::now(); let (b,_)=restrictions::taken_by(||for _ in 0..20{std::hint::black_box(img.old_sweep(0.0,1.0));}); let t2=t.elapsed();
   println!("{nm} {sp}: f64 sweep new {t1:?} ({a}) old {t2:?} ({b})");
   let at=Interval::from_f64; let ci=c.fixture_at(geom_core::lift::Stated(at)); let si=s.fixture_at(geom_core::lift::Stated(&at)); let img=project(&ci,None,&si,band).unwrap();
   let t=Instant::now(); let (a,_)=restrictions::taken_by(||std::hint::black_box(img.sweep_box(at(0.0),at(1.0)))); let t1=t.elapsed(); let t=Instant::now(); let (b,_)=restrictions::taken_by(||std::hint::black_box(img.old_sweep(at(0.0),at(1.0)))); println!("{nm} {sp}: Interval sweep new {t1:?} ({a}) old {:?} ({b})",t.elapsed()); } } }
