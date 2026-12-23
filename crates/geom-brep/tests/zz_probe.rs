//! throwaway probe
use geom_brep::pair_section::gap::probe::{Pose, gap, read_at};
use std::f64::consts::TAU;
type V=[f64;3];
struct R(u64);
impl R { fn u(&mut self)->f64{ self.0^=self.0<<13; self.0^=self.0>>7; self.0^=self.0<<17; (self.0>>11) as f64/(1u64<<53) as f64}
 fn r(&mut self,a:f64,b:f64)->f64{a+(b-a)*self.u()} fn l(&mut self,a:f64,b:f64)->f64{self.r(a.ln(),b.ln()).exp()}
 fn s(&mut self)->f64{if self.u()<0.5{1.}else{-1.}} fn sl(&mut self,a:f64,b:f64)->f64{if self.u()<0.1{0.0}else{self.s()*self.l(a,b)}}
 fn v(&mut self)->V{loop{let v=[self.r(-1.,1.),self.r(-1.,1.),self.r(-1.,1.)]; let n=dot(v,v).sqrt(); if n>0.1&&n<1.0{return mul(v,1./n)}}}}
fn dot(a:V,b:V)->f64{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]} fn mul(a:V,k:f64)->V{[a[0]*k,a[1]*k,a[2]*k]} fn add(a:V,b:V)->V{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
fn cross(a:V,b:V)->V{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]} fn nz(a:V)->V{mul(a,1./dot(a,a).sqrt())}
fn sq(a:V,b:V)->V{let b=nz(b);nz(add(a,mul(b,-dot(a,b))))}
/// one critical value near a random start, by sampled extremum and golden section
fn crit(p:&Pose,far:bool,g:&mut R)->Option<f64>{ let n=720; let d=|t:f64|read_at(p,far,t)[0]; let s:Vec<f64>=(0..n).map(|k|d(TAU*k as f64/n as f64)).collect();
  let mut e=vec![]; for k in 0..n{let(a,b,c)=(s[(k+n-1)%n],s[k],s[(k+1)%n]); if (b>=a&&b>=c)||(b<=a&&b<=c){e.push((k,b>=a&&b>=c))}} if e.is_empty(){return None}
  let (k,max)=e[(g.u()*e.len() as f64) as usize%e.len()]; let sg=if max{-1.}else{1.}; let (mut lo,mut hi)=((k as f64-1.)*TAU/n as f64,(k as f64+1.)*TAU/n as f64);
  for _ in 0..90{let x=hi-0.618033988749895*(hi-lo);let y=lo+0.618033988749895*(hi-lo); if sg*d(x)<sg*d(y){hi=y}else{lo=x}} Some(d(0.5*(lo+hi)))}
