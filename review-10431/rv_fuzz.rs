use geom::{NurbsCurve3,Surface,Curve3,Frame,Radius}; use geom_core::{Point3,Vec3,Band,Tol}; use geom_core::spline::KnotVector; use geom_core::spline::derivative::row_product;
use geom_brep::curve_face::cross; use geom_brep::curve_pair::{Span,meet}; use std::sync::Arc; use std::collections::BTreeMap;
fn raise(rows:[Vec<f64>;4],d:usize)->NurbsCurve3<f64>{ let p=rows[3].len()-1; let g:Vec<f64>=(0..=d-p).map(|i|[1.0,1.25,0.875][i%3]).collect(); let [x,y,z,w]=rows.map(|r|if d==p{r}else{row_product(&r,&g).unwrap()});
 NurbsCurve3::new(KnotVector::bezier(d,(0.0,1.0)).unwrap(),(0..=d).map(|i|Point3::new(x[i]/w[i],y[i]/w[i],z[i]/w[i])).collect(),w).unwrap()}
fn main(){ let mut s=0x9E37_79B9_7F4A_7C15u64^std::env::args().nth(3).map_or(0,|x|x.parse::<u64>().unwrap()*7919); let mut r=move||{s^=s<<13;s^=s>>7;s^=s<<17;(s>>11) as f64/(1u64<<53) as f64};
 let n:usize=std::env::args().nth(1).unwrap().parse().unwrap(); let degs:Vec<usize>=std::env::args().nth(2).unwrap().split(',').map(|x|x.parse().unwrap()).collect();
 let tol=Tol::witness(); let f=Frame::new(Point3::new(0.0,0.0,0.0),Vec3::unit_z(),Vec3::unit_x()); let band=Band::new(1e-9,1e-8).unwrap();
 let rad=|x|Radius::fixture(x,tol); let mut surfaces:Vec<(&str,Surface<f64>)>=vec![("plane",Surface::Plane{frame:f}),("cylinder",Surface::Cylinder{frame:f,radius:rad(1.0)}),("sphere",Surface::Sphere{frame:f,radius:rad(1.0)}),("torus",Surface::Torus{frame:f,ring:geom::RingTorus::fixture(1.0,0.4,tol)}),("thin",Surface::Torus{frame:f,ring:geom::RingTorus::fixture(100.0,0.1,tol)})];
 { let q=0.5f64.sqrt(); let net=(0..3).flat_map(|i|{let c=[(1.0,0.0),(1.0,1.0),(0.0,1.0)][i];[Point3::new(c.0,c.1,-1.5),Point3::new(c.0,c.1,1.5)]}).collect(); surfaces.push(("spline",Surface::Nurbs(Arc::new(geom::NurbsSurface::new(KnotVector::bezier(2,(0.0,1.0)).unwrap(),KnotVector::bezier(1,(0.0,1.0)).unwrap(),net,vec![1.0,1.0,q,q,1.0,1.0]).unwrap()))));}
 let mut tally:BTreeMap<(String,usize),[usize;4]>=BTreeMap::new(); let mut tm:BTreeMap<(String,usize),f64>=BTreeMap::new();
 for case in 0..n{ // cubics and conics; every third turns back on itself (a floor below zero) and touches
  let kind=case%3; let mut rows=[vec![],vec![],vec![],vec![]]; let k=if kind==0{3}else{4}; for i in 0..k{ let w=if kind==0&&i==1{0.4+r()}else if kind==1{0.7+0.6*r()}else{1.0}; let p=[1.6*r()-0.3,1.6*r()-0.3,1.6*r()-0.8]; for a in 0..3{rows[a].push(p[a]*w);} rows[3].push(w);}
  if kind==2{ let q=1e-3*(1.0+r()); let h=[0.0,4e-9,-3e-9][(case/3)%3]; let c=0.2+0.4*r(); rows=[vec![c,c+1.0+q,c-q,c+1.0].iter().map(|x|0.4*x).collect(),vec![0.35;4],vec![1.0+h,-1.0/3.0+h,-1.0/3.0+h,1.0+h],vec![1.0;4]]; }
  for (name,s) in &surfaces{ let rows=if *name=="thin"{let mut t=rows.clone(); for i in 0..rows[3].len(){t[0][i]=100.0*rows[3][i]+0.3*(rows[0][i]-0.5*rows[3][i]);t[1][i]=0.3*rows[1][i];t[2][i]=0.2*rows[2][i];} t}else{rows.clone()};
   let mut base=None; for (j,&d0) in degs.iter().enumerate(){ let d=if j==0{rows[3].len()-1}else{d0}; let net=raise(rows.clone(),d); let c=Curve3::Nurbs(Arc::new(net)); let t=std::time::Instant::now();
    let got=cross(&Span::new(&c,(0.0,1.0)),s,band).map(|f|f.meetings.len()).ok(); *tm.entry((name.to_string(),d0)).or_default()+=t.elapsed().as_secs_f64(); if j==0{base=Some(got);}
    let e=tally.entry((name.to_string(),d0)).or_default(); match(base.unwrap(),got){(_,None)=>e[1]+=1,(None,Some(m))=>{e[3]+=1; if m==0{println!("ANSWERS-EMPTY-WHERE-BASE-REFUSES {name} case {case} kind {kind} d {d}");}},(Some(a),Some(b)) if a==b=>e[0]+=1,(a,b)=>{e[2]+=1;println!("DIFFERS {name} case {case} kind {kind} d {d}: {a:?} {b:?}");}}
   }}
  // curve pairs: a line through a point of the curve, and a raised second spline through the same point
  let c0=raise(rows.clone(),rows[3].len()-1); let q=c0.eval(0.3+0.4*r()); let dir=Vec3::new(r()-0.5,r()-0.5,r()-0.5); let miss=if case%2==0{0.0}else{0.05}; let (a,b)=(q-dir*0.7,q+dir*0.6); let up=Vec3::new(miss,0.0,miss); let l=[a+up,b+up];
  let lr=[vec![l[0].x,l[1].x],vec![l[0].y,l[1].y],vec![l[0].z,l[1].z],vec![1.0,1.0]];
  let mut base=None; for (j,&d0) in degs.iter().enumerate(){ if d0>130{continue;} let d=if j==0{rows[3].len()-1}else{d0}; let ca=Curve3::Nurbs(Arc::new(raise(rows.clone(),d))); let cb=Curve3::Nurbs(Arc::new(raise(lr.clone(),if j==0{1}else{d}))); let t=std::time::Instant::now();
   let got=meet(&Span::new(&ca,(0.0,1.0)),&Span::new(&cb,(0.0,1.0)),band).map(|m|m.points.len()).ok(); *tm.entry(("pair".into(),d0)).or_default()+=t.elapsed().as_secs_f64(); if j==0{base=Some(got);} let e=tally.entry(("pair".into(),d0)).or_default();
   match(base.unwrap(),got){(_,None)=>e[1]+=1,(None,Some(_))=>e[3]+=1,(Some(a),Some(b)) if a==b=>e[0]+=1,(a,b)=>{e[2]+=1;println!("DIFFERS pair case {case} d {d}: {a:?} {b:?} miss {miss}");}}}
 }
 println!("(what, degree): [agree, refused, differs, answers where low refuses] seconds"); for (k,v) in &tally{println!("{k:?} {v:?} {:.2}",tm[k]);}
}
