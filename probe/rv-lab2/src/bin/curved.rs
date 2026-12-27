#![allow(clippy::all, missing_docs)]
//! Rims that part a disc or a band off a curved face that has holes, and the same about ellipses.
use rvlab::*; use topo::BooleanOp::*; use geom_core::{Vec3,Point3}; use core::f64::consts::{PI,FRAC_PI_2,SQRT_2};
fn main(){ let max:usize=std::env::args().nth(1).map_or(8,|s|s.parse().unwrap()); std::panic::set_hook(Box::new(|_|{})); std::thread::Builder::new().stack_size(1<<30).spawn(move||{ let only=std::env::args().nth(2).unwrap_or("abcd".into()); let mut out=String::new(); let o=Vec3::new(0.0,0.0,0.0); let (ex,ey,ez)=(Vec3::new(1.0,0.0,0.0),Vec3::new(0.0,1.0,0.0),Vec3::new(0.0,0.0,1.0));
 let drill=|tilt:f64,az:f64,r:f64,from:f64,sq:bool|->Option<B>{ let b=if sq{poly(&[(-r,-r),(r,-r),(r,r),(-r,r)],(from,4.0))?}else{round((0.0,0.0),r,(from,4.0))?}; let b=moved(&b,ex,-FRAC_PI_2,o)?; let b=moved(&b,ez,-tilt,o)?; moved(&b,ey,az,o) };
 // a ball and keels whose tip runs round a circle on it, bored within the circle, beside it and both
 let apex=(SQRT_2*0.4f64.sin(),SQRT_2*0.4f64.cos()); let keel=turned_y(&[(apex,0.0),((0.45,1.15),0.0),((0.7,1.05),0.0)]).unwrap();
 let poled=fin(sweep::test_support::ball_poled_z(SQRT_2,o,tol())).unwrap(); let spun=turned_y(&[((0.0,-SQRT_2),1.0),((0.0,SQRT_2),0.0)]).unwrap();
 for (bn,ball) in [("poled",&poled),("spun",&spun)]{ if !only.contains('a'){continue;} for (hn,hs) in [("none",vec![]),("in",vec![(0.05,0.3,0.1)]),("beside",vec![(1.1,0.7,0.12)]),("far",vec![(2.6,0.7,0.12)]),("both",vec![(0.05,0.3,0.1),(1.1,0.7,0.12)]),("two beside",vec![(1.0,2.0,0.1),(1.6,-0.9,0.12)])]{ for sq in [false,true]{ for depth in [0.6,-4.0]{ if hn=="none"&&(sq||depth<0.0){continue;}
   let mut b=ball.clone(); let mut ok=true; for &(t,a,r) in &hs{ match drill(t,a,r,depth,sq).ok_or("drill".to_owned()).and_then(|d|run(Subtract,&b,&d)){Ok(x)=>b=x.body,Err(e)=>{ok=false;println!("ball {bn} {hn} {sq} {depth} bore ERR {}",&e[..e.len().min(80)]);}} } if !ok{continue;}
   for (kn,ax,an) in [("0",ex,0.0),("x.3",ex,0.3),("z1",ez,1.0),("x1.2",ex,1.2)]{ let k=moved(&keel,ax,an,o).unwrap(); turns(&format!("ball {bn} {hn} sq{sq} d{depth} keel {kn}"),Subtract,&b,&k,max,Some(1),&mut out); print!("{out}"); out.clear(); }
 }}}}
 print!("{out}"); out.clear();
 // tube, bored through its wall, less a keel round the bore and round the outside
 let tube=turned_y(&[((1.0,0.0),0.0),((2.0,0.0),0.0),((2.0,1.0),0.0),((1.0,1.0),0.0)]).unwrap(); let cone=turned_y(&[((1.0,0.0),0.0),((2.0,0.0),0.0),((1.6,1.0),0.0),((0.7,1.0),0.0)]).unwrap();
 let torus=turned_y(&[((2.0,0.0),1.0),((4.0,0.0),1.0)]).unwrap();
 let side=|y:f64,az:f64,r:f64,sq:bool|->Option<B>{ let b=if sq{poly(&[(-r,-r),(r,-r),(r,r),(-r,r)],(0.0,5.0))?}else{round((0.0,0.0),r,(0.0,5.0))?}; moved(&moved(&b,ey,az,o)?,ex,0.0,Vec3::new(0.0,y,0.0)) };
 let in_=|r:f64,y:f64|turned_y(&[((r,y),0.0),((r+0.2,y+0.1),0.0),((r+0.2,y-0.1),0.0)]).unwrap(); let out_=|r:f64,y:f64|turned_y(&[((r,y),0.0),((r-0.2,y-0.1),0.0),((r-0.2,y+0.1),0.0)]).unwrap();
 let ks:Vec<(&str,&B,Vec<(&str,B)>)>=vec![("tube",&tube,vec![("bore",in_(1.0,0.5)),("wall",out_(2.0,0.5))]),("cone",&cone,vec![("bore",in_(0.85,0.5)),("wall",out_(1.8,0.5))]),("torus",&torus,vec![("top",turned_y(&[((3.0,1.0),0.0),((2.8,0.6),0.0),((3.2,0.6),0.0)]).unwrap())])];
 for (n,b,ks) in &ks{ if !only.contains('b'){continue;} for (hn,hs) in [("none",vec![]),("above",vec![(0.8,0.6)]),("below",vec![(0.2,0.6)]),("both",vec![(0.8,0.6),(0.2,2.5)]),("above seam",vec![(0.8,FRAC_PI_2)]),("two above",vec![(0.8,0.6),(0.8,3.0)])]{ for sq in [false,true]{ if hn=="none"&&sq{continue;} let mut b=(*b).clone(); let mut ok=true; for &(y,a) in &hs{ match side(if *n=="torus"{y-0.5}else{y},a,0.07,sq).ok_or("side".to_owned()).and_then(|d|run(Subtract,&b,&d)){Ok(x)=>b=x.body,Err(e)=>{ok=false;println!("{n} {hn} {sq} bore ERR {}",&e[..e.len().min(80)]);}} } if !ok{continue;}
   for (kn,k) in ks{ for s in [0.0,0.4]{ let k=moved(k,ey,s,o).unwrap(); turns(&format!("{n} {hn} sq{sq} {kn} seam{s}"),Subtract,&b,&k,max,None,&mut out); print!("{out}"); out.clear(); } }
   if *n!="torus"{ // a keel along a ruling, end to end
     let rul=|x:f64,az:f64|{ let b=poly(&[(x,0.0),(x+0.2,-0.1),(x+0.2,0.1)],(-1.0,2.0)).unwrap(); let b=moved(&b,ex,-FRAC_PI_2,o).unwrap(); moved(&b,ey,az,o).unwrap() }; if *n=="tube"{ for az in [0.3,1.9]{ turns(&format!("{n} {hn} sq{sq} ruling {az}"),Subtract,&b,&rul(1.0,az),max,None,&mut out); print!("{out}"); out.clear(); } } }
 }} print!("{out}"); out.clear(); }
 let _=(PI,Point3::new(0.0,0.0,0.0));
 // an ellipse: a cylinder leaning through a circle's place, less a cone that holds the same ellipse
 for lean in [0.2f64,0.35]{ if !only.contains('c'){continue;} // the cone: half angle al, axis leaning by be, its ellipse in z = 1
   let (al,be)=(0.5f64,lean); let h=1.5; // tip at height 1 - h on the axis x = 0
   let (x1,x2)=(h*(be-al).tan(),h*(be+al).tan()); let a=(x2-x1)/2.0; let cx=(x1+x2)/2.0; // semi-axis along the lean
   // the other: from (x - h tan be)... the cone |p × u| = |p·u| tan al at x = cx
   let f=|y:f64|{ let p=[cx,y,h]; let u=[be.sin(),0.0,be.cos()]; let d=p[0]*u[0]+p[2]*u[2]; let l2=p[0]*p[0]+p[1]*p[1]+p[2]*p[2]; l2-d*d-(d*al.tan()).powi(2) }; let (mut lo,mut hi)=(0.0,5.0); for _ in 0..200{let m=(lo+hi)/2.0; if f(m)<0.0{lo=m}else{hi=m}} let b=lo; let th=(b/a).acos(); println!("ellipse {a} {b} lean {th}");
   let cone=turned_y(&[((0.0,0.0),0.0),((4.0*al.tan(),4.0),0.0),((0.0,4.0),0.0)]); let cone=cone.and_then(|c|moved(&c,ex,FRAC_PI_2,o)).and_then(|c|moved(&c,ey,be,Vec3::new(-cx+2.0,2.0,1.0-h)));
   for sgn in [1.0,-1.0]{ let cyl=round((0.0,0.0),b,(-6.0,6.0)).and_then(|c|moved(&c,ey,sgn*th,Vec3::new(2.0,2.0,1.0))); let (Some(cone),Some(cyl))=(&cone,&cyl) else{println!("ellipse {lean} no tool");continue};
     let slab=poly(&[(-9.0,-9.0),(9.0,-9.0),(9.0,9.0),(-9.0,9.0)],(-0.5,1.0)).unwrap(); let t=run(Intersect,cyl,&slab).and_then(|c|run(Subtract,&c.body,cone)); match t{Err(e)=>println!("ellipse {lean} {sgn} tool ERR {}",&e[..e.len().min(150)]),Ok(t)=>{ println!("ellipse {lean} {sgn} tool {}",state(&t));
       for (hn,hs) in [("none",vec![]),("in",vec![(2.0,2.0)]),("out",vec![(3.6,3.6)]),("both",vec![(2.0,2.0),(3.6,3.6)])]{ let mut p=poly(&[(0.0,0.0),(4.0,0.0),(4.0,4.0),(0.0,4.0)],(0.0,1.0)).unwrap(); for h in hs{ p=run(Subtract,&p,&poly(&[(h.0-0.1,h.1-0.1),(h.0+0.1,h.1-0.1),(h.0+0.1,h.1+0.1),(h.0-0.1,h.1+0.1)],(-1.0,3.0)).unwrap()).unwrap().body; } turns(&format!("ellipse {lean} {sgn} {hn}"),Subtract,&p,&t.body,max,Some(2),&mut out); } }} print!("{out}"); out.clear(); } }
}).unwrap().join().unwrap(); }