fn make(g:&mut R,kind:u8,fam:u8,eps:f64)->Option<Pose>{
  let big=g.l(0.02,100.0); let a=g.v(); let b1=sq(g.v(),a); let b2=cross(a,b1);
  let cn=if g.u()<0.4{g.l(1.0,500.0)}else{0.0}; let c=mul(g.v(),cn);
  let th=g.r(0.,TAU); let rad=add(mul(b1,th.cos()),mul(b2,th.sin())); let tan=add(mul(b2,th.cos()),mul(b1,-th.sin())); let q=add(c,mul(rad,big));
  let size=match kind{1=>big*g.l(0.2,5.0).min(300.0/big.max(1.0)),2=>g.r(0.1,1.4),_=>0.0};
  let far=kind!=0&&g.u()<0.3; let small=|g:&mut R|g.sl(1e-13,1e-3);
  let mut p=Pose{c,a,u:b1,big,kind,o:[0.;3],d:a,size,radii:[0.;2]};
  // place the partner with a spine point `at`, its tangent there `t`
  let place=|p:&mut Pose,g:&mut R,at:V,t:V,off:V|{ // off: unit square to t
    match kind{0=>{p.d=t;p.o=add(at,mul(t,g.r(-2.,2.)*big))}
     1=>{p.d=sq(cross(t,off),t);let inw=cross(p.d,t);p.o=add(at,mul(inw,size))}
     _=>{ // generator direction in plane (t? ) : cone normal `off` at `at`, generator square to off
       let gn=sq(cross(off,t),off); let ax=nz(add(mul(gn,size.cos()),mul(off,-size.sin()))); let len=g.r(0.3,3.0)*big; p.d=ax; p.o=add(at,mul(gn,-len));}}};
  match fam{
   0=>{ // along the core's tangent, cores nearly touching (a cone: along the tube)
     let (e,z)=(small(g)*big.min(1.0),small(g)*big.min(1.0)); let base=if kind==2{let r=g.r(0.05,0.8)*big;let w=g.r(0.,TAU);mul(add(mul(rad,w.cos()),mul(a,w.sin())),r)}else{[0.;3]};
     let at=add(q,add(base,add(mul(rad,e),mul(a,z)))); let w=g.r(0.,TAU); let off=if kind==2{nz(mul(base,-1.))}else{add(mul(rad,w.cos()),mul(a,w.sin()))};
     let tl=g.sl(1e-16,1e-2); let t=nz(add(tan,mul(off,if kind==2{0.0}else{tl}))); let off=sq(off,t); let t=if kind==2{nz(add(t,mul(cross(off,t),tl)))}else{t}; place(&mut p,g,at,t,off);}
   6=>{ // nearly parallel at a distance
     if kind==2{return None} let w=g.r(0.,TAU); let off=add(mul(rad,w.cos()),mul(a,w.sin())); let off=if g.u()<0.4{a}else{off}; let d=g.l(1e-7,1.0)*big; let at=add(q,mul(off,d)); let z=g.v(); let tl=g.sl(1e-16,1e-3); let t=nz(add(tan,mul(z,tl))); let o2=sq(g.v(),t); place(&mut p,g,at,t,o2);}
   7=>{ // as 6, along the core's axis, where the skew's direction is all rounding
     if kind==2{return None} let d=g.l(1e-6,1e-2)*big; let at=add(q,add(mul(a,d*g.s()),mul(rad,g.sl(1e-14,1e-6)*big))); let z=g.v(); let t=nz(add(tan,mul(z,g.l(1e-13,1e-6)))); let o2=if g.u()<0.5{rad}else{sq(g.v(),t)}; place(&mut p,g,at,t,sq(o2,t));}
   1=>{let t=g.v();let off=sq(g.v(),t);let s=g.r(0.,1.5)*big;let at=add(q,mul(g.v(),s));place(&mut p,g,at,t,off);}
   2|5|9=>{ // near-merging critical points: G'=G''=0 at phi0 by moving the partner
     let t=g.v();let off=sq(g.v(),t);let s=g.r(0.05,1.0)*big;let at=add(q,mul(g.v(),s));place(&mut p,g,at,t,off); let mut phi=g.r(0.,TAU); if fam==5{ if kind==0{return None} let k=g.l(1e-9,0.1)*big;let ax=g.v();p.d=ax;let at=add(q,mul(sq(g.v(),ax),k)); p.o=add(at,mul(ax,g.r(-1.5,1.5)*big)); phi=th;} if fam==9 { // a fold where the core runs along the partner, far off it on the core's axis
       if kind==2||big<0.5{return None} let d=g.l(0.02,1.0)*big; let df=g.l(1e-6,3e-2)*g.s(); let at=add(q,add(mul(a,d*g.s()),mul(rad,1.5*df*df*big))); let z=g.v(); let t=nz(add(tan,mul(z,big/d*df.abs().powi(3)))); let o2=if g.u()<0.5{rad}else{a}; place(&mut p,g,at,t,sq(o2,t)); phi=th+df;}
     let f=|p:&Pose|{let r=read_at(p,far,phi);[r[1]/big,r[2]/big]}; let mut ok=false;
     for _ in 0..60{let y=f(&p); if y[0].abs().max(y[1].abs())<1e-13*big{ok=true;break} let h=1e-6*big; let mut j=[[0.;3];2]; for k in 0..3{let mut m=p;m.o[k]+=h;let mut l=p;l.o[k]-=h;let(a1,a2)=(f(&m),f(&l));for i in 0..2{j[i][k]=(a1[i]-a2[i])/(2.*h)}}
       let (m11,m12,m22)=(dot(j[0],j[0]),dot(j[0],j[1]),dot(j[1],j[1])); let det=m11*m22-m12*m12; if !(det.abs()>1e-12*m11*m22){return None} let(l1,l2)=((m22*y[0]-m12*y[1])/det,(m11*y[1]-m12*y[0])/det);
       let mut st=add(mul(j[0],-l1),mul(j[1],-l2)); let n=dot(st,st).sqrt(); if n>0.3*big{st=mul(st,0.3*big/n)} p.o=add(p.o,st);}
     if !ok{return None} let l=read_at(&p,far,phi)[0]; let k=if fam==9{g.sl(1e-17,1e-11)*big}else{g.sl(1e-16,1e-2)*big}; p.o=add(p.o,mul(g.v(),k)); 
     return level(p,l,g,eps,kind);}
   3=>{ // cores crossing or nearly so, any angle; equal or nearly equal radii
     if kind==2{return None} let t=g.v();let off=sq(g.v(),t);let k=small(g)*big.min(1.);let at=add(q,mul(off,k));place(&mut p,g,at,t,off);}
   _=>{ // the core nearly through the partner's axis: a kink
     if kind==0{return None} let k=small(g)*big.min(1.);let ax=g.v();p.d=ax;let at=add(q,mul(sq(g.v(),ax),k)); p.o=add(at,mul(ax,g.r(-1.5,1.5)*big));
     let l=read_at(&p,far,0.0)[0]; let _=l; }
  }
  let v=if fam==4{ // the value at the core's nearest approach to the axis
     let phi={let w=add(q,mul(c,-1.));dot(w,b2).atan2(dot(w,b1))}; read_at(&p,far,phi)[0]}else{crit(&p,far,g)?};
  level(p,v,g,eps,kind)}
