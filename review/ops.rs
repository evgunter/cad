use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::test_support::*;
use std::panic::{catch_unwind, AssertUnwindSafe};
type B = topo::AtRestBody<f64>;
struct Rng(u64);
impl Rng { fn n(&mut self)->u64{ self.0^=self.0<<13; self.0^=self.0>>7; self.0^=self.0<<17; self.0 }
 fn r(&mut self,a:f64,b:f64)->f64{ a+(b-a)*((self.n()>>11) as f64/(1u64<<53) as f64)} fn k(&mut self,n:u64)->u64{ (self.n()>>5)%n } }

fn place(b:topo::Body<f64>,r:&mut Rng,near:Vec3<f64>,tilt:bool,t:Tol)->B{
  let ax=Vec3::new(r.r(-1.,1.),r.r(-1.,1.),r.r(-1.,1.)+0.01).normalize();
  let a= if tilt { r.r(0.1,1.5)} else {0.0};
  let m=Affine3::translation(near)*Affine3::rotation_about_axis(Point3::origin(),ax,a);
  let b=topo::transform_rigid(&b,&geom_core::test_support::rigid(&m,t)).unwrap();
  finished("op",b,t)
}
fn solid(k:u64,r:&mut Rng,near:Vec3<f64>,t:Tol)->(String,B){
  let tilt=r.k(4)!=0;
  match k {
   0=>{let q=r.r(0.5,1.2);(format!("ball{q:.3}"),place(ball_poled(q,Vec3::new(0.,0.,0.),Vec3::new(0.,0.,1.),t),r,near,tilt,t))}
   1=>{let q=r.r(0.2,0.7);let h=r.r(1.0,2.0);
      let v=vec![(Point2::new(0.0,-h),0.0),(Point2::new(q,-h),0.0),(Point2::new(q,h),0.0),(Point2::new(0.0,h),0.0)];
      (format!("rod{q:.3}"),place(revolved_about_y(v,sweep::Revolution::Full,t),r,near,tilt,t))}
   2=>{let q=r.r(0.5,1.2);let h=r.r(1.0,2.0);
      let v=vec![(Point2::new(0.0,-0.4*h),0.0),(Point2::new(q,-0.4*h),0.0),(Point2::new(0.0,0.6*h),0.0)];
      (format!("cone{q:.3}"),place(revolved_about_y(v,sweep::Revolution::Full,t),r,near,tilt,t))}
   _=>{let q=r.r(0.2,0.4);let m=r.r(0.8,1.3);
      let v=vec![(Point2::new(m-q,0.0),1.0),(Point2::new(m+q,0.0),1.0)];
      (format!("torus{m:.3}/{q:.3}"),place(revolved_about_y(v,sweep::Revolution::Full,t),r,near,tilt,t))}
  }}
fn short(s:String)->String{ let mut s:String=s.split_whitespace().collect::<Vec<_>>().join(" "); s.truncate(s.char_indices().nth(170).map_or(s.len(),|x|x.0)); s }
fn vol(b:&B,t:Tol)->Result<(f64,f64),String>{ topo::mass_properties(b,t,topo::test_support::pinned_resolution(t)).map(|m|(m.enclosure.volume,m.enclosure.volume_pad)).map_err(|e|short(format!("{e:?}")))}
fn meshvol(b:&B,d:f64,t:Tol)->Result<f64,String>{ let m=mesh::tessellate(b,d,t).map_err(|e|short(format!("{e:?}")))?;
  let mut v=0.0; for p in &m.patches { for tr in &p.triangles { let q=|i:usize| m.positions[tr[i] as usize]-Point3::origin(); v+=q(0).dot(q(1).cross(q(2)))/6.0; } } Ok(v)}
fn step(b:&B,t:Tol)->Result<String,String>{ let s=step_export::step_string(b,&step_export::StepOptions::default(),t).map_err(|e|short(format!("EXP {e:?}")))?;
  match step_import::import_step(&s,&step_import::ImportOptions::default(),t){ Err(e)=>Err(short(format!("IMP {e:?}"))), Ok(step_import::StepImport::Solid{body,..})=>Ok(match vol(&body,t){Ok((v,_))=>format!("{v:.5}"),Err(e)=>format!("vol {e}")}), Ok(_)=>Err("other".into())}}
