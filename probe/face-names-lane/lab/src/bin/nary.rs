use facenames_lab::*; use topo::*;
fn main(){
  for apex in [1.0,0.8]{ println!("---- apex {apex}"); let part=try_bar(&[(0.,0.),(1.5,0.),(2.,apex),(2.5,0.),(5.,0.),(5.,1.),(4.,1.),(4.,1.5),(0.,1.5)],(0.,2.)).unwrap();
  let bx=try_bar(&[(0.,1.),(4.,1.),(4.,2.),(0.,2.)],(-1.,3.)).unwrap();
  let wide=try_bar(&[(-1.,1.),(6.,1.),(6.,2.),(-1.,2.)],(-1.,3.)).unwrap();
  for (nm,b1) in [("exact",&bx),("wide",&wide)]{ for (y0,y1) in [(0.5,1.5),(2.5,3.5),(1.0,3.0),(3.5,4.5),(4.2,4.8),(-1.,5.5)]{
    let b2=try_bar(&[(y0,1.),(y1,1.),(y1,1.8),(y0,1.8)],(0.5,1.5)).unwrap();
    for (w,ms) in [("box,b2",[&part,b1,&b2]),("b2,box",[&part,&b2,b1])]{
      let m:Vec<NaryMember<f64>>=ms.iter().enumerate().map(|(i,b)|NaryMember{body:*b,rank:i as u32}).collect();
      let pr=subtract(ms[0],ms[1],t()).ok().and_then(|r|match r{BooleanResult::Body(b)=>Some(subtract(&b.body,ms[2],t()).is_ok()),_=>None}); let r=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||nary_boolean(NaryOp::Subtract,&m,SweepStrategy::Realized,t())));
      let Ok(r)=r else{println!("{nm} {y0}..{y1} [{w}] PANIC");continue};
      print!("{nm} {y0}..{y1} [{w}] pair-by-pair builds {pr:?}: "); match &r.end{NaryEnd::Built=>{},e=>{println!("{}",format!("{e:?}").chars().take(230).collect::<String>());continue}}
      let s=r.steps.last().unwrap(); let b=&s.body.body; println!("built faces {}",b.faces().count());
      for (f,h) in s.holdings.faces(){let fl=flat(b,f); if (fl.n[2]-1.).abs()>1e-9||(fl.o-1.).abs()>1e-9{continue}
        let mut rng=Rng(1); let pts=sample(&fl,400,&mut rng);
        let truth:Vec<String>=ms.iter().enumerate().flat_map(|(i,b)|b.faces().map(move|(k,_)|(i,k,flat(b,k)))).filter(|(_,_,m)|m.n[2].abs()>0.99&&(m.o*m.n[2]-1.).abs()<1e-9&&pts.iter().any(|p|inside(m,*p))).filter(|(i,_,m)|(m.n[2]>0.)==(*i==0)).map(|(i,k,_)|format!("{i}:{k:?}")).collect();
        let got:Vec<String>=match h{Held::Faces(s)=>s.iter().map(|(i,k)|format!("{i}:{k:?}")).collect(),Held::Refused(e)=>vec![format!("REFUSED {e:?}")]};
        if truth!=got{println!("     {} holds {got:?} truth {truth:?}",span(b,f))} }
    } }} }
}
