use geom::{NurbsCurve3,NurbsSurface}; use geom_core::{Interval,Point3}; use geom_core::spline::{KnotVector,KnotAlgebraError};
use geom_core::scalar_map::Included as _; use geom_core::test_support::RawEnds as _; use std::time::Instant;
fn h(x:f64)->String{format!("{:016x}",x.to_bits())}
fn hs(v:impl IntoIterator<Item=f64>)->String{v.into_iter().map(h).collect::<Vec<_>>().join(",")}
fn iv(v:&[Interval;3])->String{v.iter().map(|x|h(x.lo())+":"+&h(x.hi())).collect::<Vec<_>>().join(",")}
fn mul(a:&[f64],b:&[f64])->Vec<f64>{ // f64 product, own (no crate row_product so both trees run it)
 let c=|n:usize,k:usize|(1..=k).fold(1.0f64,|x,j|x*(n-j+1) as f64/j as f64); let (p,q)=(a.len()-1,b.len()-1);
 (0..=p+q).map(|k|(k.saturating_sub(q)..=k.min(p)).map(|i|a[i]*b[k-i]*c(p,i)*c(q,k-i)/c(p+q,k)).sum()).collect()}
fn main(){ let surf=std::env::args().nth(1).is_some(); let _:Option<KnotAlgebraError>=None;
 for (name,w1) in [("cyl",0.5f64.sqrt()),("ell",0.5),("spread",20.0)]{
  for p in [2usize,3,5,8,11,12,15,18,19,25,28,29,33,40,60,64,100,150]{
   let g:Vec<f64>=(0..=p-2).map(|i|[1.0,1.25,0.875][i%3]).collect(); let m=|r:[f64;3]|mul(&r,&g);
   let (x,y,w)=(m([1.0,w1,0.0]),m([0.0,w1,1.0]),m([1.0,w1,1.0]));
   let pts:Vec<_>=(0..=p).map(|i|Point3::new(x[i]/w[i],y[i]/w[i],0.1*(i as f64/p as f64))).collect();
   let kv=KnotVector::bezier(p,(0.0,1.0)).unwrap(); let c=NurbsCurve3::new(kv.clone(),pts.clone(),w.clone()).unwrap();
   let t=Instant::now(); let ci=c.included::<Interval>(); let (lo,hi,ac)=(ci.speed_lower_bound().get(),ci.speed_upper_bound().get(),ci.accel_upper_bound()); let dt=t.elapsed().as_secs_f64();
   if !surf {println!("C {name} {p} {} {} {} {} {} {} {} {dt:.3} {} {} {}",hs(pts.iter().map(|q|q.x)),hs(pts.iter().map(|q|q.y)),hs(pts.iter().map(|q|q.z)),hs(w.clone()),h(lo.lo()),h(hi.hi()),h(ac.hi()),h(c.speed_lower_bound().get()),h(c.speed_upper_bound().get()),h(c.accel_upper_bound()));
    // an unclamped-looking interior: 3 spans with simple knots, integral and rational
    if p>=2 { let mut k=vec![0.0;p+1]; k.extend([0.3,0.55]); k.extend(vec![1.0;p+1]); let n=p+3; let pp:Vec<_>=(0..n).map(|i|{let t=i as f64/(n-1) as f64;Point3::new(t,(3.0*t).sin(),t*t)}).collect(); let ww:Vec<f64>=(0..n).map(|i|1.0+0.3*(i%2) as f64).collect();
     let c=NurbsCurve3::new(KnotVector::clamped(k,p).unwrap(),pp,ww).unwrap().included::<Interval>(); println!("K {name} {p} {} {} {}",h(c.speed_lower_bound().get().lo()),h(c.speed_upper_bound().get().hi()),h(c.accel_upper_bound().hi())); } }
   if surf&&p<=64&&name!="spread"{ let mut net=vec![];let mut ws=vec![]; for i in 0..=p{for j in 0..2{net.push(Point3::new(pts[i].x+0.1*j as f64*pts[i].y,pts[i].y,j as f64));ws.push(w[i]*[1.0,1.5][j]);}}
    let s=NurbsSurface::new(kv,KnotVector::bezier(1,(0.0,1.0)).unwrap(),net.clone(),ws.clone()).unwrap(); let t=Instant::now(); let Ok(cells)=geom_brep::patch_bound::patch_cells(&s) else{println!("# S {name} {p} refused");continue}; let dt=t.elapsed().as_secs_f64();
    let si=s.included::<Interval>(); let (su,sv)=si.stretch_sup(); let af=si.area_floor();
    println!("S {name} {p} {} {} {} {} {} {} {} {} {dt:.3}",hs(net.iter().map(|q|q.x)),hs(net.iter().map(|q|q.y)),hs(net.iter().map(|q|q.z)),hs(ws),h(su.get().hi()),h(sv.get().hi()),h(af.lo()),
     cells.iter().step_by(cells.len().div_ceil(6)).map(|c|format!("{}/{}/{}/{}/{}/{}",hs([c.u.0,c.u.1,c.v.0,c.v.1]),hs([c.m_sup,c.m_inf,c.s_u_sup]),iv(&c.s_u),iv(&c.s_uu),iv(&c.s_uv),iv(&c.s_vv))).collect::<Vec<_>>().join("|"));}
  }}}
