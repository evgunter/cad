use topo::*;
use topo::test_support::{prism_ops, FaceGeometry, describe_as_intersections};
use geom_core::{Tol, Point3};
pub fn t()->Tol{Tol::witness()}
pub fn try_bar(p:&[(f64,f64)], x:(f64,f64))->Option<AtRestBody<f64>>{
  let mut b=Body::<f64>::new();
  prism_ops(&mut b,p,x,|y,z,x|Point3::new(x,y,z),FaceGeometry::Certified,t());
  describe_as_intersections(&mut b,t());
  <f64 as topo::AtRestPolicy>::finish(Built::of(b),t()).ok()
}
pub struct Rng(pub u64);
impl Rng{ pub fn n(&mut self)->u64{ self.0=self.0.wrapping_add(0x9E3779B97F4A7C15); let mut z=self.0; z=(z^(z>>30)).wrapping_mul(0xBF58476D1CE4E5B9); z=(z^(z>>27)).wrapping_mul(0x94D049BB133111EB); z^(z>>31)}
 pub fn k(&mut self,n:usize)->usize{(self.n()%n as u64) as usize}
 pub fn u(&mut self,a:f64,b:f64)->f64{a+(b-a)*(self.n()>>11) as f64/(1u64<<53) as f64}
 pub fn of(&mut self,s:&[f64])->f64{s[self.k(s.len())]}}
