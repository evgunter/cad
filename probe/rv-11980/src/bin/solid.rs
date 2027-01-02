#![allow(clippy::all, missing_docs)]
//! Users' solids whose curved rims touch a flat block's faces at a corner: chosen poses. solid <kinds,> <from> <to>
use rvlab::*; use topo::BooleanOp::{self,*}; use geom_core::{Point3,Vec3};
type P2=(f64,f64); type Lp=Vec<(P2,f64)>;
use core::f64::consts::PI;
fn area(l:&Lp)->Vec<P2>{ let n=l.len(); let mut o=vec![]; for i in 0..n{ let ((a,b),k)=(l[i],l[(i+1)%n].0); o.push(a); if b!=0.0{ let th=4.0*b.atan(); let c=((k.0-a.0),(k.1-a.1)); let h=(1.0/b-b)/4.0; // centre
  let m=((a.0+k.0)/2.0-c.1*h*1.0,(a.1+k.1)/2.0+c.0*h); let m=(m.0,m.1); let s=((th.abs()/ (2.0*PI))*2000.0).ceil().max(1.0) as usize; for j in 1..s{ let t=th*j as f64/s as f64; let d=(a.0-m.0,a.1-m.1); o.push((m.0+d.0*t.cos()-d.1*t.sin(),m.1+d.0*t.sin()+d.1*t.cos())); } } } o }
fn common(a:&[P2],b:&[P2])->f64{ // scanline
  let ys=|p:&[P2]|(p.iter().map(|q|q.1).fold(f64::MAX,f64::min),p.iter().map(|q|q.1).fold(f64::MIN,f64::max)); let (a0,a1)=ys(a);let(b0,b1)=ys(b); let(lo,hi)=(a0.max(b0),a1.min(b1)); if hi<=lo{return 0.0} let n=1500; let h=(hi-lo)/n as f64;
  let xs=|p:&[P2],y:f64|{let mut v=vec![]; for i in 0..p.len(){let(q,r)=(p[i],p[(i+1)%p.len()]); if (q.1>y)!=(r.1>y){v.push(q.0+(y-q.1)*(r.0-q.0)/(r.1-q.1));}} v.sort_by(f64::total_cmp); v};
  (0..n).map(|i|{let y=lo+(i as f64+0.5)*h; let(u,w)=(xs(a,y),xs(b,y)); let mut s=0.0; for c in u.chunks(2){for d in w.chunks(2){ if c.len()==2&&d.len()==2{s+=(c[1].min(d[1])-c[0].max(d[0])).max(0.0);}}} s*h}).sum() }
fn circ(c:P2,r:f64,angs:&[f64],s:f64)->Lp{ let n=angs.len(); (0..n).map(|i|{let(a,b)=(angs[i],if i+1<n{angs[i+1]}else{angs[0]+2.0*PI}); ((c.0+r*(a+s).cos(),c.1+r*(a+s).sin()),((b-a)/4.0).tan())}).collect() }
fn rot(l:&Lp,a:f64)->Lp{ l.iter().map(|&((x,y),b)|((x*a.cos()-y*a.sin(),x*a.sin()+y*a.cos()),b)).collect() }
fn main(){ std::panic::set_hook(Box::new(|_|{}));
 let a:Vec<String>=std::env::args().skip(1).collect(); let (from,to):(u64,u64)=(a[0].parse().unwrap(),a[1].parse().unwrap());
 let next=std::sync::Arc::new(std::sync::atomic::AtomicU64::new(from));
 let hs:Vec<_>=(0..4).map(|_|{let next=next.clone();std::thread::Builder::new().stack_size(256<<20).spawn(move||loop{let s=next.fetch_add(1,std::sync::atomic::Ordering::SeqCst);if s>=to{break} let d=std::panic::catch_unwind(||one(s)).unwrap_or_else(|_|format!("{s} DOCPANIC\n")); print!("{d}");}).unwrap()}).collect(); for h in hs{h.join().unwrap();} }
