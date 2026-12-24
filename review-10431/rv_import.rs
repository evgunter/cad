//! Imports a STEP file; `props` measures it, `bool` cuts it with bricks.
use geom_core::Tol; use std::time::Instant;
fn main(){ let a:Vec<String>=std::env::args().collect(); let text=std::fs::read_to_string(&a[1]).unwrap(); let props=a.get(2).is_some(); let mesh=a.get(2).is_some_and(|s|s=="mesh");
 let tol=Tol::witness(); let t=Instant::now();
 let r=step_import::import_step(&text,&step_import::ImportOptions::default(),tol); let dt=t.elapsed().as_secs_f64();
 match r { Err(e)=>println!("{} import {dt:.2}s REFUSED {}",a[1],e.to_string().chars().take(900).collect::<String>()),
  Ok(i)=>{ let kinds:Vec<String>= match &i { step_import::StepImport::Solid{body,..}=>{ body.faces().map(|(k,_)|format!("{:?}",body.face_surface(k).unwrap().kind())).collect() }, _=>vec![] };
   println!("{} import {dt:.2}s ok {kinds:?}",a[1]);
   if a.get(2).is_some_and(|s|s=="bool") { if let step_import::StepImport::Solid{body,..}=&i { for (what,x,y,z) in [("notch",(0.8,2.0),(0.8,2.0),(0.6,1.4)),("top",(-1.0,2.0),(-1.0,2.0),(1.5,3.0)),("pin",(-1.0,2.0),(0.6,0.8),(0.6,1.4))] {
     let b=topo::test_support::finished("b",topo::test_support::brick::<f64>(x,y,z,tol),tol); for (op,r) in [("subtract",{let t=Instant::now();(topo::subtract(body,&b,tol),t.elapsed().as_secs_f64())}),("intersect",{let t=Instant::now();(topo::intersect(body,&b,tol),t.elapsed().as_secs_f64())})] {
      match r.0 { Err(e)=>println!("  {what} {op} {:.2}s REFUSED {}",r.1,e.to_string().chars().take(160).collect::<String>()), Ok(topo::BooleanResult::Body(bb))=>{ let m=topo::mass_properties(&bb.body,tol,topo::test_support::pinned_resolution(tol)); println!("  {what} {op} {:.2}s ok vol {}",r.1,m.map_or_else(|e|format!("REFUSED {e}"),|m|format!("{:?} pad {:?}",m.enclosure.volume,m.enclosure.volume_pad))); }, Ok(_)=>println!("  {what} {op} {:.2}s other",r.1) }}}}
     return; }
   if props&&!mesh { if let step_import::StepImport::Solid{body,..}=&i { let t=Instant::now(); match topo::mass_properties(body,tol,topo::test_support::pinned_resolution(tol)){ Err(e)=>println!("  props {:.2}s REFUSED {e}",t.elapsed().as_secs_f64()), Ok(m)=>{println!("  stop {:?}, asked {:e} m, width over the ellipse solid's true area {:e} m",m.stop,topo::test_support::pinned_len(tol),2.0*m.enclosure.volume_pad/6.3459);println!("  props {:.2}s vol {:?} pad {:?} area {:?} pad {:?}",t.elapsed().as_secs_f64(),m.enclosure.volume,m.enclosure.volume_pad,m.enclosure.surface_area,m.enclosure.area_pad);}}}}
 }}}
