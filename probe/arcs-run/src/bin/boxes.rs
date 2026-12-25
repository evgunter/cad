use arh::*; use geom::{Curve3,StoresFoot,Frame,Ellipse}; use geom_brep::curve_pair::{meet,Span,Hit}; use geom_core::{Band,Interval,Bounds,Point3,Real,Size,Vec3,Sym,SymBudget,SymRetry,SymRules}; use geom_core::sym::{ParamSymbol,with_session_retry};
type B=Sym<Interval>;
#[derive(Debug,Clone,PartialEq)] struct Out{ans:Option<(bool,usize,bool)>,log:Vec<String>,open:Vec<String>,pt:Option<[(f64,f64);2]>}
trait E2{fn e(&self)->(f64,f64);} impl E2 for f64{fn e(&self)->(f64,f64){(*self,*self)}} impl E2 for B{fn e(&self)->(f64,f64){let i=self.ends().unwrap();(i.lo(),i.hi())}}
#[derive(Clone,Copy,Debug)] struct P{r:f64,r2:f64,ia:(f64,f64),ib:(f64,f64),mode:usize,turn:f64,down:bool}
fn conic<T:StoresFoot>(r:T,r2:Option<T>,turn:T,down:bool)->Curve3<T>{let k=T::from_f64;let (s,c)=turn.sin_cos();let o=Point3::new(k(0.),k(0.25),k(0.));let ax=Vec3::new(k(0.),k(0.),k(if down{-1.}else{1.}));let u=Vec3::new(c,s,k(0.));
 match r2{None=>Curve3::circle(o,ax,Size::fixture(r),u),Some(b)=>Curve3::Ellipse(Ellipse::new(Frame::new(o,ax,u),Size::fixture(r),Size::fixture(b)))}}
/// parameter ends in theta of the first
fn run<T:StoresFoot+E2>(p:&P,s:T,band:Band)->[Out;2]{let k=T::from_f64; let z=k(0.);
 let r=if p.mode==1{k(p.r)+s}else{k(p.r)}; let r2=(p.r2>0.).then(||if p.mode==1{k(p.r2)+s}else{k(p.r2)});
 let t0=if p.mode==2{s}else{z}; let c=conic(r,r2,t0,false); let tt=if p.r2>0.{0.}else{p.turn}; let d=conic(r,r2,t0+k(tt),p.down);
 let sl=if p.mode==0{s}else{z}; let wd=if p.mode==3{s}else{z};
 let a=Span::new(&c,(k(p.ia.0),k(p.ia.1)+wd));
 let (b0,b1)=(k(p.ib.0)+sl,k(p.ib.1)+sl); let own=if p.down{(k(tt)-b1,k(tt)-b0)}else{(b0-k(tt),b1-k(tt))};
 let b=Span::new(&d,own);
 [(&a,&b),(&b,&a)].map(|(x,y)|{let br=geom_core::k_stats::Bracket::open();let m=meet(x,y,band);let l=br.finish();
  Out{ans:m.as_ref().ok().map(|m|(m.shares_a_run(),m.points.len(),m.undecided.is_some())),log:l.verdicts.iter().map(|v|format!("{}:{:?}",v.predicate,v.sign)).collect(),open:l.escalations.iter().map(|e|e.source.predicate.map(|p|p.to_string()).unwrap_or_default()).collect(),
   pt:m.ok().and_then(|m|m.points.iter().find_map(|q|if let(Hit::On{t,..},Hit::On{t:u,..})=(q.on_a,q.on_b){Some([t.e(),u.e()])}else{None}))}})}