type Run=Result<topo::BooleanResult<f64>,topo::BooleanError>;
fn run(op:u64,a:&B,b:&B,t:Tol)->Run{ match op{0=>topo::union(a,b,t),1=>topo::intersect(a,b,t),_=>topo::subtract(a,b,t)}}
fn report(tag:&str,f:impl FnOnce()->Run,t:Tol,full:bool)->Option<B>{
  let t0=std::time::Instant::now();
  #[cfg(feature="pins")] let c0=geom_brep::locus_certificate::counts::of(geom_brep::Certified::Locus);
  let got=catch_unwind(AssertUnwindSafe(f));
  #[cfg(feature="pins")] { let c=geom_brep::locus_certificate::counts::of(geom_brep::Certified::Locus); eprintln!("{tag} certs {}/{}",c.0-c0.0,c.1-c0.1); }
  eprintln!("{tag} time {:.2}",t0.elapsed().as_secs_f64());
  match got { Err(p)=>{println!("{tag} | PANIC {}",short(p.downcast_ref::<String>().cloned().unwrap_or_default()));None}
   Ok(Err(e))=>{println!("{tag} | REFUSED {}",short(format!("{e:?}")));None}
   Ok(Ok(r))=>match r.body(){None=>{println!("{tag} | EMPTY");None}
     Some(b)=>{ let b=b.body.clone(); let v=vol(&b,t); let mut kinds=std::collections::BTreeMap::new();
       for (e,_) in b.edges(){ if let Some(c)=b.edge(e).and_then(|e|e.certified().cloned()){ *kinds.entry(format!("{:?}",c.stored_carrier().kind())).or_insert(0)+=1; } }
       let vs=match v{Ok((v,p))=>format!("vol {v:.7} pad {p:.1e}"),Err(e)=>format!("vol ERR {e}")};
       print!("{tag} | faces {} edges {} {:?} {vs}",b.faces().count(),b.edges().count(),kinds);
       if full { let m=catch_unwind(AssertUnwindSafe(||meshvol(&b,2e-3,t))).unwrap_or(Err("PANIC".into())); let s=catch_unwind(AssertUnwindSafe(||step(&b,t))).unwrap_or(Err("PANIC".into()));
         print!(" mesh {} step {}",m.map(|v|format!("{v:.4}")).unwrap_or_else(|e|format!("ERR {e}")),s.unwrap_or_else(|e|format!("ERR {e}"))); }
       println!(); Some(b)}}}
}
fn main(){
  let a:Vec<String>=std::env::args().collect(); let lo:u64=a[1].parse().unwrap(); let hi:u64=a[2].parse().unwrap(); let t=Tol::witness();
  std::panic::set_hook(Box::new(|_|{}));
  for seed in lo..hi { let mut r=Rng(seed.wrapping_mul(0x9E3779B97F4A7C15)|1); for _ in 0..5{r.n();}
    let pairs=[(0,1),(0,3),(1,1),(1,3),(0,2),(1,2),(2,2),(3,3),(0,0)];
    let (ka,kb)=pairs[(seed%9) as usize];
    let near=Vec3::new(r.r(-0.6,0.6),r.r(-0.6,0.6),r.r(-0.6,0.6)); let far= if ka==3||kb==3 { near+Vec3::new(1.0,0.0,0.0)} else {near};
    let mk=catch_unwind(AssertUnwindSafe(||{let a=solid(ka,&mut r,Vec3::new(0.,0.,0.),t); let b=solid(kb,&mut r,if kb==3{far-Vec3::new(1.,0.,0.)}else{far},t);(a,b)}));
    let Ok(((na,a),(nb,b)))=mk else {println!("{seed} nobuild");continue};
    let id=format!("{seed} {na}x{nb}");
    let u=report(&format!("{id} AuB"),||run(0,&a,&b,t),t,true);
    report(&format!("{id} BuA"),||run(0,&b,&a,t),t,false);
    let i=report(&format!("{id} AnB"),||run(1,&a,&b,t),t,true);
    report(&format!("{id} BnA"),||run(1,&b,&a,t),t,false);
    let d=report(&format!("{id} A-B"),||run(2,&a,&b,t),t,true);
    report(&format!("{id} B-A"),||run(2,&b,&a,t),t,false);
    // repeated and nested
    if let (Some(i),Some(d))=(&i,&d){ report(&format!("{id} (A-B)u(AnB)"),||run(0,d,i,t),t,false); report(&format!("{id} (AnB)u(A-B)"),||run(0,i,d,t),t,false);}
    if let Some(u)=&u { report(&format!("{id} (AuB)-B"),||run(2,u,&b,t),t,false); report(&format!("{id} (AuB)nA"),||run(1,u,&a,t),t,false);
      let bx:topo::Body<f64>=block(4.0,4.0,4.0,t); let bx=finished("bx",topo::transform_rigid(&bx,&geom_core::test_support::rigid(&Affine3::translation(Vec3::new(0.013,-2.0,-2.0)),t)).unwrap(),t);
      report(&format!("{id} (AuB)-box"),||run(2,u,&bx,t),t,true);
      let (nc,c)=solid(1,&mut r,near*0.5,t); report(&format!("{id} (AuB)-{nc}"),||run(2,u,&c,t),t,true); }
  }
}
