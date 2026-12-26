use facenames_lab::*; use topo::*;
fn go(w:&str,op:BooleanOp,x:&Body<f64>,y:&Body<f64>,r:Result<BooleanResult<f64>,BooleanError>){
  let b=match r{Ok(BooleanResult::Body(b))=>b,Ok(_)=>{println!("{w}: empty");return},Err(e)=>{println!("{w}: REFUSED {}",format!("{e:?}").chars().take(200).collect::<String>());return}};
  let mut tl=Tally::default(); let bad=check(op,[x,y],&b,7,&mut tl); let n=&b.naming;
  println!("== {w}: solids {} faces {} {}",b.body.solids().count(),b.body.faces().count(),if bad.is_empty(){"right"}else{"MISNAMED"});
  let de=FaceDescent::of(n);
  println!("   merge {:?} graft {:?} fragA {:?} fragB {:?}",n.merge_groups,n.graft_faces,n.face_fragments_a.rows(),n.face_fragments_b.rows());
  println!("   subst {:?} lines {:?}",n.substituted.iter().map(|s|(s.operand,s.face,s.by)).collect::<Vec<_>>(),n.discards.iter().filter(|d|matches!(d.region,RegionCell::Line(_))).map(|d|(d.operand,d.face,d.region)).collect::<Vec<_>>());
  for (f,h) in b.holdings.faces(){ let fl=flat(&b.body,f); if fl.n[2].abs()<0.99||(fl.o.abs()-1.0).abs()>1e-9{continue}
    println!("   {} root {:?}",span(&b.body,f),de.held(f));
    match h{Held::Faces(s)=>for m in s{println!("        {} {} {}",["A","B"][m.0],span([x,y][m.0],m.1),bad.iter().filter(|d|d.face==f&&(d.place,d.m)==*m).map(|_|"<== WRONG").collect::<String>())},Held::Refused(e)=>println!("        REFUSED {e:?}")}
    for d in bad.iter().filter(|d|d.face==f&&!d.wrong){println!("        LEFT OUT {} {} share {}",d.place,span([x,y][d.place],d.m),d.share)}
  }
}
fn main(){
  let x=(0.,2.);
  let right=[(0.,0.),(1.5,0.),(2.,1.),(2.5,0.),(5.,0.),(5.,1.),(4.,1.),(4.,1.5),(0.,1.5)];
  let left:Vec<(f64,f64)>=right.iter().rev().map(|&(y,z)|(5.-y,z)).collect();
  let both=[(-1.,0.),(1.5,0.),(2.,1.),(2.5,0.),(5.,0.),(5.,1.),(4.,1.),(4.,1.5),(0.,1.5),(0.,1.),(-1.,1.)];
  let cut=try_bar(&[(-2.,1.),(6.,1.),(6.,2.),(-2.,2.)],(-1.,3.)).unwrap();
  let slab=try_bar(&[(-2.,-1.),(6.,-1.),(6.,1.),(-2.,1.)],(-1.,3.)).unwrap();
  let exact=try_bar(&[(0.,1.),(4.,1.),(4.,2.),(0.,2.)],(-1.,3.)).unwrap();
  for (w,p) in [("right",&right[..]),("left",&left[..]),("both",&both[..])]{
    for rot in 0..p.len(){ let mut q=p.to_vec(); q.rotate_left(rot); let a=try_bar(&q,x).unwrap();
     if rot==0{ go(&format!("{w}/{rot} - box"),BooleanOp::Subtract,&a,&cut,subtract(&a,&cut,t())); 
       go(&format!("{w}/{rot} ^ slab"),BooleanOp::Intersect,&a,&slab,intersect(&a,&slab,t())); go(&format!("{w}/{rot} slab ^"),BooleanOp::Intersect,&slab,&a,intersect(&slab,&a,t()));
       if w=="right"{go(&format!("{w}/{rot} - exact"),BooleanOp::Subtract,&a,&exact,subtract(&a,&exact,t()));}
     } else { let mut tl=Tally::default(); let mut s=String::new(); for (o,l,r) in [(BooleanOp::Subtract,&a,&cut),(BooleanOp::Intersect,&a,&slab),(BooleanOp::Intersect,&slab,&a)]{ let r2=match o{BooleanOp::Subtract=>subtract(l,r,t()),_=>intersect(l,r,t())}; s+=&match r2{Ok(BooleanResult::Body(b))=>format!(" bad{}",check(o,[l,r],&b,7,&mut tl).len()),_=>" ref".into()}; } println!("{w}/{rot}:{s}"); }
    } }
}