fn main(){let a:Vec<String>=std::env::args().collect();let eps:f64=a[1].parse().unwrap();let mut g=Rng(a[2].parse().unwrap());let secs:f64=a[3].parse().unwrap();let ell=a[4]=="ell";let band=Band::new(eps,10.*eps).unwrap();
 let t=std::time::Instant::now();let (mut n,mut cl,mut op,mut refu)=(0,0,0,0);let mut why=std::collections::BTreeMap::<String,usize>::new();
 while t.elapsed().as_secs_f64()<secs{ let r=g.pick(&[0.5,1.0,5.28]);
  let la=match g.n(4){0=>PI,1=>g.r(3.2,6.2),2=>PI+g.r(-0.1,0.1),_=>g.r(0.05,3.0)}; let lb=match g.n(4){0=>PI,1=>la,2=>TAU-la+g.pick(&[0.,0.01,-0.005,20.*eps/r,-20.*eps/r,0.2]),_=>g.r(0.05,6.2)};
  let lb=lb.min(6.283).max(0.01); let a0=g.pick(&[0.,-1.,0.3]);
  let b0=match g.n(6){0=>a0+0.5*la+PI-0.5*lb,1=>a0+la,2=>a0+0.5*(la-lb),3=>a0+0.5*la,4=>a0+la-g.pick(&[5.,20.,100.])*eps/r,_=>a0+g.r(-3.,3.)};
  let p=P{r:if ell{1.5}else{r},r2:if ell{0.5}else{0.},ia:(a0,a0+la),ib:(b0,b0+lb),mode:g.n(4),turn:g.pick(&[0.,0.7,-0.4]),down:g.n(2)==0};
  let w=g.lg(eps*0.1,0.05); let at=if g.n(3)==0{w*g.r(-1.,1.)}else{0.};
  let (lo,hi)=(at-w,at+w);
  let bx=with_session_retry(SymBudget{max_terms:4096,max_degree:128},SymRules::shipped(),SymRetry::kept_atom(),||run::<B>(&p,Sym::param_over(ParamSymbol::new(1),Interval::from_bounds(lo,hi),lo,hi),band)).0;
  let ms:Vec<f64>=[at,lo,hi].into_iter().chain((0..12).map(|_|g.r(lo,hi))).collect(); n+=1;
  let mm:Vec<[Out;2]>=ms.iter().map(|&s|run::<f64>(&p,s,band)).collect();
  for o in 0..2{ let b=&bx[o]; if b.ans.is_none(){refu+=1; if b.open.is_empty(){println!("REFUSED-CLOSED {p:?} {at} {w:e} {b:?}")}} else if b.open.is_empty(){cl+=1}else{op+=1;}
   for x in &b.open{*why.entry(x.clone()).or_default()+=1}
   for (s,m) in ms.iter().zip(&mm){let m=&m[o];
    if let Some(ans)=b.ans{ if b.open.is_empty()&&(m.log!=b.log||m.ans!=b.ans){println!("RECORD-DIFF s={s:e} {p:?} at={at:e} w={w:e} o={o}\n  box {:?} {:?}\n  mem {:?} {:?} {:?}",b.ans,b.log,m.ans,m.log,m.open);break}
     if let Some(ma)=m.ans{ if ma.0!=ans.0{println!("RUN-DIFF s={s:e} {p:?} at={at:e} w={w:e} o={o} {ans:?} {ma:?}");break}}
     if let Some(pt)=b.pt{ let (ta,tb)=if o==0{(pt[0],pt[1])}else{(pt[1],pt[0])}; let wd=if p.mode==3{*s}else{0.};let sl=if p.mode==0{*s}else{0.}; let tt=if ell{0.}else{p.turn};
      let ia=(p.ia.0,p.ia.1+wd);let ib0=(p.ib.0+sl,p.ib.1+sl);let ib=if p.down{(tt-ib0.1,tt-ib0.0)}else{(ib0.0-tt,ib0.1-tt)};
      for (t,iv) in[(ta,ia),(tb,ib)]{ if !(-2..=2).any(|j|{let q=TAU*j as f64;t.0+q>iv.0&&t.1+q<iv.1}){println!("POINT-OUT s={s:e} {p:?} at={at:e} w={w:e} o={o} t={t:?} iv={iv:?} open={:?}",b.open);} }}}}}
 }
 println!("eps {eps:e} ell {ell}: boxes {n}, orders clean {cl} open {op} refused {refu} opens {why:?}");}