fn level(mut p:Pose,v:f64,g:&mut R,eps:f64,kind:u8)->Option<Pose>{
  let ks=if std::env::var_os("PAR").is_some(){[0.0,0.5,0.9,1.05,1.2,2.0,5.0,8.0,9.0,9.3,9.5,9.7,9.9,10.5,12.0,20.0,50.0,1e3,1e5]}else{[0.0,0.5,0.9,1.05,1.2,1.35,2.0,4.0,7.0,9.5,10.5,12.0,15.0,20.0,50.0,200.0,1000.0,1e4,1e6]}; let k=ks[(g.u()*19.)as usize%19]*g.s(); let l=(v+k*eps).abs();
  if kind==2{ if !(l>1e-3*p.big&&l<0.95*p.big){return None} p.radii=[l,0.0];}
  else if l>0.02*p.big&&g.u()<0.5&&l<1.8*p.big{let f=g.r(0.2,0.8);p.radii=[l*f,l*(1.-f)]}
  else {let r=g.r(0.05,0.8)*p.big; if g.u()<0.5||r-l<=0.01*p.big{p.radii=[r,r+l]}else{p.radii=[r,r-l]}}
  if p.o.iter().any(|x|!(x.abs()<900.0)){return None}
  Some(p)}
#[test]
fn probe(){ let n:usize=std::env::var("N").unwrap().parse().unwrap(); let kind:u8=std::env::var("KIND").unwrap().parse().unwrap(); let iv=std::env::var_os("IV").is_some();
  let mut g=R(std::env::var("SEED").unwrap().parse::<u64>().unwrap().wrapping_mul(0x9e3779b97f4a7c15)|1);
  let only=std::env::var("FAM").ok().map(|f|f.parse::<u8>().unwrap());
  let one=std::env::var("EPS").ok().map(|f|f.parse::<f64>().unwrap()); let wp=std::env::var_os("WP").is_some();
  for eps in [1e-6,1e-9,1e-12]{ if one.is_some_and(|e|e!=eps){continue} for fam in (if let Some(f)=only {f..f+1} else if std::env::var_os("PAR").is_some() {6..8u8} else {0..8u8}){ let mut c=0; let mut tries=0; while c<n&&tries<40*n{tries+=1; let Some(p)=make(&mut g,kind,fam,eps) else {continue}; c+=1;
    let out:Vec<String>=(if wp{[3u8,3,3]}else{[0u8,1,3]}).iter().chain(if iv{[2u8].iter()}else{[].iter()}).map(|&m|{let r=gap(&p,eps,m);format!("{} {:.1} {}",r.0,r.1,r.2)}).collect();
    println!("POSE {eps:e} {fam} {kind} | {} | {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?}",out.join(" "),p.c,p.a,p.u,p.big,p.o,p.d,p.size,p.radii); }}}}
