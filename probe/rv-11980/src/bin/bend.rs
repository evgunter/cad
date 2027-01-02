#![allow(clippy::all, missing_docs)]
//! Claims 1 and 3 on the reader: the height by bisection of the slack against sampled truth; boxes against members.
use geom::Curve3; use geom_brep::{BendOver, ConicBend, ReferenceNormal, conic_bend_over};
use geom_core::{Tol,Band,Decide,Point3,Vec3,Interval,Sym,SymBudget,ParamSymbol,sym,k_stats::Bracket}; use rvlab::R;
fn band()->Band{let t=Tol::witness();Band::new(t.eps(),10.0*t.eps()).unwrap()}
#[derive(Clone,Copy,Debug)] struct Sc{ell:bool,a:f64,b:f64,t0:f64,span:f64,plus:bool,tilt:f64,lean:f64,slack:f64,far:f64,spin:f64}
fn f(r:&mut R)->f64{(r.n()>>11) as f64/(1u64<<53) as f64}
/// (answer, verdicts, open) ; pars = [a, slack, tilt, lean, span]
fn read<T:Decide>(s:&Sc,v:[T;5])->(String,Vec<String>,usize,){
 let k=T::from_f64; let [a,slack,tilt,lean,span]=v;
 let c=Point3::new(k(s.far),k(-s.far*0.7),k(s.far*0.3));
 let sp=k(s.spin); let u=Vec3::new(sp.cos(),sp.sin(),k(0.0)); let ax=Vec3::unit_z();
 let arc=if s.ell{Curve3::Ellipse(geom::Ellipse::new(geom::Frame::new(c,ax,u),geom_core::Size::fixture(a),geom_core::Size::fixture(k(s.b))))}else{Curve3::circle(c,ax,geom_core::Size::fixture(a),u)};
 let (t0,t1)=(k(s.t0),k(s.t0)+span); let at=if s.plus{t0}else{t1};
 let mut d=arc.deriv(at); if !s.plus{d=-d;} let d2=arc.deriv2(at);
 let bend=ConicBend::of(&arc,d,d2,span); let ext=geom_brep::edge_extent_inf(&arc,t0,t1).length();
 // plane normal: principal normal turned by lean about the tangent, tilted along the tangent
 let t=d.normalize(); let nn=ax.cross(t); let n=nn*lean.cos()+ax*lean.sin()+t*tilt;
 let n=ReferenceNormal::of_split_plane(n.normalize());
 let br=Bracket::open(); let r=conic_bend_over(d,ext,bend,n,Some(slack),band()); let log=br.finish();
 (match r{Ok(BendOver::Side(e))=>format!("{e:?}"),Ok(BendOver::Hidden)=>"Hidden".into(),Err(_)=>"Err".into()},log.verdicts.iter().map(|v|format!("{} {:?}",v.predicate,v.sign)).collect(),log.escalations.len())
}
/// the arc's greatest rise along n and against it, sampled
fn truth(s:&Sc)->(f64,f64){ let ps=(s.spin.cos(),s.spin.sin());
 let p=|t:f64|{let (x,y)=(s.a*t.cos(),if s.ell{s.b}else{s.a}*t.sin());[ps.0*x-ps.1*y,ps.1*x+ps.0*y]};
 let t0=if s.plus{s.t0}else{s.t0+s.span}; let dir=if s.plus{1.0}else{-1.0};
 let (bx,by)=(s.a,if s.ell{s.b}else{s.a});
 let d=[-bx*t0.sin()*dir,by*t0.cos()*dir]; let d=[ps.0*d[0]-ps.1*d[1],ps.1*d[0]+ps.0*d[1]]; let l=(d[0]*d[0]+d[1]*d[1]).sqrt(); let t=[d[0]/l,d[1]/l]; let nn=[-t[1],t[0]];
 let nz=(1.0+s.tilt*s.tilt).sqrt(); let n=[(nn[0]*s.lean.cos()+t[0]*s.tilt)/nz,(nn[1]*s.lean.cos()+t[1]*s.tilt)/nz];
 let mut m=(0.0f64,0.0f64); let _=p;
 for i in 0..=20000{ let w=dir*s.span*i as f64/20000.0; // difference in stable form
  let (dx,dy)=(-2.0*bx*(t0+w/2.0).sin()*(w/2.0).sin(),2.0*by*(t0+w/2.0).cos()*(w/2.0).sin()); let q=[ps.0*dx-ps.1*dy,ps.1*dx+ps.0*dy]; let h=q[0]*n[0]+q[1]*n[1]; m.0=m.0.max(h);m.1=m.1.max(-h);} m }
