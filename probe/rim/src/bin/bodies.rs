//! A block with a groove or a boss across an edge, moved, against it drawn afresh.
use geom::Surface; use geom_core::*; use core::f64::consts::{PI,TAU};
use sweep::test_support::{finished,prism_at,revolved_about_y,spheroid_zone,sketch_at};
use topo::{AtRestBody,Body,BooleanResult,ChartMove};
use topo::offset_derive::{MODE,PROBE};
use std::sync::atomic::Ordering::Relaxed; use std::collections::BTreeMap;
use std::panic::{catch_unwind,AssertUnwindSafe};
struct R(u64);
impl R { fn u(&mut self)->f64{ self.0^=self.0<<13; self.0^=self.0>>7; self.0^=self.0<<17; (self.0>>11) as f64/(1u64<<53) as f64 }
 fn r(&mut self,a:f64,b:f64)->f64{a+(b-a)*self.u()} fn lg(&mut self,a:f64,b:f64)->f64{(self.r(a.ln(),b.ln())).exp()} fn n(&mut self,k:usize)->usize{((self.u()*k as f64) as usize).min(k-1)} }
type B=AtRestBody<f64>;
fn tol()->Tol{Tol::witness()}
fn ellipse_prism(a:f64,b:f64,z0:f64,h:f64)->Body<f64>{
  let seg=|s:f64|profile::Segment::Ellipse(Ellipse2{centre:Point2::new(0.,0.),principal:UnitVec2::exact_x(),semi_u:a,semi_v:b,sweep:s});
  let l=profile::RawLoop::new(vec![(Point2::new(a,0.),seg(PI)),(Point2::new(-a,0.),seg(PI))]);
  let p=profile::Profile::new(sketch_at(z0),vec![l]).validate(tol()).unwrap();
  use topo::LeafBody as _; sweep::extrude(&p,sweep::Extrusion::straight(h,sweep::ExtrudeSide::Along),tol()).unwrap().body.into_body()
}
#[derive(Clone,Debug)]
struct Pose{base:&'static str,tool:&'static str,boss:bool,mv:&'static str, long:f64,tilt:f64, r:f64,q:f64, u:f64,v:f64,psi:f64,phi:f64,depth:f64,at:f64,d:f64}
impl Pose{
  // moves: (each base plane by index, base wall, tool)
  fn by(&self)->([f64;3],f64){ // [top plane, side plane(s)/wall, others], tool
    let d=self.d; match self.mv {"all"|"shell"=>([d,d,d],d),"top"=>([d,0.,0.],0.),"side"=>([0.,d,0.],0.),"tool"=>([0.,0.,0.],d),_=>unreachable!()} }
  /// base solid moved. The edge of interest: 'box': x=y=0 along z; 'rod': circle z=0,r=1; 'cut': ellipse
  fn base(&self,m:[f64;3])->B{ let t=tol(); match self.base{
    "box"=>{ let [a,b,c]=m; // top: y=0 ; side: x=0 ; others
      let sq=[(-1.-c,-1.-c),(b,-1.-c),(b,a),(-1.-c,a)].map(|(x,y)|(Point2::new(x,y),0.)).to_vec();
      finished("b",prism_at(sq,-0.6-c,0.6+self.long+2.*c,t),t)}
    "rod"=>{let r=1.+m[1]; finished("r",prism_at(vec![(Point2::new(-r,0.),1.),(Point2::new(r,0.),1.)],-1.-m[2],1.+m[2]+m[0],t),t)}
    "elr"=>{finished("e",ellipse_prism(1.,self.tilt,-1.-m[2],1.+m[2]+m[0]),t)}
    _=>{let r=1.+m[1]; let rod=finished("r",prism_at(vec![(Point2::new(-r,0.),1.),(Point2::new(r,0.),1.)],-3.-m[2],6.,t),t);
      let s=self.tilt; let o=m[0]; let big=prism_at([(-9.,-9.),(9.,-9.),(9.,9.),(-9.,9.)].map(|(x,y)|(Point2::new(x,y),0.)).to_vec(),o,9.,t);
      let k=finished("k",topo::transform_rigid(&big,&test_support::rigid(&Affine3::rotation_about_axis(Point3::origin(),Vec3::unit_y(),s),t)).unwrap(),t);
      sub(&rod,&k)}
  }}
  /// point, tangent and the two outward normals on the base edge
  fn edge(&self)->(Point3<f64>,Vec3<f64>,Vec3<f64>,Vec3<f64>){ let v=|x,y,z|Vec3::new(x,y,z); match self.base{
    "box"=>(Point3::new(0.,0.,0.),v(0.,0.,1.),v(0.,1.,0.),v(1.,0.,0.)),
    "elr"=>{let (s,c)=self.at.sin_cos(); let b=self.tilt; let t=v(-s,b*c,0.).normalize();(Point3::new(c,b*s,0.),t,v(0.,0.,1.),t.cross(v(0.,0.,1.)))}
    "rod"=>{let (s,c)=self.at.sin_cos();(Point3::new(c,s,0.),v(-s,c,0.),v(0.,0.,1.),v(c,s,0.))}
    _=>{let (s,c)=self.at.sin_cos(); let k=self.tilt.tan(); // plane normal (sin tilt,0,cos tilt): z=-k x
      (Point3::new(c,s,-k*c),v(-s,c,k*s).normalize(),v(self.tilt.sin(),0.,self.tilt.cos()),v(c,s,0.))}
  }}
  fn place(&self)->(Point3<f64>,Vec3<f64>,Vec3<f64>,Vec3<f64>){ let (r,q)=(self.r,self.q);
    // the point of the tool and its outward normal, in the raw frame (axis z)
    let (u,v)=(self.u,self.v); let (cu,su,cv,sv)=(u.cos(),u.sin(),v.cos(),v.sin());
    let (p,n)=match self.tool{
      "cyl"=>(Point3::new(r*cu,r*su,0.),Vec3::new(cu,su,0.)),
      "ell"=>(Point3::new(r*cu,q*su,0.),Vec3::new(cu/r,su/q,0.).normalize()),
      "sph"=>(Point3::new(r*cv*cu,r*cv*su,r*sv),Vec3::new(cv*cu,cv*su,sv)),
      "spd"=>(Point3::new(r*cv*cu,r*cv*su,q*sv),Vec3::new(cv*cu/r,cv*su/r,sv/q).normalize()),
      // y -> z about x by +90: (x,y,z)->(x,-z,y); a revolve about y has its axis on z after it
      "cone"=>(Point3::new(r*cu,r*su,0.),Vec3::new(cu,su,-q).normalize()),
      _=>{ let w=r+q*cv; (Point3::new(w*cu,w*su,q*sv),Vec3::new(cv*cu,cv*su,sv)) }
    };
    let (pe,te,n1,n2)=self.edge();
    let out=(n1*self.phi.cos()+n2*self.phi.sin()).normalize();
    let to=if self.boss{out}else{out*-1.0}; let to=(to-te*to.dot(te)).normalize();
    let tl=(if n.z.abs()<0.9{Vec3::unit_z()}else{Vec3::unit_x()}).cross(n).normalize(); let bl=n.cross(tl);
    let tw=te*self.psi.cos()+to.cross(te)*self.psi.sin(); let bw=to.cross(tw);
    let col=|e:Vec3<f64>| to*n.dot(e)+tw*tl.dot(e)+bw*bl.dot(e);
    let q0=pe+to*self.depth; let (cx,cy,cz)=(col(Vec3::unit_x()),col(Vec3::unit_y()),col(Vec3::unit_z()));
    let pv=p-Point3::origin(); let o=q0-(cx*pv.x+cy*pv.y+cz*pv.z);
    (o,cx,cy,cz) }
  /// the edge's own crossing a corner keeps lies past the middle: how many of the two corners would look
  fn slides(&self)->Option<f64>{ let (o,cx,cy,cz)=self.place(); let (pe,te,n1,n2)=self.edge(); let (m,g)=self.by(); let g=if self.boss{g}else{-g};
    let c=n1.dot(n2); let (a,b)=(m[0],m[1]); let dl=n1*((a-c*b)/(1.-c*c))+n2*((b-c*a)/(1.-c*c));
    let pt=|s:f64,on:bool| if self.base=="rod"{ let rr=if on{1.+b}else{1.};let z=if on{a}else{0.}; let w=self.at+s; Point3::new(rr*w.cos(),rr*w.sin(),z)}else{pe+te*s+if on{dl}else{Vec3::zero()}};
    let f=|s:f64,on:bool|{ let v=pt(s,on)-o; let (x,y,z)=(v.dot(cx),v.dot(cy),v.dot(cz)); let g=if on{g}else{0.}; let h=x.hypot(y); match self.tool{"cyl"=>h-self.r-g,"sph"=>h.hypot(z)-self.r-g,"cone"=>(h-self.r-self.q*z)/(1.+self.q*self.q).sqrt()-g,_=>(h-self.r).hypot(z)-self.q-g}};
    let pair=|on:bool|->Option<(f64,f64)>{ let w=0.5; let mut best=(1e9,0.); for i in -200..=200{let s=w*i as f64/200.; let v=f(s,on); if v<best.0{best=(v,s)}}
      let (mut l,mut h)=(best.1-w/200.,best.1+w/200.); for _ in 0..90{let (x,y)=(l+(h-l)/3.,h-(h-l)/3.); if f(x,on)<f(y,on){h=y}else{l=x}} let m=0.5*(l+h); if f(m,on)>-(1e-7f64).min(1e-3*self.depth){return None}
      let bis=|dir:f64|{ let mut out=m; let mut st=1e-7; loop{ out+=dir*st; st*=1.3; if f(out,on)>0.{break} if st>1.{return None} } let mut i=m; for _ in 0..90{let h=0.5*(i+out); if f(h,on)<0.{i=h}else{out=h}} Some(0.5*(i+out))}; Some((bis(-1.)?,bis(1.)?)) };
    let (x,y)=(pair(false)?,pair(true)?); let mid=0.5*(y.0+y.1);
    if (x.0>mid||x.1<mid)&&x.1-x.0<0.7 { Some((y.0-x.0)/(y.1-y.0)) } else {None} }
  /// the tool grown by g, its caps too, in place
  fn tool(&self,g:f64)->B{ let t=tol(); let (r,q)=(self.r,self.q);
    let y2z=Affine3::rotation_about_axis(Point3::origin(),Vec3::unit_x(),PI/2.);
    let turn=|b:Body<f64>|topo::transform_rigid(&b,&test_support::rigid(&y2z,t)).unwrap();
    let full=sweep::Revolution::Full;
    let raw=match self.tool{
      "cyl"=>prism_at(vec![(Point2::new(-r-g,0.),1.),(Point2::new(r+g,0.),1.)],-3.-g,6.+2.*g,t),
      "ell"=>ellipse_prism(r,q,-3.-g,6.+2.*g),
      "sph"=>turn(spheroid_zone::<f64>((r+g,r+g),(-PI/2.,PI/2.),full,t)),
      "spd"=>turn(spheroid_zone::<f64>((r,q),(-PI/2.,PI/2.),full,t)),
      "cone"=>{ // slope q: radius r at y=0
        let e=g*(1.+q*q).sqrt(); let y0=-0.8*r/q; let (lo,hi)=(y0-g,3.+g); let w=|y:f64|r+q*y+e;
        turn(revolved_about_y(vec![(Point2::new(0.,lo),0.),(Point2::new(w(lo),lo),0.),(Point2::new(w(hi),hi),0.),(Point2::new(0.,hi),0.)],full,t))}
      _=>{ let m=q+g; turn(revolved_about_y(vec![(Point2::new(r-m,0.),1.),(Point2::new(r+m,0.),1.)],full,t)) }
    };
    let (o,cx,cy,cz)=self.place();
    let place=RigidMotion::from_frame_exactish(o,cx,cy,cz);
    finished("tool",topo::transform_rigid(&raw,&place).unwrap(),t)
  }
  fn drawn(&self,on:bool)->Option<B>{ let (m,g)=if on{self.by()}else{([0.;3],0.)};
    let (b,t)=(self.base(m),self.tool(if self.boss{g}else{-g}));
    let made=if self.boss{topo::union(&b,&t,tol())}else{topo::subtract(&b,&t,tol())};
    match made{Ok(BooleanResult::Body(c))=>Some(c.body),_=>None} }
  /// each surface's move: the base's planes and wall by where they stand
  fn class(&self,s:&Surface<f64>)->f64{ let ([a,b,c],t)=self.by(); if self.mv=="all"||self.mv=="shell"{return self.d}
    let ne=|x:f64,y:f64|(x-y).abs()<1e-7;
    match s{ Surface::Plane{frame,..}=>{let (n,o)=(frame.axis(),frame.origin()-Point3::origin()); 
        let (_,_,n1,_)=self.edge(); let at=n.dot(o); 
        if ne(n.dot(n1).abs(),1.)&&ne(at,0.){return a}
        if self.base=="box"{ if ne(n.x.abs(),1.)&&ne(o.x,0.){return b} if ne(n.y.abs(),1.)&&ne(o.y,-1.)||ne(n.x.abs(),1.)&&ne(o.x,-1.)||ne(n.z.abs(),1.)&&(ne(o.z,-0.6)||ne(o.z,self.long)){return c} t }
        else if ne(n.z.abs(),1.)&&(ne(o.z,-1.)||ne(o.z,-3.)){c}else{t} }
      Surface::Cylinder{frame,radius}=>{ let o=frame.origin(); if self.base!="box"&&ne(radius.get(),1.)&&ne(frame.axis().z.abs(),1.)&&ne(o.x,0.)&&ne(o.y,0.){b}else{t}}
      Surface::EllipticCylinder{frame,section}=>{ let o=frame.origin(); if self.base=="elr"&&(ne(section.semi_u(),1.)||ne(section.semi_v(),1.))&&ne(frame.axis().z.abs(),1.)&&ne(o.x,0.){b}else{t}}
      _=>t } }
}
trait Fx{fn from_frame_exactish(o:Point3<f64>,x:Vec3<f64>,y:Vec3<f64>,z:Vec3<f64>)->RigidMotion<f64>;}
impl Fx for RigidMotion<f64>{fn from_frame_exactish(o:Point3<f64>,x:Vec3<f64>,y:Vec3<f64>,z:Vec3<f64>)->Self{
  // as turns: z-axis then x
  let zx=Vec3::unit_z(); let ax=zx.cross(z); let s=ax.norm(); let a=s.atan2(z.z);
  let r1=if s<1e-12 {if z.z>0.{Affine3::translation(Vec3::new(0.,0.,0.))}else{Affine3::rotation_about_axis(Point3::origin(),Vec3::unit_x(),PI)}}else{Affine3::rotation_about_axis(Point3::origin(),ax*(1./s),a)};
  let x1=r1.transform_vec(Vec3::unit_x()); let b=z.dot(x1.cross(x)).atan2(x1.dot(x));
  let _=y; let r2=Affine3::rotation_about_axis(Point3::origin(),z.normalize(),b);
  test_support::rigid(&(Affine3::translation(o-Point3::origin())*r2*r1),Tol::witness()) }}
fn sub(a:&B,b:&B)->B{ match topo::subtract(a,b,tol()){Ok(BooleanResult::Body(c))=>c.body,e=>panic!("cut {:?}",e.is_ok())} }
fn vol(b:&B)->(f64,f64){let t=tol(); let e=topo::mass_properties(b,t,topo::test_support::pinned_resolution(t)).unwrap().enclosure;(e.volume,e.volume_pad)}
/// the offset alone, unfinished: does it look?
fn raw(p:&Pose,body:&B){ let t=tol(); let q=if p.mv=="shell"{Pose{mv:"all",..p.clone()}}else{p.clone()};
  let mut ch:Vec<(_,ChartMove<f64>)>=vec![];
  for (k,f) in body.faces(){ if let Some((_,c))=ch.iter_mut().find(|(s,_)|*s==f.surface){c.faces.push(k);continue}
    let d=q.class(body.face_surface(k).unwrap()); 
    ch.push((f.surface,ChartMove{faces:vec![k],distance:f.sense.signed(d)})); }
  let mv:Vec<_>=ch.into_iter().map(|x|x.1).collect(); let mut o:Body<f64>=(**body).clone();
  let _=topo::offset_surfaces_together(&mut o,&mv,Band::linear(t).unwrap(),t,WorkAllowance::ONE); }
fn go(p:&Pose,body:&B)->Result<B,String>{ let t=tol();
  if p.mv=="shell"{ return topo::shell(body,-p.d,t,WorkAllowance::ONE).map(|s|s.body).map_err(|e|format!("{e:?}")) }
  let mut ch:Vec<(_,ChartMove<f64>)>=vec![];
  for (k,f) in body.faces(){ if let Some((_,c))=ch.iter_mut().find(|(s,_)|*s==f.surface){c.faces.push(k);continue}
    let d=p.class(body.face_surface(k).unwrap()); 
    ch.push((f.surface,ChartMove{faces:vec![k],distance:f.sense.signed(d)})); }
  let mv:Vec<_>=ch.into_iter().map(|x|x.1).collect(); let mut o:Body<f64>=(**body).clone();
  topo::offset_surfaces_together(&mut o,&mv,Band::linear(t).unwrap(),t,WorkAllowance::ONE).map_err(|e|format!("{e:?}"))?;
  Ok(finished("moved",o,t)) }
fn word(x:&Result<((f64,f64),bool),String>)->String{ let Err(e)=x else{return String::new()}; let e=e.split("error: ").last().unwrap_or(e); if let Some(i)=e.find("verdict: "){let v=&e[i+9..]; let k:String=v.chars().take_while(|c|c.is_alphanumeric()).collect(); let more=if let Some(j)=v.find("predicate: "){v[j+11..].chars().take(50).collect()}else if let Some(j)=v.find("what: "){v[j+6..].chars().take(60).collect()}else{String::new()}; return format!("{k} {more}")}
  let k:String=e.chars().take_while(|c|c.is_alphanumeric()).collect(); let more:String=if let Some(j)=e.find("predicate: "){e[j+11..].chars().take(60).collect()}else{String::new()}; format!("{k} {more}") }
fn main(){ let a:Vec<String>=std::env::args().collect(); let n:usize=a[1].parse().unwrap(); let seed:u64=a[2].parse().unwrap();
  let only=a.get(3).cloned().unwrap_or_default(); std::panic::set_hook(Box::new(|_|{}));
  let mut tab:BTreeMap<String,usize>=BTreeMap::new(); let mut r=R(0x9e3779b97f4a7c15^seed.wrapping_mul(0x2545F4914F6CDD1D)); for _ in 0..5{r.u();}
  let mut drawn=0; let t0=std::time::Instant::now();
  for k in 0..n{ if t0.elapsed().as_secs()>6000{println!("stopped at {k}");break}
    let tools=["cyl","sph","cone","tor"]; let bases=["rod","rod","cut","cut"]; let tool=tools[k%4];
    let base=bases[r.n(4)]; let boss=r.u()<0.4;
    let mvs:&[&str]=match(tool,base){("ell"|"spd",_)|(_,"elr")=>&["top"],_=>&["all","all","shell","top","side","tool"]}; let mvs:&[&str]=if base!="elr"&&(tool=="ell"||tool=="spd"){&["top","side"]}else if base=="elr"&&!(tool=="ell"||tool=="spd"){&["top","tool"]}else{mvs};
    let mv=mvs[r.n(mvs.len())]; let rr=r.r(0.15,0.6); let q=match tool{"cone"=>r.r(0.2,1.2),"tor"=>rr*r.r(0.15,0.6),_=>rr*r.r(0.4,2.0)};
    let lean=r.r(0.15,1.4)*if r.u()<0.5{1.}else{-1.};
    let mut p=Pose{base,tool,boss,mv,long:0.6,tilt:if base=="elr"{r.r(0.4,0.9)}else{r.r(0.2,0.9)},r:rr,q,u:r.r(0.2,6.),v:if tool=="tor"{r.r(-1.3,1.3)}else{r.r(-1.2,1.2)},psi:lean,phi:if r.u()<0.4{0.}else{r.r(0.,1.4)},depth:if std::env::var_os("SH").is_some(){r.lg(4.*tol().eps(),400.*tol().eps())}else{r.lg(3e-6,0.05)},at:r.r(0.3,6.),d:0.};
    // a slide in half-widths
    let half=(2.*p.depth*rr.min(q.max(0.1))).sqrt(); p.d=(half*r.r(0.2,2.6)).min(0.12)*if r.u()<0.5{1.}else{-1.}; if mv=="shell"{p.d=-p.d.abs()}
    if r.u()<0.6{p.long=(half*r.r(2.5,8.)).min(0.6)}
    if !only.contains('#')||only.contains('s'){ p.d*=r.r(0.5,4.); p.d=p.d.clamp(-0.12,0.12); if p.slides().is_none(){continue} drawn+=1; }
    if !only.is_empty(){ let want=|s:&str|only.split(',').any(|o|o==s||format!("s#{k}")==o); if only.contains('#'){ if !want(""){continue} } else if !(want(base)||want(tool)||want(mv)){continue} }
    let key=format!("{base:4}{tool:5}{}",if boss{"boss  "}else{"groove"});
    let Ok(Some(body))=catch_unwind(AssertUnwindSafe(||p.drawn(false))) else{*tab.entry(format!("{key} -- not cut")).or_default()+=1;continue};
    PROBE[1].store(0,Relaxed); PROBE[0].store(0,Relaxed); let mut looked=0;
    if !only.contains('#'){ MODE.store(0,Relaxed); let _=catch_unwind(AssertUnwindSafe(||raw(&p,&body))); if PROBE[2].load(Relaxed)==0{let w=if std::env::var_os("NL").is_some(){let c=PROBE[0].load(Relaxed);format!("{} rooted {} {}",p.mv,c>0,match catch_unwind(AssertUnwindSafe(||go(&p,&body))){Ok(Ok(b))=>{let f=catch_unwind(AssertUnwindSafe(||p.drawn(true).map(|b|vol(&b)))).ok().flatten(); let v=vol(&b); let v=if p.mv=="shell"{vol(&body).0-v.0}else{v.0}; match f{Some(f)=>if (v-f.0).abs()<1e-9+f.1+vol(&b).1{"right".to_string()}else{println!("NL#{k} {p:?} {v} {f:?}");"OTHER".into()},_=>"nofresh".into()}},Ok(Err(e))=>format!("refuse {:.90}",e.split("error:").last().unwrap()),_=>"panic".into()})}else{String::new()}; *tab.entry(format!("{key} not looked {w}")).or_default()+=1; continue} }
    let mut res=vec![]; let hm=std::env::var("RV_MODE").ok().map_or(0,|s|s.parse().unwrap()); for m in [100usize,hm]{MODE.store(m,Relaxed); PROBE[1].store(0,Relaxed); let g=catch_unwind(AssertUnwindSafe(||go(&p,&body))); looked=PROBE[1].load(Relaxed);
      res.push(match g{Ok(Ok(b))=>{let v=catch_unwind(AssertUnwindSafe(||{ let mv=vol(&b); (mv,topo::validate_pseudomanifold(&b,&topo::ContactRecords::default(),tol()).is_ok())})); match v{Ok((v,ok))=>Ok((v,ok)),_=>Err("built, not measured".into())}},Ok(Err(e))=>Err(e),Err(e)=>Err(format!("PANIC {}",e.downcast_ref::<String>().cloned().unwrap_or_default()))}); }
    let fresh=catch_unwind(AssertUnwindSafe(||p.drawn(true).map(|b|vol(&b)))).ok().flatten();
    let fresh=if mv=="shell"{fresh.map(|f|{let w=vol(&body);(w.0-f.0,w.1+f.1)})}else{fresh};
    let st=|x:&Result<((f64,f64),bool),String>|match(x,fresh){(Err(e),_)=>if e.starts_with("PANIC"){"PANIC".to_string()}else{"refuse".into()},(Ok(((v,pad),ok)),Some((w,wp)))=>format!("{}{}",if (v-w).abs()<1e-9+pad+wp+tol().eps()*0.1{"right"}else{"OTHER"},if *ok{""}else{" INVALID"}),(Ok((_,ok)),None)=>format!("built, no fresh{}",if *ok{""}else{" INVALID"})};
    let f=if fresh.is_some(){"fresh"}else{"nofresh"};
    let what=format!("{} -> {}{}{}",st(&res[0]),st(&res[1]),if looked>0{" [looked]"}else{""},if st(&res[1])=="refuse"{format!(" ({f}) {}",word(&res[1]))}else{String::new()});
    *tab.entry(format!("{key} {what}")).or_default()+=1;
    let same=match(&res[0],&res[1]){(Ok(a),Ok(b))=>a==b,(Err(a),Err(b))=>a==b,_=>false};
    if what.contains("INVALID")||what.contains("PANIC")||(!same)||st(&res[1])=="OTHER"||(looked>0&&st(&res[1])=="refuse"&&fresh.is_some()){
      let cut=|x:&Result<((f64,f64),bool),String>|{let s=format!("{x:?}");s.chars().take(260).collect::<String>()};
      println!("#{k} {what} {p:?}\n    main {}\n    head {}\n    fresh {fresh:?}",cut(&res[0]),cut(&res[1])); }
    if only.contains('#'){ let show=|w:&str,b:&B|{ println!("  {w}: V {} E {} F {}",b.vertices().count(),b.edges().count(),b.faces().count()); for (_,q) in b.vertex_points(){ println!("    {:.9} {:.9} {:.9}",q.x,q.y,q.z) }
        match topo::validate_pseudomanifold(b,&topo::ContactRecords::default(),tol()){Ok(())=>println!("  valid"),Err(e)=>for x in e{println!("  INVALID {:.600}",format!("{x:?}"))}} };
      show("old",&body); MODE.store(0,Relaxed); if let Ok(Ok(b))=catch_unwind(AssertUnwindSafe(||go(&p,&body))){show("moved",&b)}
      let q=if mv=="shell"{Pose{mv:"all",..p.clone()}}else{p.clone()}; if mv=="shell"{ if let Ok(Ok(b))=catch_unwind(AssertUnwindSafe(||go(&q,&body))){show("the inside, offset",&b); println!("  vol {:?}",vol(&b))} }
      if let Ok(Some(b))=catch_unwind(AssertUnwindSafe(||q.drawn(true))){show("fresh",&b)} else {println!("  fresh not cut")} }
  }
  println!("--- {:?} {drawn}",t0.elapsed()); for (k,n) in tab{println!("{n:5} {k}");} let _=TAU; }
