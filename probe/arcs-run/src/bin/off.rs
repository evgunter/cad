use arh::*; use geom_brep::curve_pair::{meet,Span,MeetFault,Hit}; use geom_core::Band;
/// second carrier the same ellipse shifted by dy zeros along the minor axis; b starts `g` zeros past a's stop (g<0 overlaps) at the fast vertex; b's middle at the slow vertex
fn main(){ for e in [1e-9,1e-6,1.37e-12]{ let band=Band::new(e,10.*e).unwrap();
 for (a,b,dy,g) in [(15.,0.5,0.7,-0.0+12.0),(15.,0.5,-0.7,12.0),(15.,0.5,0.9,15.0),(15.,0.5,-0.9,15.0),(15.,0.5,0.0,12.0),(15.,0.5,0.7,-15.0),(15.,0.5,-0.7,-15.0),(15.,0.5,-0.7,-25.0),(10.,1.,0.9,3.0),(10.,1.,-0.9,3.0),(10.,1.,-0.9,-2.0),(10.,1.,0.9,-2.0),(5.,1.,0.9,-6.),(5.,1.,-0.9,-6.),(5.,1.,0.9,-12.),(5.,1.,-0.9,-12.),(30.,0.5,0.9,40.),(30.,0.5,-0.9,40.)]{
 let k=Con{a,b,t0:0.,q:0,down:false,c:[0.;3],tilt:0.,da:0.}; let k2=Con{c:[0.,dy*e,0.],..k}; let (c,c2)=(build::<f64>(&k),build::<f64>(&k2));
 let x=Span::new(&c,(-1.,PI/2.)); let y=Span::new(&c2,(PI/2.+g*e/a,1.5*PI-g*e/a));
 let (p,q)=(c.eval(PI/2.),c2.eval(PI/2.+g*e/a));
 let r=[(&x,&y),(&y,&x)].map(|(p,q)|match meet(p,q,band){Ok(m)=>format!("run={} pts={} {}",m.shares_a_run(),m.points.len(),m.points.iter().find_map(|p|if let(Hit::On{t,..},Hit::On{t:s,..})=(p.on_a,p.on_b){Some(format!("(ta-pi/2)a={:.1}e (tb-pi/2)a={:.1}e",(t-PI/2.)*a/e,(s-PI/2.)*a/e))}else{None}).unwrap_or_default()),Err(r)=>match r.fault{MeetFault::Escalated(d)=>format!("REF {}",d.predicate.unwrap()),o=>format!("{o:?}")}});
 println!("eps {e:e} {a}x{b} dy {dy} gap {g} dist {:.2}e: {r:?}",(p-q).norm()/e); }}}
