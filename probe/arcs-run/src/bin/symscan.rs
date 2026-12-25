use arh::*; use geom::{Curve3,StoresFoot}; use geom_brep::curve_pair::{meet,Span}; use geom_core::{Band,Interval,Point3,Real,Size,Vec3,Sym,SymBudget,SymRetry,SymRules}; use geom_core::sym::{ParamSymbol,with_session_retry};
/// two circles one within the band, the pair turned by the box; the arcs stand apart at both ends
fn go<T:StoresFoot>(s:T,p:&(f64,f64,f64,f64,[f64;4],bool,f64))->Vec<(Option<bool>,usize,String)>{let k=T::from_f64;let z=k(0.);let(a0,a1,b0,b1,off,down,base)=*p;
 let mk=|x:f64,y:f64,r:f64,t:T,d:bool|{let(sn,cs)=t.sin_cos();Curve3::circle(Point3::new(k(x),k(y),z),Vec3::new(z,z,k(if d{-1.}else{1.})),Size::fixture(k(0.5+r)),Vec3::new(cs,sn,z))};
 let(c,d)=(mk(0.,0.,0.,k(base)+s,false),mk(off[0],off[1],off[2],k(base)+s+k(off[3]),down));let x=Span::new(&c,(k(a0),k(a1)));let y=Span::new(&d,if down{(k(-b1),k(-b0))}else{(k(b0),k(b1))});
 let band=Band::new(1e-9,1e-8).unwrap();
 [(&x,&y),(&y,&x)].iter().map(|(p,q)|{let br=geom_core::k_stats::Bracket::open();let m=meet(p,q,band);let l=br.finish();let ar=l.verdicts.iter().filter(|v|v.predicate.to_string().contains("ArcsRun")).map(|v|format!("{:?}",v.sign)).collect::<String>();(m.ok().map(|m|m.shares_a_run()),l.escalations.len(),ar)}).collect()}
fn main(){let a:Vec<String>=std::env::args().collect();let mut g=Rng(a[1].parse().unwrap());let secs:f64=a[2].parse().unwrap();let st=std::time::Instant::now();
 let(mut n,mut f,mut fclean,mut refu,mut mem)=(0,0,0,0,0);while st.elapsed().as_secs_f64()<secs{
 let a0=g.pick(&[0.,-0.5,0.3,1.5707963]);let wa=g.r(0.3,4.);let(g1,g2)=(g.pick(&[1e-3,0.05,0.3]),g.pick(&[1e-3,0.05,0.3]));if wa+g1+g2>6.0{continue}
 let v=g.pick(&[0.9,-0.9,0.6])*1e-9;let mut off=[0.;4];match g.n(4){0=>off[0]=v,1=>off[1]=v,2=>off[2]=v,_=>off[3]=v*1.4}
 let p=(a0,a0+wa,a0+wa+g1,a0+TAU-g2,off,g.n(2)==0,g.pick(&[0.,0.8,-1.2,3.0]));let w=if a.len()>3{g.lg(a[3].parse().unwrap(),a[4].parse().unwrap())}else{g.r(0.1,0.7)};
 let r=with_session_retry(SymBudget{max_terms:4096,max_degree:128},SymRules::shipped(),SymRetry::kept_atom(),||go(Sym::param_over(ParamSymbol::new(1),Interval::from_bounds(-w,w),-w,w),&p)).0;n+=1;
 for s in [-w,-0.4*w,0.,0.5*w,w]{if go::<f64>(s,&p).iter().any(|x|x.0==Some(true)){mem+=1}}
 for (i,x) in r.iter().enumerate(){match x.0{None=>refu+=1,Some(true)=>{f+=1;if x.1==0{fclean+=1} if f<=3{println!("FALSE-RUN sym order {i} w={w:.3} {p:?} open={} {}",x.1,x.2)}},_=>{}}}}
 println!("boxes {n}: false-run readings {f}, of them with nothing open {fclean}; refused {refu}; member runs {mem}");}
