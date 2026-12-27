#![allow(clippy::all, missing_docs)]
//! The row's "a ring and a groove beside it", and holes beside a groove, in every turn.
use rvlab::*; use topo::BooleanOp::*;
fn main(){ std::panic::set_hook(Box::new(|_|{})); std::thread::Builder::new().stack_size(1<<30).spawn(||{ let mut out=String::new(); let up=(-1.0,3.0); let bx=|x:P2,y:P2,z:P2|poly(&[(x.0,y.0),(x.1,y.0),(x.1,y.1),(x.0,y.1)],z).unwrap(); let p=bx((0.0,4.0),(0.0,4.0),(0.0,1.0));
  let t=both(&vring((2.0,2.0),0.5,0.0).unwrap(),&groove((-1.0,0.5),(5.0,0.5),0.2,1.0).unwrap()).unwrap(); turns("ring+groove beside",Subtract,&p,&t,99,Some(3),&mut out);
  for (n,hs) in [("below",vec![1.0]),("above",vec![3.0]),("each side",vec![1.0,3.0])]{ let b=hs.iter().fold(p.clone(),|b,&y|run(Subtract,&b,&bx((1.0,1.2),(y,y+0.2),up)).unwrap().body); turns(&format!("hole {n} a groove"),Subtract,&b,&groove((-1.0,2.0),(5.0,2.0),0.2,1.0).unwrap(),99,Some(2),&mut out); }
  // both ends of a line on one hole; a line from a hole to the outline; two lines on one hole
  let b=run(Subtract,&p,&bx((1.0,3.0),(1.0,3.0),up)).unwrap().body; let notch=run(Union,&b,&bx((1.8,2.2),(0.9,1.8),(0.0,1.0))).map(|x|x.body);
  if let Ok(b)=&notch{ // groove along y=1.4 runs through the tongue, from the hole to the hole
    turns("a line across a hole's tongue",Subtract,b,&groove((1.5,1.4),(2.5,1.4),0.1,1.0).unwrap(),99,Some(2),&mut out);
    let h=run(Subtract,b,&bx((1.95,2.05),(1.55,1.65),up)).unwrap().body; turns("the same, a hole in the tongue's end",Subtract,&h,&groove((1.5,1.4),(2.5,1.4),0.1,1.0).unwrap(),99,Some(2),&mut out);
    let h=run(Subtract,b,&bx((1.95,2.05),(1.1,1.2),up)).unwrap().body; turns("the same, a hole in its root",Subtract,&h,&groove((1.5,1.4),(2.5,1.4),0.1,1.0).unwrap(),99,Some(2),&mut out);
    let t=both(&groove((1.5,1.3),(2.5,1.3),0.05,1.0).unwrap(),&groove((1.5,1.6),(2.5,1.6),0.05,1.0).unwrap()).unwrap(); turns("two lines across it",Subtract,b,&t,99,Some(3),&mut out);
  } else {out+="no tongue\\n";}
  turns("a line from the hole out",Subtract,&b,&groove((2.9,2.0),(5.0,2.0),0.1,1.0).unwrap(),99,Some(1),&mut out);
  turns("a line through a hole, side to side",Subtract,&b,&groove((-1.0,2.0),(5.0,2.0),0.1,1.0).unwrap(),99,Some(2),&mut out);
  let c=run(Subtract,&b,&bx((0.4,0.5),(0.4,0.5),up)).unwrap().body; let c=run(Subtract,&c,&bx((0.4,0.5),(3.4,3.5),up)).unwrap().body; turns("the same, a hole each side",Subtract,&c,&groove((-1.0,2.0),(5.0,2.0),0.1,1.0).unwrap(),99,Some(2),&mut out);
  let c2=run(Subtract,&p,&round((2.0,2.0),0.8,up).unwrap()).unwrap().body; let c2=run(Subtract,&c2,&bx((0.4,0.5),(0.4,0.5),up)).unwrap().body; turns("round hole, a line through it",Subtract,&c2,&groove((-1.0,2.0),(5.0,2.0),0.1,1.0).unwrap(),99,Some(2),&mut out);
  print!("{out}");
 }).unwrap().join().unwrap(); }
