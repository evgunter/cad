use std::collections::BTreeMap;
use topo::*;
use topo::test_support::{prism_ops, FaceGeometry, describe_as_intersections, finished};
use geom_core::{Tol, Point3};
fn t()->Tol{Tol::witness()}
/// prism over a (y,z) profile along x
fn bar(p:&[(f64,f64)], x:(f64,f64))->AtRestBody<f64>{
  let mut b=Body::<f64>::new();
  prism_ops(&mut b,p,x,|y,z,x|Point3::new(x,y,z),FaceGeometry::Certified,t());
  describe_as_intersections(&mut b,t()); finished("bar",b,t())
}
fn show(b:&Body<f64>,f:FaceKey)->String{
  let mut lo=[f64::MAX;3];let mut hi=[f64::MIN;3];
  for (v,p) in b.vertex_points(){ if b.faces_of_vertex(v).unwrap().contains(&f){ for (i,c) in [p.x,p.y,p.z].into_iter().enumerate(){lo[i]=lo[i].min(c);hi[i]=hi[i].max(c);} } }
  format!("{f:?} x{:.2}..{:.2} y{:.2}..{:.2} z{:.2}..{:.2}",lo[0],hi[0],lo[1],hi[1],lo[2],hi[2])
}
fn body(r:Result<BooleanResult<f64>,BooleanError>,w:&str)->Option<BooleanBody<f64>>{
  match r {Ok(BooleanResult::Body(b))=>Some(b),Ok(_)=>{println!("{w}: empty");None},Err(e)=>{println!("{w}: REFUSED {e}");None}}
}
fn dump(w:&str,ops:[&Body<f64>;2],r:&BooleanBody<f64>,z:f64){
  println!("== {w}: {} faces {} solids",r.body.faces().count(),r.body.solids().count());
  let n=&r.naming;
  println!("  merge_groups {:?}\n  graft {:?}\n  frag_a {:?}\n  frag_b {:?}\n  subst {:?}\n  uncut {}",n.merge_groups,n.graft_faces,n.face_fragments_a,n.face_fragments_b,n.substituted,n.uncut.len());
  for d in &n.discards { println!("  discard {:?} {:?} {:?}",d.operand,d.face,d.region); }
  let de=FaceDescent::of(n);
  for (f,h) in r.holdings.faces(){
    let on=r.body.vertex_points().filter(|(v,_)|r.body.faces_of_vertex(*v).unwrap().contains(&f)).all(|(_,p)|(p.z-z).abs()<1e-9);
    if !on {continue}
    println!("  FACE {} source {:?}",show(&r.body,f),de.held(f));
    match h { Held::Faces(s)=>for m in s { println!("      holds {} {}",["A","B"][m.0],show(ops[m.0],m.1)); }, Held::Refused(e)=>println!("      REFUSED {e:?}") }
  }
}
fn main(){
  let _:BTreeMap<u8,u8>=BTreeMap::new();
  // square bar, flush at z=1, its corner at (2,1); a square bar on its edge, a corner at (2,1)
  let sq=bar(&[(2.,0.),(3.,0.),(3.,1.),(2.,1.)],(0.,2.));
  let di=bar(&[(1.,1.),(1.5,0.5),(2.,1.),(1.5,1.5)],(0.5,1.5));
  let slab=bar(&[(-1.,-1.),(5.,-1.),(5.,1.),(-1.,1.)],(-1.,5.));
  let top=bar(&[(-1.,1.),(5.,1.),(5.,3.),(-1.,3.)],(-1.,5.));
  let base=bar(&[(1.,-0.5),(3.,-0.5),(3.,0.7),(1.,0.7)],(0.,2.));
  for (w,l) in [("sq+di",union(&sq,&di,t())),("di+sq",union(&di,&sq,t()))]{
    let Some(l)=body(l,w) else{continue};
    println!("{w}: solids {}",l.body.solids().count());
    let mut lumps=vec![(w.to_string(),l.body)];
    if let Some(b)=body(union(&lumps[0].1,&base,t()),"base"){lumps.push((format!("({w})+base"),b.body));}
    for (w,l) in &lumps{
    if let Some(r)=body(intersect(l,&slab,t()),&format!("{w} ∩ slab")){dump(&format!("{w} ∩ slab"),[l,&slab],&r,1.);}
    if let Some(r)=body(intersect(&slab,l,t()),&format!("slab ∩ {w}")){dump(&format!("slab ∩ {w}"),[&slab,l],&r,1.);}
    if let Some(r)=body(subtract(l,&top,t()),&format!("{w} - top")){dump(&format!("{w} - top"),[l,&top],&r,1.);}
    }
  }
}