fn main(){ let n:u64=std::env::args().nth(1).unwrap().parse().unwrap(); let e=Tol::witness().eps(); let mut c=std::collections::BTreeMap::<String,usize>::new(); let mut shown=0;
 let mut worst=0.0f64; let mut worst2=0.0f64;
 for seed in 0..n{ let r=&mut R(seed*7919+13);
  let a:f64=r.of(&[1e-3,0.1,0.5,1.0,30.0,1e3,5e3]); let ell=r.k(2)==0; let b:f64=a*r.of(&[1.0,0.99,0.7,0.3,0.05,0.01]);
  let (a,b):(f64,f64)=if ell&&r.k(2)==0{(b,a)}else{(a,b)};
  let q=core::f64::consts::FRAC_PI_2; let t0=match r.k(3){0=>f(r)*6.28,_=>q*r.k(4) as f64+r.of(&[0.0,0.0,1e-3])};
  let lean:f64=r.of(&[0.0,0.0,0.3,1.2,1.57,3.0,-2.0,3.141592653589793]);
  let span=match r.k(6){0=>f(r)*6.28,1=>r.of(&[3.0,3.1415926,3.2,4.0,6.0,6.28318]),2=>10f64.powf(-1.0-f(r)*4.0),_=>{ // height near some bands
     let h=e*r.of(&[3.0,9.9,10.01,10.3,11.0,12.0,20.0,35.0]); let m=a.max(b); let k=if ell{m/a.min(b).powi(2)}else{1.0/a}; let _=m; (2.0*h/k/lean.cos().abs().max(0.05)).sqrt()/a.min(b)*r.of(&[1.0,1.0,3.0]) } };
  let span=span.min(6.28318);
  let tilt=r.of(&[0.0,0.0,1.0,-1.0])*f(r)*e/(a*span).min(a).max(1e-300)*r.of(&[0.3,1.0,3.0]);
  let slack=e*r.of(&[0.0,1e-7,0.3,0.9,1.1,3.0,9.0,30.0]);
  let s=Sc{ell,a,b,t0,span,plus:r.k(2)==0,tilt,lean,slack,far:r.of(&[0.0,0.0,1.0,1e3]),spin:f(r)*r.of(&[0.0,6.0])};
  let base=[a,slack,tilt,lean,span];
  // claim 1: greatest slack that still shows a side
  let g=|x:f64|read::<f64>(&s,[a,x,tilt,lean,span]);
  let r0=g(0.0); let tr=truth(&s);
  if r0.0=="Enters"||r0.0=="Exits"{ let (mut lo,mut hi)=(0.0,4.0*a.max(b)); for _ in 0..80{let m=0.5*(lo+hi); if g(m).0==r0.0{lo=m}else{hi=m}} let h=lo+10.0*e; let tru=if r0.0=="Exits"{tr.0}else{tr.1};
   let over=h-tru; *c.entry("height read".into()).or_default()+=1; if over>1e-9*tru+1e-13*(a.max(b)){ shown+=1; if shown<25{println!("OVER {h:e} true {tru:e} {s:?}");} *c.entry("OVER".into()).or_default()+=1;} worst=worst.max(over/tru); if h<0.5*tru{*c.entry("under half".into()).or_default()+=1;}
   for q in [e*0.3,e*0.9,e*1.1,3.0*e]{ let x=g(q); let ok=if h-q>10.0*e*(1.0+1e-9){x.0==r0.0&&x==r0}else if h-q<10.0*e*(1.0-1e-9){x.0=="Hidden"&&x.2==0}else{true}; if x.0=="Hidden"&&q<e&&tru>2.0*(10.0*e+q){*c.entry("Hidden, true rise over twice slack+band".into()).or_default()+=1; if tru/e>worst2{worst2=tru/e; println!("HID slack {q:e} true rise {tru:e} shown {h:e} {s:?}");}} if !ok{println!("BAND {q:e} {x:?} {s:?}");} } }
  // claim 3
  let w=r.of(&[1e-10,1e-9,1e-8,1e-6,1e-5,1e-3,1e-12]); let which=r.k(8);
  let half=|i:usize|->f64{ let on=match which{0=>i==1,1=>i==4,2=>i==0,3=>i==2,4=>i==1||i==4,5=>i==1||i==4,6=>i==3,_=>i==0||i==1}; if !on{0.0}else{(match i{0=>(w*a).min(a*0.5),1=>w.min(if r.0%2==0{slack*0.99}else{1.0}),4=>w*span,_=>w}) * if which==5&&i==1{-1.0}else{1.0}} };
  let hv:[f64;5]=core::array::from_fn(half); let p=|z:f64|{let mut v:[f64;5]=core::array::from_fn(|i|base[i]+z*hv[i]); v[1]=v[1].abs(); v};
  let mem:Vec<_>=[-1.0,1.0,0.0,0.37,-0.71,0.003,2.0*f(r)-1.0,2.0*f(r)-1.0].iter().map(|&z|read::<f64>(&s,p(z))).collect();
  let alike=mem.iter().all(|m|*m==mem[0]);
  let iv=|i:usize|{let (l,h)=(base[i]-hv[i].abs(),base[i]+hv[i].abs()); if i==1&&l<0.0{(0.0,h.max(-l))}else{(l,h)}};
  let bi=read::<Interval>(&s,core::array::from_fn(|i|{let(l,h)=iv(i);Interval::from_bounds(l,h)}));
  let sy=sym::with_session(SymBudget{max_terms:256,max_degree:16},||{let x=Sym::param_over(ParamSymbol::new(test_utils::symbol_id("z")),Interval::from_bounds(-1.0,1.0),-1.0,1.0); read::<Sym<Interval>>(&s,core::array::from_fn(|i|{let v=<Sym<Interval> as geom_core::Real>::from_f64(base[i]); let v=if hv[i]==0.0{v}else{v+x*<Sym<Interval> as geom_core::Real>::from_f64(hv[i])}; if i==1&&hv[i]!=0.0{geom_core::Real::abs(v)}else{v}}))}).0;
  for (nm,bx) in [("iv",bi),("sym",sy)]{ let open=bx.2>0; let key=match(alike,open){(true,false)=>if bx==mem[0]{"closed alike"}else{"CLOSED RECORD PARTS"},(false,false)=>"CLOSED OVER DIFFERING MEMBERS",(true,true)=>if mem[0].2>0{"both open"}else{"open though alike"},(false,true)=>"open, members differ"};
   let key2=format!("{nm} {key}"); let ct=c.entry(key2.clone()).or_default(); *ct+=1; if key.starts_with("CLOSED")&&*ct<8{println!("{key2} {s:?} which{which} w{w:e} box {bx:?} mem {:?}",mem);} 
   if which==0{*c.entry(format!("  slack alone {nm} {key}")).or_default()+=1;} if key=="open though alike"&&nm=="iv"{*c.entry(format!("  oa which{which} w{w:e}")).or_default()+=1;} }
 }
 for (k,v) in c{println!("{v:7} {k}");} println!("worst over/true {worst:e}"); }