pub type P3=[f64;3];
/// loops of a face as polygons (straight edges), in walk order
pub fn loops(b:&Body<f64>,f:FaceKey)->Vec<Vec<P3>>{
  let mut out=vec![];
  let face=b.get_face(f).unwrap();
  for l in core::iter::once(face.outer).chain(face.rings.iter().copied()){
    let mut poly=vec![];
    if let Some(vs)=b.loop_vertices(l){ for v in vs { let p=b.get_point(b.get_vertex(v).unwrap().point).unwrap(); poly.push([p.x,p.y,p.z]); } }
    out.push(poly);
  }
  out
}
pub fn sub(a:P3,b:P3)->P3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn dot(a:P3,b:P3)->f64{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn area_normal(ls:&[Vec<P3>])->P3{ // signed: outer ccw outward
  let mut n=[0.0;3];
  for l in ls { for i in 0..l.len(){ let(a,b)=(l[i],l[(i+1)%l.len()]); n[0]+=a[1]*b[2]-a[2]*b[1]; n[1]+=a[2]*b[0]-a[0]*b[2]; n[2]+=a[0]*b[1]-a[1]*b[0]; } }
  [n[0]/2.0,n[1]/2.0,n[2]/2.0]
}
pub struct Flat{pub ls:Vec<Vec<P3>>,pub n:P3,pub o:f64,pub area:f64}
pub fn flat(b:&Body<f64>,f:FaceKey)->Flat{ let ls=loops(b,f); let a=area_normal(&ls); let r=dot(a,a).sqrt(); let n=[a[0]/r,a[1]/r,a[2]/r]; let o=dot(n,ls[0][0]); Flat{ls,n,o,area:r}}
fn axes(n:P3)->[usize;2]{ let d=(0..3).max_by(|&i,&j|n[i].abs().total_cmp(&n[j].abs())).unwrap(); [(d+1)%3,(d+2)%3] }
pub fn inside(fl:&Flat,p:P3)->bool{ let ax=axes(fl.n); let mut c=false;
  for l in &fl.ls{ for i in 0..l.len(){ let(a,b)=(l[i],l[(i+1)%l.len()]); let(ax0,ay,bx,by)=(a[ax[0]],a[ax[1]],b[ax[0]],b[ax[1]]); let(px,py)=(p[ax[0]],p[ax[1]]);
    if (ay>py)!=(by>py) && px<(bx-ax0)*(py-ay)/(by-ay)+ax0 {c=!c} }} c}
pub fn sample(fl:&Flat,n:usize,r:&mut Rng)->Vec<P3>{
  let ax=axes(fl.n); let d=3-ax[0]-ax[1]; let mut lo=[f64::MAX;2];let mut hi=[f64::MIN;2];
  for p in fl.ls.iter().flatten(){for i in 0..2{lo[i]=lo[i].min(p[ax[i]]);hi[i]=hi[i].max(p[ax[i]]);}}
  let mut out=vec![]; for _ in 0..n*60 { if out.len()>=n{break} let mut p=[0.0;3]; for i in 0..2{p[ax[i]]=r.u(lo[i],hi[i]);} p[d]=(fl.o-fl.n[ax[0]]*p[ax[0]]-fl.n[ax[1]]*p[ax[1]])/fl.n[d]; if inside(fl,p){out.push(p)} } out }
#[derive(Debug,Clone)]
pub struct Bad{pub face:FaceKey,pub place:usize,pub m:FaceKey,pub share:f64,pub wrong:bool,pub parted:bool,pub merged:bool}
#[derive(Default,Debug,Clone)]
pub struct Tally{pub ops:usize,pub refused:usize,pub faces:usize,pub merged:usize,pub parted:usize,pub merged_parted_pieces:usize,pub straddle:usize,pub held_refused:usize,pub wrong:usize,pub left:usize,pub badops:usize}
/// every face of `r`, its holdings against sampled area
pub fn check(op:BooleanOp,ops:[&Body<f64>;2],r:&BooleanBody<f64>,seed:u64,tl:&mut Tally)->Vec<Bad>{
  let mut rng=Rng(seed); let mut bad=vec![];
  let mem:Vec<Vec<(FaceKey,Flat)>>=ops.iter().map(|b|b.faces().map(|(f,_)|(f,flat(b,f))).collect()).collect();
  let n=&r.naming;
  let g:Vec<FaceKey>=n.merge_groups.iter().map(|(k,_)|*k).collect();
  // faces divided along a line: discard rows of a Line region
  let lines=n.discards.iter().any(|d|matches!(d.region,RegionCell::Line(_)));
  for (f,h) in r.holdings.faces(){
    tl.faces+=1; let fl=flat(&r.body,f); let pts=sample(&fl,300,&mut rng); if pts.len()<30{continue}
    let Held::Faces(s)=h else{tl.held_refused+=1;continue};
    for (place,fs) in mem.iter().enumerate(){ let turn=if (matches!(op,BooleanOp::Subtract)&&place==1){-1.0}else{1.0};
      for (m,mf) in fs { if (dot(fl.n,mf.n)*turn-1.0).abs()>1e-9||(mf.o*turn-fl.o).abs()>1e-7{ if s.contains(&(place,*m)){bad.push(Bad{face:f,place,m:*m,share:-1.0,wrong:true,parted:lines,merged:g.contains(&f)})} continue}
        let share=pts.iter().filter(|p|inside(mf,**p)).count() as f64/pts.len() as f64;
        let held=s.contains(&(place,*m));
        let share=if share>0.0{share}else if sample(mf,300,&mut rng).iter().any(|p|inside(&fl,*p)){0.001}else{0.0};
        if held&&share==0.0{bad.push(Bad{face:f,place,m:*m,share,wrong:true,parted:lines,merged:g.contains(&f)})}
        if !held&&share>0.02{bad.push(Bad{face:f,place,m:*m,share,wrong:false,parted:lines,merged:g.contains(&f)})}
      }}
  }
  tl.wrong+=bad.iter().filter(|b|b.wrong).count(); tl.left+=bad.iter().filter(|b|!b.wrong).count(); tl.badops+=usize::from(!bad.is_empty());
  bad
}
pub fn span(b:&Body<f64>,f:FaceKey)->String{
  let ls=loops(b,f); let c=|i:usize,g:fn(f64,f64)->f64|ls.iter().flatten().map(|p|p[i]).reduce(g).unwrap();
  format!("{f:?}[x{:.3}..{:.3} y{:.3}..{:.3} z{:.3}..{:.3} n{}]",c(0,f64::min),c(0,f64::max),c(1,f64::min),c(1,f64::max),c(2,f64::min),c(2,f64::max),ls.iter().map(|l|l.len().to_string()).collect::<Vec<_>>().join("+"))
}
