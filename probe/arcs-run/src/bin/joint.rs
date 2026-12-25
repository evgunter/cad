use arh::*; use geom_brep::curve_pair::{meet,Span,MeetFault}; use geom_core::Band;

fn main(){ for e in [1e-9,1e-6,1.37e-12]{ let band=Band::new(e,10.*e).unwrap(); for (a,b,s,f) in [(1.5,0.5,-0.9,11.0),(1.5,0.5,-0.9,12.5),(1.5,0.5,-0.9,25.0),(10.,1.,-0.9,18.0),(10.,1.,-0.9,18.9),(10.,1.,-0.9,25.0),(15.,0.5,-0.9,25.0),(15.,0.5,-0.9,36.0),(1.,1.,-0.9,10.5),(1.,1.,-0.9,25.0)]{
 let k=Con{a,b,t0:0.,q:0,down:false,c:[0.;3],tilt:0.,da:0.}; let c=build::<f64>(&k);
 let x=Span::new(&c,(0.,PI/2.)); let y=Span::new(&c,(PI/2.-f*e/a,TAU+s*e/b));
 let r=[(&x,&y),(&y,&x)].map(|(p,q)|match meet(p,q,band){Ok(m)=>format!("run={} pts={} undecided={}",m.shares_a_run(),m.points.len(),m.undecided.is_some()),Err(r)=>match r.fault{MeetFault::Escalated(d)=>format!("REF {} {:?}",d.predicate.unwrap(),d.margin),o=>format!("{o:?}")}});
 println!("eps {e:e} {a}x{b} slow {s} fast {f}: {r:?}"); }}}
