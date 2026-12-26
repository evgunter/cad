use facenames_lab::*; use topo::*; use std::sync::Mutex;
fn main(){
  let a:Vec<u64>=std::env::args().skip(1).map(|s|s.parse().unwrap()).collect(); let (nw,from,to)=(a[0] as usize,a[1],a[2]);
  let tot=Mutex::new((Tally::default(),std::collections::BTreeMap::<String,usize>::new()));
  let next=std::sync::atomic::AtomicU64::new(from);
  std::thread::scope(|s|{ for _ in 0..4 { std::thread::Builder::new().stack_size(64<<20).spawn_scoped(s,||loop{
    let seed=next.fetch_add(1,std::sync::atomic::Ordering::Relaxed); if seed>=to{break}
    let mut r=Rng(seed); let mut ws=vec![]; let mut desc=vec![];
    for _ in 0..nw { let a=45.0*r.k(8) as f64; let b=a+r.of(&[45.0,45.0,90.0]); let(q1,q2)=(r.of(&[0.5,0.625,0.75,0.875,1.0]),r.of(&[0.5,0.625,0.75,0.875,1.0])); let x0=0.25*r.k(8) as f64; let x1=x0+0.25*(1+r.k(7)) as f64;
      let p=|d:f64,q:f64|{let e=d.to_radians();(2.0+q*(e.cos()*1e6).round()/1e6,1.0+q*(e.sin()*1e6).round()/1e6)};
      desc.push(format!("{a}-{b} q{q1},{q2} x{x0}-{x1}")); ws.push((vec![(2.0,1.0),p(a,q1),p(b,q2)],(x0,x1))); }
    let mut tl=Tally::default(); let mut lines=vec![]; let mut errs=vec![];
    (||{ let bs:Option<Vec<_>>=ws.iter().map(|(p,x)|try_bar(p,*x)).collect(); let bs=bs?;
      let slab=try_bar(&[(-1.,-0.5),(5.,-0.5),(5.,1.),(-1.,1.)],(-1.,5.))?;
      let mut acc=bs[0].clone(); 
      for w in &bs[1..]{ match union(&acc,w,t()){Ok(BooleanResult::Body(b))=>acc=b.body,Ok(_)=>return None,Err(e)=>{errs.push(format!("union {}",&format!("{e:?}").chars().take(60).collect::<String>()));return None}} }
      for (nm,op,x,y) in [("l^s",BooleanOp::Intersect,&acc,&slab),("s^l",BooleanOp::Intersect,&slab,&acc),("l-s",BooleanOp::Subtract,&acc,&slab),("s-l",BooleanOp::Subtract,&slab,&acc),("l+s",BooleanOp::Union,&acc,&slab),("s+l",BooleanOp::Union,&slab,&acc)]{
        tl.ops+=1;
        let res=match op{BooleanOp::Intersect=>intersect(x,y,t()),BooleanOp::Subtract=>subtract(x,y,t()),_=>union(x,y,t())};
        match res{ Ok(BooleanResult::Body(b))=>{ let l=b.naming.discards.iter().filter(|d|matches!(d.region,RegionCell::Line(_))).count(); if l>0{tl.parted+=1} if !b.naming.merge_groups.is_empty(){tl.merged+=1} if l>0&&!b.naming.merge_groups.is_empty(){tl.merged_parted_pieces+=1}
            for d in check(op,[x,y],&b,seed,&mut tl){ lines.push(format!("{nw}/{seed} {nm} {} {} held-op {} {} share {:.2} lines={l} merged={}",if d.wrong{"WRONG"}else{"LEFTOUT"},span(&b.body,d.face),d.place,span([x,y][d.place],d.m),d.share,d.merged)); } }
          Ok(_)=>{}, Err(e)=>{tl.refused+=1;errs.push(format!("{nm} {}",format!("{e:?}").chars().take(60).collect::<String>()))} } }
      Some(()) })();
    let mut g=tot.lock().unwrap(); for l in &lines{println!("{l}")} if !lines.is_empty(){println!("    {}",desc.join(" | "))}
    let T=&mut g.0; T.ops+=tl.ops;T.refused+=tl.refused;T.faces+=tl.faces;T.merged+=tl.merged;T.parted+=tl.parted;T.merged_parted_pieces+=tl.merged_parted_pieces;T.held_refused+=tl.held_refused;T.wrong+=tl.wrong;T.left+=tl.left;T.badops+=tl.badops;
    for e in errs{*g.1.entry(e).or_default()+=1}
  }).unwrap(); }});
  let g=tot.lock().unwrap(); eprintln!("{:?}",g.0); let mut v:Vec<_>=g.1.iter().collect(); v.sort_by_key(|x|std::cmp::Reverse(x.1)); for (e,n) in v.iter().take(12){eprintln!("{n} {e}")}
}
