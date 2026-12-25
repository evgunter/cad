use arh::*; use geom_brep::curve_pair::{meet,Span,Hit,MeetFault}; use geom_core::Band;
fn main(){ let a:Vec<String>=std::env::args().collect(); let eps:f64=a[1].parse().unwrap(); let seed:u64=a[2].parse().unwrap(); let n:usize=a[3].parse().unwrap(); let mode:&str=&a[4];
 let e=10.0*eps; let band=Band::new(eps,e).unwrap();
 let mut g=Rng(seed);
 for i in 0..n { 
  let round=g.n(3)==0; let asp=if mode.starts_with("thin")||mode.starts_with("nearthin"){g.pick(&[15.0,30.0,100.0])}else{g.pick(&[1.5,3.0,10.0])}; let r=g.lg(0.3,10.0);
  let (ca,cb)= if mode=="near"||(round&&!mode.starts_with("nearthin")) { if mode=="near"&&g.n(2)==0 {(r,r+g.pick(&[-0.4,0.4])*eps)} else {(r,r)}} else if g.n(2)==0 {(r*asp,r)} else {(r,r*asp)};
  let circ=ca==cb;
  let p=if mode.starts_with("near"){1.0}else{0.0};
  let k1=Con{a:ca,b:cb,t0:0.0,q:0,down:false,c:[0.;3],tilt:0.,da:0.};
  let mut f=||p*g.r(-0.25,0.25)*eps;
  let k2=Con{c:[f(),f(),f()],da:f(),tilt:f()/r,t0:0.0,q:0,down:false,..k1};
  let k2=if mode.starts_with("nearthin"){let j=g.n(5);let v=eps*g.pick(&[0.9,-0.9,0.7,-0.7,0.4]);let mut c=Con{c:[0.;3],da:0.,tilt:0.,..k2};match j{0=>c.c[1]=v,1=>c.c[0]=v,2=>{c.da=v*0.95},3=>{c.tilt=v/ca.max(cb)}, _=>{c.c[1]=v*0.35;c.da=v*0.25;c.tilt=v*0.2/ca.max(cb)}};c}else{k2};
  let k2=Con{q:g.n(4) as i32,down:g.n(2)==0,t0:if circ{g.r(-1.,1.)}else{0.0},..k2};
  let k2= if mode=="near"&&!circ&&g.n(2)==0{ // a circle instead, or an ellipse named by other axes
     Con{a:r,b:r,..k2}}else{k2};
  let sp=|t:f64|((ca*t.sin()).powi(2)+(cb*t.cos()).powi(2)).sqrt();
  let th=g.pick(&[0.0,PI/2.0,1.0,2.0,3.7,PI]);
  let th2=th+g.pick(&[PI/2.0,PI,1.0,2.5,4.0,3.0*PI/2.0,5.5]);
  const O:[f64;17]=[0.,0.,0.5,-0.5,0.9,-3.,3.,6.,9.,11.,14.,18.,25.,40.,100.,1e4,-1e4];
  let (o1,o2)=(g.pick(&O),g.pick(&O));
  let (ia,ib)=match g.n(7){
   0|1|2 => { // a = [th,th2], b continues from a's stop back to its start
     ((th,th2),(th2-o1*eps/sp(th2),th+TAU+o2*eps/sp(th))) }
   3 => { let w=g.lg(1e-3,2.0); ((th,th2),(th2-o1*eps/sp(th2),(th2+w).min(th+TAU-1e-3).max(th2+1e-3)))}
   4 => { // short inside or near an end
     let l=g.r(0.2,30.0)*eps/sp(th); let o=g.pick(&[0.,0.4,-0.4,3.,-3.,6.,12.,14.,30.,1e5]); let s=th+o*eps/sp(th);
     ((th,th2),(s,s+l))}
   5 => { // nearly closed against short over its gap
     let gap=g.r(0.0,15.0)*eps/sp(th); let l=g.r(0.2,40.0)*eps/sp(th); let s=th-gap-g.r(0.,1.)*l;
     ((th,th+TAU-gap),(s,s+l))}
   _ => { let la=match g.n(4){0=>TAU,1=>TAU-g.lg(1e-3,1.0),2=>PI,_=>g.r(0.01,6.2)}; let lb=match g.n(4){0=>TAU,1=>TAU-g.lg(1e-3,1.0),2=>PI,_=>g.r(0.01,6.2)};
     let s=th+g.pick(&[0.0,la,-lb,0.5*la,la-lb,1.3,PI])+g.pick(&[0.0,0.3]); ((th,th+la),(s,s+lb))}};
  let (ia,ib)=if mode.ends_with("full"){ let mut gp=|t:f64|{match g.n(3){0=>g.r(0.0,40.0)*eps/sp(t),1=>g.pick(&[0.5,1.0,3.0,12.0,25.0])*eps/sp(t),_=>g.lg(1e-6,0.3)}}; let (ga,gb)=(gp(th),gp(th2)); let rel=match g.n(5){0=>0.0,1=>TAU-ga,2=>g.pick(&[-0.9,0.9,12.0,-12.0,30.0,-30.0])*eps/sp(th),3=>PI,_=>g.r(-3.1,3.1)}; ((th,th+TAU-ga),(th+rel,th+rel+TAU-gb)) }else{(ia,ib)};
  if ib.1<=ib.0||ib.1-ib.0>TAU+1e-15||ia.1-ia.0>TAU+1e-15 {continue}
  let (e1,e2)=((ia.1-ia.0==TAU)&&g.n(2)==0,((ib.1-ib.0-TAU).abs()<1e-14)&&g.n(2)==0);
  let (c1,c2)=(build::<f64>(&k1),build::<f64>(&k2));
  let (mut s1,mut s2)=(Span::new(&c1,own(&k1,ia)),Span::new(&c2,own(&k2,ib)));
  if e1{s1=s1.endless()} if e2{s2=s2.endless()}
  let ov: Vec<_> = if e1&&e2{vec![(0.0,TAU)]}else if e1{vec![ib]}else if e2{vec![ia]}else{overlaps(ia,ib)};
  let ls:Vec<f64>=ov.iter().map(|o|len(ca,cb,o.0,o.1)).collect();
  let mx=ls.iter().cloned().fold(0.0,f64::max);
  let slack=if mode.starts_with("near"){3.0*eps}else{0.02*eps+3e-15*r};
  let (runlb,noub)=(mx>e+slack,mx<e-slack);
  let mut out=vec![]; let mut bad=vec![];
  for (w,x,y,flip) in [("ab",&s1,&s2,false),("ba",&s2,&s1,true)]{
   match meet(x,y,band){
    Ok(m)=>{ let run=m.shares_a_run(); out.push(format!("{}{}{}",if m.shared.is_none(){"X"}else{""},if run{"run".to_string()}else{format!("none{}",m.points.len())},if m.undecided.is_some(){"?"}else{""}));
      if m.shared.is_none(){continue}
      if run&&!runlb&& (noub){bad.push(format!("{w}:FALSE-RUN"))}
      if !run&&runlb{bad.push(format!("{w}:MISSED-RUN"))}
      if run { let p=m.points.iter().find(|p|matches!((p.on_a,p.on_b),(Hit::On{..},Hit::On{..}))).unwrap();
        for (h,k,iv,en) in [(if flip{p.on_b}else{p.on_a},&k1,ia,e1),(if flip{p.on_a}else{p.on_b},&k2,ib,e2)]{ let Hit::On{t,..}=h else{unreachable!()}; {let (pl,ph)=own(k,iv);let m=0.5*(pl+ph);let r=if en{PI+1e-9}else{0.5*(ph-pl)};if (t-m).abs()>r{bad.push(format!("{w}:TURN-OFF"))}} let t=theta(k,t); if en{continue}
          let ok=(-3..=3).any(|j|{let t=t+TAU*j as f64; (t-iv.0)*sp(iv.0)>(if mode.starts_with("near"){1.0}else{3.9})*eps&&(iv.1-t)*sp(iv.1)>(if mode.starts_with("near"){1.0}else{3.9})*eps || ((t-iv.0).min(iv.1-t)>1e-6)});
          if !ok{bad.push(format!("{w}:POINT-OFF"))} } }
      else { for (o,l) in ov.iter().zip(&ls){ if *l<2e-3*eps {continue}
          for t in [o.0,0.5*(o.0+o.1),o.1]{ let q=c1.eval(t); if !m.points.iter().any(|p|(p.point-q).norm()<e+slack){bad.push(format!("{w}:LOST l={:.2}",l/eps));break} } }
        // number of components: merge those near
      }
    }
    Err(f)=>{ let s=match f.fault{MeetFault::Escalated(d)=>format!("{}",d.predicate.map(|p|p.to_string()).unwrap_or_default()),o=>format!("{o:?}").chars().take(30).collect()}; out.push(format!("REF[{s}]")); } } }
  println!("{i}\t{}\t{}\t{}\tmax={:.3} ls={:?} | a={:?} b={:?} k1=({},{}) k2={:?} {}{}",out[0],out[1],bad.join(","),mx/eps,ls.iter().map(|l|(l/eps*100.).round()/100.).collect::<Vec<_>>(),ia,ib,ca,cb,k2,e1,e2);
 }}