#[test] fn hard(){
 let ps=[("0x07fd",1e-12,Pose{c:[0.637054792242659,0.1594884861899071,-0.03237348531714734],a:[0.6853445947774938,0.5685445424997567,0.45503833860787535],u:[0.43850558286361224,0.17667646339040446,-0.8811913986650702],big:4.1268411923768955,kind:1,o:[1.7607590810276865,4.917290353462974,5.63035882274854],d:[-0.7175697163051246,0.27374935174094256,0.6404334428051027],size:6.05796843733989,radii:[2.008404036262003,2.008404036210632]}),
 ("0xadbc",1e-6,Pose{c:[-234.4761183671632,16.372212436036666,231.36270408013638],a:[0.871109661537135,-0.2348615720673357,0.43128644720500775],u:[0.4388716232540866,-0.02177137181719971,-0.8982859821190134],big:553.9718093148789,kind:1,o:[-836.1586000091469,-391.26769048050727,584.7486571052166],d:[-0.01426733374214827,-0.6219078772672887,-0.782960430277792],size:346.9944766193411,radii:[216.80946548124456,216.80947480650084]}),
 ("sq2",1e-12,Pose{c:[16.909952042996103,26.077582873272497,-14.270457060157774],a:[0.5830657277810899,0.7157129626209374,-0.38443375531223695],u:[-0.5504535398950671,0.0,-0.8348657978483667],big:61.633163516757584,kind:0,o:[23.84729752870605,88.88236751687401,113.17705815280227],d:[0.39531731833511924,0.16345597083862504,0.9038840431280623],size:0.0,radii:[14.836018343503703,14.836018343503703]})];
 for (n,e,p) in ps { let o:Vec<String>=[0u8,1,3,2].iter().map(|&m|{let r=gap(&p,e,m);format!("{} {:.1} {}",r.0,r.1,r.2)}).collect(); println!("POSE {e:e} 9 {} | {} | {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?}",p.kind,o.join(" "),p.c,p.a,p.u,p.big,p.o,p.d,p.size,p.radii); eprintln!("{n} base/raw/wp/iv {}",o.join(" ")); }}

