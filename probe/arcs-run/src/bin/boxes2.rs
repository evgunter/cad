use arh::*; use geom_core::test_support::RawEnds as _; use geom::{Curve3,StoresFoot,Frame,Ellipse}; use geom_brep::curve_pair::{meet,Span,Hit}; use geom_core::{Band,Interval,Bounds,Point3,Real,Size,Vec3,Sym,SymBudget,SymRetry,SymRules}; use geom_core::sym::{ParamSymbol,with_session_retry};
type B=Sym<Interval>;
trait E2{fn e(&self)->(f64,f64);} impl E2 for f64{fn e(&self)->(f64,f64){(*self,*self)}} impl E2 for Interval{fn e(&self)->(f64,f64){(self.lo(),self.hi())}} impl E2 for B{fn e(&self)->(f64,f64){let i=self.ends().unwrap();(i.lo(),i.hi())}}
#[derive(Clone,Copy,Debug)] struct P{a:f64,b:f64,ia:(f64,f64),ib:(f64,f64),mode:usize,down:bool,q:i32,off:[f64;5]}
#[derive(Clone,Debug,PartialEq)] struct Out{run:Option<(bool,usize)>,log:Vec<String>,open:Vec<String>,ta:Option<(f64,f64)>,tb:Option<(f64,f64)>}
/// off: cx, cy, resize u, resize v, turn; mode 0 slide b, 1 both sizes scaled, 2 second's cy, 3 a's stop, 4 whole pair turned
fn run<T:StoresFoot+E2>(p:&P,s:T,band:Band)->[Out;2]{let k=T::from_f64;let z=k(0.);
 let sc=if p.mode==1{k(1.)+s}else{k(1.)}; let tn=if p.mode==4{s}else{z};
 let mk=|cx:T,cy:T,u:T,v:T,rot:T,q:i32,down:bool|->Curve3<T>{let (sn,cs)=rot.sin_cos();
  let (ux,uy)=match q{0=>(cs,sn),1=>(z-sn,cs),2=>(z-cs,z-sn),_=>(sn,z-cs)}; let (u,v)=if q%2==0{(u,v)}else{(v,u)};
  let o=Point3::new(cx,cy,z);let ax=Vec3::new(z,z,k(if down{-1.}else{1.}));let r=Vec3::new(ux,uy,z);
  if p.a==p.b&&p.off[2]==0.&&p.off[3]==0.{Curve3::circle(o,ax,Size::fixture(u),r)}else{Curve3::Ellipse(Ellipse::new(Frame::new(o,ax,r),Size::fixture(u),Size::fixture(v)))}};
 let c=mk(z,z,k(p.a)*sc,k(p.b)*sc,tn,0,false);
 let cy=if p.mode==2{k(p.off[1])+s}else{k(p.off[1])};
 let d=mk(k(p.off[0]),cy,k(p.a)*sc+k(p.off[2]),k(p.b)*sc+k(p.off[3]),tn+k(p.off[4]),p.q,p.down);
 let sl=if p.mode==0{s}else{z};let wd=if p.mode==3{s}else{z};
 let a=Span::new(&c,(k(p.ia.0),k(p.ia.1)+wd)); let o=k(PI/2.*p.q as f64);let (b0,b1)=(k(p.ib.0)+sl,k(p.ib.1)+sl);
 let b=Span::new(&d,if p.down{(o-b1,o-b0)}else{(b0-o,b1-o)});
 [(&a,&b,false),(&b,&a,true)].map(|(x,y,f)|{let br=geom_core::k_stats::Bracket::open();let m=meet(x,y,band);let l=br.finish();
  let pt=m.as_ref().ok().and_then(|m|m.points.iter().find_map(|q|if let(Hit::On{t,..},Hit::On{t:u,..})=(q.on_a,q.on_b){Some(if f{(u.e(),t.e())}else{(t.e(),u.e())})}else{None}));
  Out{run:m.ok().map(|m|(m.shares_a_run(),m.points.len())),log:l.verdicts.iter().map(|v|format!("{}:{:?}",v.predicate,v.sign)).collect(),open:l.escalations.iter().map(|e|e.source.predicate.map(|p|p.to_string()).unwrap_or_default()).collect(),ta:pt.map(|p|p.0),tb:pt.map(|p|p.1)}})}