fn one(seed:u64)->String{ let r=&mut R(seed.wrapping_mul(0x9234_5678_9abc_def1)^4242); let e=tol().eps(); let mut out=String::new();
 // The shared vertex is the origin; the rim's tangent there is ±y.
 let rad=r.of(&[0.5,0.5,0.25,2.0]); let side=r.of(&[1.0,-1.0]); // centre at (-rad*side,0): the rod bends away from x=0
 let c=(-rad*side,0.0); let base=if side>0.0{0.0}else{PI};
 // where the rim's next vertices stand: quarter turns, or an arc that ends at a chosen height
 let hts=[5.0,9.5,10.1,10.4,10.95,11.3,12.0,14.0,25.0,40.0]; let short=r.k(3)==0; let th=|h:f64|2.0*(h*e/(2.0*rad)).sqrt().asin();
 let hh=r.of(&hts); let angs:Vec<f64>=if short{ match r.k(3){0=>vec![0.0,th(hh),2.0,4.0],1=>vec![0.0,2.0,4.0,2.0*PI-th(hh)],_=>vec![0.0,th(hh),2.0,4.0,2.0*PI-th(r.of(&hts))]} }else{ match r.k(5){0=>vec![0.0,PI],1=>vec![0.0,PI/2.0,PI,1.5*PI],2=>vec![0.0,1.0,4.0],3=>vec![0.0,1.75*PI],_=>vec![0.0,PI/4.0,2.0,4.0]} };
 let kind=r.k(7);
 let (mut rod,rname):(Lp,&str)=match kind{ 0..=4=>(circ(c,rad,&angs,base),"rod"),
   5=>{ // a block with a rounded edge whose arc starts at the origin along y, on a straight run
     let q=side; let v:Vec<(P2,f64)>=vec![((0.0,-0.7),0.0),((0.0,0.0),0.0),((0.0,0.0),0.0)]; let _=v; let k=(PI/8.0).tan();
     let l:Lp=if q>0.0{vec![((0.0,-0.7),0.0),((0.0,0.0),k),((-rad,rad),0.0),((-rad-0.6,rad),0.0),((-rad-0.6,-0.7),0.0)]}else{vec![((0.0,0.0),-k),((rad,rad),0.0),((-0.8,rad),0.0),((-0.8,-0.7),0.0),((0.0,-0.7),0.0)]}; (l,"rounded") }
   _=>{ // a lens / D: arc and chord
     let l:Lp=if side>0.0{vec![((0.0,0.0),(PI/8.0).tan()),((-rad,rad),0.0),((-rad,0.0),0.0)]}else{vec![((0.0,0.0),0.0),((rad,0.0),0.0),((rad,rad),(PI/8.0).tan())]}; (l,"pie") } };
 // a block with a corner at the origin and a side along ±y
 let blocks:[Lp;8]=[vec![((0.0,0.0),0.0),((0.5,0.0),0.0),((0.5,0.6),0.0),((0.0,0.6),0.0)],vec![((0.0,0.0),0.0),((-0.5,0.0),0.0),((-0.5,-0.6),0.0),((0.0,-0.6),0.0)],
  vec![((0.0,0.0),0.0),((0.0,0.6),0.0),((-0.5,0.6),0.0),((-0.5,0.0),0.0)],vec![((0.0,0.0),0.0),((0.0,-0.6),0.0),((0.5,-0.6),0.0),((0.5,0.0),0.0)],
  vec![((0.0,0.0),0.0),((0.7,-0.4),0.0),((0.7,0.8),0.0),((0.0,0.8),0.0)],vec![((0.0,0.0),0.0),((0.0,0.8),0.0),((-0.3,0.8),0.0)],
  // reentrant at the origin
  vec![((0.0,0.0),0.0),((0.0,-0.7),0.0),((0.8,-0.7),0.0),((0.8,0.7),0.0),((-0.8,0.7),0.0),((-0.8,0.0),0.0)],
  // its side runs on through the origin, a flush vertex by a corner of 1e-0 slope
  vec![((0.0,0.0),0.0),((0.9,-0.9),0.0),((0.9,0.9),0.0),((0.0,0.9),0.0)]];
 let bi=r.k(blocks.len()); let mut block=blocks[bi].clone();
 if std::env::var_os("ROUND").is_some(){ let q=r.of(&[0.25,0.5,0.6,2.0]); let k=(PI/8.0).tan(); let w=0.4;
  // the side x = 0 meets a wall round about (+-q,0) at the origin
  block=match bi%6{0=>vec![((0.0,0.0),-k),((q,q),0.0),((q+w,q),0.0),((q+w,-w),0.0),((0.0,-w),0.0)].into_iter().rev().collect::<Lp>(),
   1=>vec![((0.0,-w),0.0),((0.0,0.0),k),((-q,q),0.0),((-q-w,q),0.0),((-q-w,-w),0.0)],
   2=>vec![((0.0,0.0),0.0),((0.0,w),0.0),((-q-w,w),0.0),((-q-w,-q),0.0),((-q,-q),k)],
   3=>vec![((0.0,0.0),k),((-q,q),0.0),((-q,0.0),0.0)],
   4=>vec![((0.0,0.0),k),((-q,q),0.0),((-q,-q),k)],
   _=>vec![((0.0,0.0),-k),((q,q),0.0),((-w,q),0.0),((-w,-w),0.0),((0.0,-w),0.0)]};
  if bi%6==0{ // reversed loop: bulges belong to the segment that follows
   block=vec![((0.0,-w),0.0),((q+w,-w),0.0),((q+w,q),0.0),((q,q),k),((0.0,0.0),0.0)]; } }
 let sp=r.of(&[0.0,0.0,0.3,PI/2.0,2.0]); rod=rot(&rod,sp); block=rot(&block,sp);
 let zs=r.of(&[((0.0,1.0),(0.0,1.0)),((0.0,1.0),(0.5,1.5)),((0.0,1.0),(0.0,0.5)),((0.0,1.0),(1.0,1.5)),((0.0,2.0),(0.5,1.0)),((0.5,1.0),(0.0,2.0)),((0.25,1.0),(0.0,1.0))]);
 let g=r.of(&[0.0,0.3,0.6,0.9,0.99,0.3,0.9,1.1]); let gd=r.k(8); let d=match gd{0=>(1.0,0.0,0.0),1=>(-1.0,0.0,0.0),2=>(0.0,1.0,0.0),3=>(0.0,-1.0,0.0),4=>(0.6,0.8,0.0),5=>(-0.6,0.48,0.64),6=>(0.0,0.0,1.0),_=>(-0.8,0.0,-0.6)}; let d=(d.0*f64::cos(sp)-d.1*f64::sin(sp),d.0*f64::sin(sp)+d.1*f64::cos(sp),d.2);
 let pose=r.k(4); let cut=kind==4; // ellipse rim: rod cut aslant through the origin's level
 let tag=format!("{seed} {rname}{} rad{rad} side{side} n{} short{short} h{hh} block{bi} sp{sp:.2} z{zs:?} gap{g} dir{gd} pose{pose}",if cut{"-aslant"}else{""},rod.len());
 let r_=(||->Option<(B,B,f64)>{
  let two=std::env::var_os("TURNED").is_some(); let (z0,z1)=zs.0;
  let mut a=if two { let q=r.k(6); let w=rad*0.5; let p:Vec<P2>=match q{0=>vec![(0.0,z0),(rad,z0),(rad,z1),(0.0,z1)],1=>vec![(w,z0),(rad,z0),(rad,z1),(w,z1)],2=>vec![(0.0,z0),(w,z0),(rad,z1),(0.0,z1)],3=>vec![(0.0,z0),(w,z0),(w,(z0+z1)/2.0),(rad,(z0+z1)/2.0),(rad,z1),(0.0,z1)],4=>vec![(rad,z0),(rad+0.4,z0),(rad+0.4,z1),(rad,z1)],_=>vec![(0.0,z0),(rad,z0),(w,z1),(0.0,z1)]};
    let cc=(c.0*sp.cos()-c.1*sp.sin(),c.0*sp.sin()+c.1*sp.cos()); let base=if r.k(4)==0{r.of(&[0.0,1.0,2.5])}else{base+sp}; // seam (its sign by the turn's sense: both tried)
    turned_z(&p,cc,if r.k(2)==0{base}else{-base})? } else { arcs(&rod,zs.0)? }; let b=arcs(&block,zs.1)?;
  let mut com=common(&area(&rod),&area(&block))*((zs.0.1.min(zs.1.1)-zs.0.0.max(zs.1.0)).max(0.0));
  if two{com=f64::NAN;}
  if cut { // take what is above a plane that holds the tangent at the origin and slopes along x (in the turned frame)
    let w=6.0; let h=zs.1.1; let sl=r.of(&[0.5,1.0,-0.7]); let pts=[(-w,h-sl*w),(w,h+sl*w),(w,h+9.0+w),(-w,h+9.0+w)]; let t=along_y(&pts,(-w,w),sp)?; a=run(Subtract,&a,&t).ok()?.body; com=f64::NAN; }
  let gv=Vec3::new(d.0*g*e,d.1*g*e,d.2*g*e); let mut a=if g>0.0{moved(&a,Vec3::new(0.0,0.0,1.0),0.0,gv)?}else{a};
  let mut b=b; if pose>0{ let(ax,an,by)=[(Vec3::new(0.0,0.0,1.0),0.0,Vec3::new(0.1,0.2,0.3)),(Vec3::new(1.0,2.0,-0.5),0.7,Vec3::new(0.3,-0.2,0.1)),(Vec3::new(1.0,2.0,-0.5),0.7,Vec3::new(60.0,-30.0,7.0))][pose-1]; a=moved(&a,ax,an,by)?; b=moved(&b,ax,an,by)?; }
  Some((a,b,com)) })();
 let Some((a,b,com))=r_ else{return format!("{tag} | SKIP\n")};
 let (va,vb)=(vol(&a),vol(&b)); let ops:[(&str,BooleanOp,&B,&B);6]=[("a-b",Subtract,&a,&b),("b-a",Subtract,&b,&a),("a&b",Intersect,&a,&b),("b&a",Intersect,&b,&a),("a|b",Union,&a,&b),("b|a",Union,&b,&a)];
 let mut nv=vec![]; let rs:Vec<_>=ops.iter().map(|o|{ let br=geom_core::k_stats::Bracket::open(); let r=run(o.1,o.2,o.3); let l=br.finish(); nv.push(format!("rec{}/{}",l.verdicts.len(),l.escalations.len())); r}).collect();
 let v:Vec<Option<f64>>=rs.iter().map(|x|match x{Ok(x)=>Some(vol(&x.body)),Err(e) if e=="EMPTY"=>Some(0.0),_=>None}).collect();
 let i=if com.is_nan(){v[2].or(v[3]).unwrap_or(f64::NAN)}else{com}; let want=[va-i,vb-i,i,i,va+vb-i,va+vb-i]; let small=if com.is_nan(){1e-6}else{3e-3*(va+vb)};
 for k in 0..6{ let s=match &rs[k]{ Err(e)=>format!("ERR {e}"), Ok(x)=>{ let vv=v[k].unwrap(); let c=census(x); let g3=topo::validate_geometric(&x.body,tol()).is_ok(); let h=homes(x);
    // a second operation: a block across the corner, both ways
    let ctr=geo(ops[k].2).v.values().next().copied().unwrap(); let t=poly(&[(-0.13,-0.17),(0.21,-0.17),(0.21,0.19),(-0.13,0.19)],(-0.11,0.23)).and_then(|t|moved(&t,Vec3::new(1.0,0.3,0.2),0.4,Vec3::new(ctr[0]+0.05,ctr[1]+0.03,ctr[2]-0.02)));
    let two=t.map_or("t?".into(),|t|{ let [p,q]=[run(Subtract,&x.body,&t),run(Intersect,&x.body,&t)].map(|r|match r{Ok(r)=>Ok(vol(&r.body)),Err(e) if e=="EMPTY"=>Ok(0.0),Err(e)=>Err(e)}); match(p,q){(Ok(p),Ok(q))=>if (p+q-vv).abs()<1e-6{"2ok".into()}else{format!("2BAD {}",p+q-vv)},(p,q)=>format!("2ERR {}",p.err().or(q.err()).unwrap().chars().take(60).collect::<String>())} });
    format!("BODY s{} f{} e{} v{} V{vv:.7}{} {} {} {} {two}",x.body.solids().count(),x.body.faces().count(),x.body.edges().count(),x.body.vertices().count(),if (vv-want[k]).abs()>small{format!(" VOLBAD want {:.7}",want[k])}else{String::new()},if g3{"g ok"}else{"g REFUSES"},if c.contains("ok"){"3' ok".into()}else{c.chars().take(120).collect::<String>()},if h.is_empty(){""}else{"HOMES"}) } };
  out+=&format!("{tag} | {} {s} {}\n",ops[k].0,if std::env::var_os("REC").is_some(){nv[k].as_str()}else{""}); }
 out }
/// A prism along y (in the frame turned by sp about z) of (x,z) points.
fn along_y(p:&[P2],y:P2,sp:f64)->Option<B>{ let q:Vec<P2>=p.iter().map(|&(x,z)|(-x,z)).collect(); let mut q=q; q.reverse(); let b=along_x(&q,y)?; let _=Point3::new(0.0,0.0,0.0); moved(&b,Vec3::new(0.0,0.0,1.0),PI/2.0+sp,Vec3::new(0.0,0.0,0.0)) }