/// Poses about the one that read transverse at 9.5 eps.
#[test] fn near(){ let eps=1e-12; let mut g=R(77777);
 let b=Pose{c:[0.0,0.0,0.0],a:[0.043517580240396994,0.5530014910421763,0.832043010375756],u:[-0.8134468587287191,-0.4638951091713611,0.3508639846311822],big:1.4512775711539152,kind:0,o:[1.4048470870134053,-1.5565009059007888,0.9613190516270527],d:[0.024886147599175214,0.8319735313666597,-0.5542569104332048],size:0.0,radii:[0.3832162490639129,0.3829692273631144]};
 let mut c=0; for i in 0..4000{ let mut p=b; if i>0 { let k=g.l(1e-13,1e-8); p.o=add(p.o,mul(g.v(),k)); let k=g.sl(1e-13,1e-8); p.d=nz(add(p.d,mul(g.v(),k)));
   let Some(v)=crit(&p,false,&mut g) else {continue}; if v>1e-2 {continue} let k=[9.0,9.5,9.8,0.0,0.5,5.0,12.0,30.0][(g.u()*8.0) as usize%8]; let l=(v+k*eps*g.s()).abs(); p.radii=[0.3832162490639129,0.3832162490639129-l]; }
   c+=1; if c>1200 {break}
   let o:Vec<String>=[0u8,1,3].iter().map(|&m|{let r=gap(&p,eps,m);format!("{} {:.1} {}",r.0,r.1,r.2)}).collect();
   println!("POSE {eps:e} 8 0 | {} | {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?}",o.join(" "),p.c,p.a,p.u,p.big,p.o,p.d,p.size,p.radii); }}

/// The same poses at the other scalars: exact points, then boxes.
#[test] fn scalars(){ use geom_brep::pair_section::gap::probe::gap_at; use geom_core::{Interval,Dual,Sym}; use geom_core::Real as _;
 let mut g=R(424243); let pt=|x:f64|Interval::from_bounds(x,x);
 let mut tally:std::collections::BTreeMap<(String,String),(usize,f64)>=Default::default();
 let only:Option<u8>=std::env::var("KIND").ok().map(|k|k.parse().unwrap()); let nn:usize=std::env::var("N").ok().map_or(3,|k|k.parse().unwrap());
 for kind in 0..3u8 { if only.is_some_and(|k|k!=kind){continue} for eps in [1e-6,1e-9,1e-12] { let mut c=0; let mut tries=0; while c<nn&&tries<4000 {tries+=1; let fam=(tries%9) as u8; let fam=if fam==8{9}else{fam}; let Some(p)=make(&mut g,kind,fam,eps) else {continue}; c+=1;
   let f=gap(&p,eps,3); let mut add=|n:String,r:(char,f64)|{let e=tally.entry((n,format!("f64 {} -> {}",f.0,r.0))).or_default();e.0+=1;e.1+=r.1;};
   add("dual<f64>".into(),gap_at::<Dual<f64>>(&p,eps,3,|x,_|Dual::variable(x)));
   add("interval, points".into(),gap_at::<Interval>(&p,eps,3,|x,_|pt(x)));
   add("interval, points, TODAY".into(),gap_at::<Interval>(&p,eps,0,|x,_|pt(x)));
   add("dual<interval>".into(),gap_at::<Dual<Interval>>(&p,eps,3,|x,_|Dual::variable(pt(x))));
   for wd in [0.01,1.0,100.0] { let bx=|x:f64,k:usize|if k==3{Interval::from_bounds(x-wd*eps,x+wd*eps)}else{pt(x)};
     add(format!("sym box {wd} eps"),gap_at::<Sym<Interval>>(&p,eps,3,|x,k|Sym::opaque(bx(x,k))));
     add(format!("sym box {wd} eps, TODAY"),gap_at::<Sym<Interval>>(&p,eps,0,|x,k|Sym::opaque(bx(x,k)))); }
   }}}
 for ((n,v),(c,us)) in tally {println!("SCALAR {n:28} {v:14} {c:5}  mean {:.0} us",us/c as f64);} }

/// `Probe` against `f64`.
#[cfg(feature = "probe")]
#[test] fn probe_scalar(){ use geom_brep::pair_section::gap::probe::gap_at; let mut g=R(99); let mut n=[0usize;2];
 for kind in 0..3u8 { for eps in [1e-6,1e-9,1e-12] { for t in 0..200u32 { let Some(p)=make(&mut g,kind,(t%8) as u8,eps) else {continue};
   let same=gap(&p,eps,3).0==gap_at::<geom_core::k_stats::Probe>(&p,eps,3,|x,_|geom_core::Real::from_f64(x)).0; n[usize::from(!same)]+=1; }}} println!("PROBE same/different {n:?}"); }