fn main(){let a:Vec<String>=std::env::args().collect();let eps:f64=a[1].parse().unwrap();let mut g=Rng(a[2].parse().unwrap());let secs:f64=a[3].parse().unwrap();let sym=a[4]=="sym";let what=a[5].as_str();let e=10.*eps;let band=Band::new(eps,e).unwrap();
 let st=std::time::Instant::now();let(mut n,mut cl,mut op,mut refu,mut runs,mut nones)=(0,0,0,0,0,0);let mut why=std::collections::BTreeMap::<String,usize>::new();let mut bad=std::collections::BTreeMap::<&str,usize>::new();
 while st.elapsed().as_secs_f64()<secs{
  let (ea,eb)=match what{"circ"|"wide"|"vast"=>{let r=g.pick(&[0.5,5.28]);(r,r)},_=>*[(1.5,0.5),(15.,0.5),(5.,1.),(30.,0.5)].get(g.n(4)).unwrap()};
  let v=eps*g.pick(&[0.9,-0.9,0.6,-0.6]);let mut off=[0.;5]; if g.n(4)!=0{match g.n(6){0=>off[1]=v,1=>off[0]=v,2=>off[2]=v,3=>off[3]=v,4=>off[4]=v*0.7/ea,_=>{off[1]=v*0.3;off[2]=v*0.2;off[3]=-v*0.2;off[4]=v*0.15/ea}}}
  let sp=|t:f64|((ea*t.sin()).powi(2)+(eb*t.cos()).powi(2)).sqrt();
  let th=g.pick(&[0.,PI/2.,1.,-0.5]); let th2=th+match g.n(5){0=>PI/2.,1=>PI,2=>TAU-g.lg(3.*eps/sp(th),0.3),3=>g.r(3.2,6.2),_=>g.r(0.02,3.)};
  let mut o=||g.pick(&[0.,0.,0.5,-0.6,-15.,-40.,15.,25.,60.,1e3,-1e3,1e6,-1e6]); let (o1,o2)=(o(),o());
  let ib=match g.n(5){0|1|2=>(th2-o1*eps/sp(th2),th+TAU+o2*eps/sp(th)),3=>{let s=g.r(th,th2);(s,s+g.lg(3.*eps/sp(s),2.))},_=>{let s=th+g.r(-3.,3.);(s,s+g.r(0.1,6.2))}};
  if ib.1<=ib.0||ib.1-ib.0>TAU{continue}
  let p=P{a:ea,b:eb,ia:(th,th2),ib,mode:g.n(5),down:g.n(2)==0,q:g.n(4)as i32,off};
  let mut w=if what=="vast"||what=="vastell"{g.lg(0.5,if p.mode==1{0.9}else{4.5})}else if what=="wide"||what=="wideell"{g.lg(1e-3,if p.mode==1{0.5}else{2.5})}else{g.lg(0.03*eps/ea,0.03)}; if p.mode==2{w=(eps-off[1].abs()).max(0.05*eps)*g.r(0.05,0.9)*if off[2..].iter().any(|x|*x!=0.)||off[0]!=0.{0.1}else{1.0}}
  if p.mode==3{w=w.min(0.9*(TAU-(th2-th))).min(0.9*(th2-th)); if w<=0.{continue}} let (lo,hi)=(-w,w); n+=1;
  let bx=if sym{with_session_retry(SymBudget{max_terms:4096,max_degree:128},SymRules::shipped(),SymRetry::kept_atom(),||run::<B>(&p,Sym::param_over(ParamSymbol::new(1),Interval::from_bounds(lo,hi),lo,hi),band)).0}else{run::<Interval>(&p,Interval::from_bounds(lo,hi),band)};
  let ms:Vec<f64>=[0.,lo,hi].into_iter().chain((0..8).map(|_|g.r(lo,hi))).collect();
  for i in 0..2{let b=&bx[i]; for x in &b.open{*why.entry(x.rsplit("::").take(2).collect::<Vec<_>>().join("<")).or_default()+=1}
   let Some((r,np))=b.run else{refu+=1;continue}; if r{runs+=1}else{nones+=1} if b.open.is_empty(){cl+=1}else{op+=1}
   for &s in &ms{let m=&run::<f64>(&p,s,band)[i];
    let ia=(p.ia.0,p.ia.1+if p.mode==3{s}else{0.});let sl=if p.mode==0{s}else{0.};let ibb=(p.ib.0+sl,p.ib.1+sl);
    let ov=overlaps(ia,ibb);let mx=ov.iter().map(|o|len(ea,eb,o.0,o.1)).fold(0.,f64::max);
    let mut say=|w:&'static str|{let c=bad.entry(w).or_default();*c+=1;if *c<=3{println!("{w} s={s:e} w={w2:e} i={i} mx={:.2} box={:?} mem={:?} {p:?} boxopen={:?} memlog={:?} boxlog={:?}",mx/eps,(r,np,b.ta),(m.run,m.ta,&m.open),b.open,m.log,b.log,w2=hi)}};
    if r&&mx<e-3.*eps{say("FALSE-RUN")} if !r&&mx>e+3.*eps{say("MISSED")}
    if b.open.is_empty(){ if m.log!=b.log{say(if m.log.iter().any(|x|x.contains("ArcsRun"))&&b.log.iter().any(|x|x.contains("ArcsRun")){"RECORD-DIFF-RUN"}else{"RECORD-DIFF-POSE"})}else if m.run!=b.run{say("ANS-DIFF")}}
    else if let Some(x)=m.run{ if x.0!=r{say("MEMBER-PARTS")}}
    if let(true,Some(t))=(r,b.ta){let t=if p.mode==4{t}else{t}; let ok=ov.iter().any(|o|len(ea,eb,o.0,o.1)>e-3.*eps&&{let m=0.5*(o.0+o.1);let sl=3.*eps/eb+1e-9;{let q=if m<ia.0-sl{TAU}else if m>ia.1+sl{-TAU}else{0.};t.0<=m+q+sl&&t.1>=m+q-sl}}); if !ok{say("POINT-ELSEWHERE")} if let Some(u)=b.tb{let o=PI/2.*p.q as f64;let ok=ov.iter().any(|v|len(ea,eb,v.0,v.1)>e-3.*eps&&{let m=0.5*(v.0+v.1);let m=if p.down{o-m}else{m-o};let (l,h)=if p.down{(o-ibb.1,o-ibb.0)}else{(ibb.0-o,ibb.1-o)};let sl=3.*eps/eb+1e-9;(-2..=2).any(|j|{let m=m+TAU*j as f64;m>=l-sl&&m<=h+sl&&u.0<=m+sl&&u.1>=m-sl})});if !ok{say("TB-ELSEWHERE")}} if t.1-t.0>=TAU-1e-6{say("NOTE-POINT-WHOLE-TURN")}}
   }}}
 println!("eps {eps:e} sym {sym} {what}: boxes {n}, clean {cl} open {op} refused {refu}; runs {runs} none {nones}; bad {bad:?}; opens {why:?}");}
