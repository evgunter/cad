use arh::*; use geom_brep::curve_pair::{meet,Span,MeetFault}; use geom_core::Band;
/// the ellipse a by b, first arc 0..π/2 (slow vertex to fast), second the rest, overlapping by s at 0 and f at π/2 (zeros, lengths)
fn main(){ for e in [1e-9,1e-6,1.37e-12]{ let band=Band::new(e,10.*e).unwrap(); for (a,b,s,f) in [(1.5,0.5,9.0,25.0),(1.5,0.5,9.0,12.0),(1.5,0.5,6.0,17.0),(3.0,1.0,9.0,25.0),(1.5,0.5,11.0,25.0),(1.5,0.5,8.5,9.0),(15.,0.5,0.9,25.0),(15.,0.5,0.9,12.0),(15.,0.5,0.4,11.0),(10.,1.,9.,80.)]{
 let k=Con{a,b,t0:0.,q:0,down:false,c:[0.;3],tilt:0.,da:0.}; let c=build::<f64>(&k);
 let x=Span::new(&c,(0.,PI/2.)); let y=Span::new(&c,(PI/2.-f*e/a,TAU+s*e/b));
 let r=[(&x,&y),(&y,&x)].map(|(p,q)|match meet(p,q,band){Ok(m)=>format!("run={} pts={} undecided={}",m.shares_a_run(),m.points.len(),m.undecided.is_some()),Err(r)=>match r.fault{MeetFault::Escalated(d)=>format!("REF {} {:?}",d.predicate.unwrap(),d.margin),o=>format!("{o:?}")}});
 println!("eps {e:e} {a}x{b} slow {s} fast {f}: {r:?}"); }}}
