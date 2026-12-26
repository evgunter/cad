// fam <wlong|chain|steps> <from> <to> [show]
use facenames_lab::*; use topo::*; use std::sync::Mutex; use std::collections::{BTreeMap,BTreeSet};
struct R(u64);
impl R{fn n(&mut self)->u64{self.0=self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);let mut z=self.0;z=(z^(z>>30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);z=(z^(z>>27)).wrapping_mul(0x94d0_49bb_1331_11eb);z^(z>>31)}
fn k(&mut self,n:usize)->usize{(self.n()%n as u64) as usize} fn u(&mut self,a:f64,b:f64)->f64{a+(b-a)*(self.n()>>11) as f64/(1u64<<53) as f64} fn of<T:Copy>(&mut self,x:&[T])->T{x[self.k(x.len())]}}
type B=AtRestBody<f64>;
fn run(o:BooleanOp,a:&B,b:&B)->Result<BooleanResult<f64>,BooleanError>{match o{BooleanOp::Union=>union(a,b,t()),BooleanOp::Intersect=>intersect(a,b,t()),BooleanOp::Subtract=>subtract(a,b,t())}}
#[derive(Default,Clone,Debug)] struct C{ops:usize,refused:usize,faces:usize,parted:usize,merged:usize,mp_ops:usize,mp_lines:usize,on_border:usize,inside:usize,mixed:usize,pieces:usize,one_root_groups:usize,straddle:usize,straddle_apart:usize,remerged:usize,wrong_faces:usize,left_faces:usize,bad_ops:usize,bad_not_mp:usize,line_rows_wrong:usize,held_refused:usize}
struct Ctx<'a>{c:&'a mut C,out:&'a mut Vec<String>,show:bool}
fn go(o:BooleanOp,a:&B,b:&B,tag:&str,x:&mut Ctx)->Option<B>{
  x.c.ops+=1;
  let r=match std::panic::catch_unwind(std::panic::AssertUnwindSafe(||run(o,a,b))){Ok(Ok(BooleanResult::Body(r)))=>r,Ok(Ok(_))=>return None,Ok(Err(e))=>{x.c.refused+=1; if std::env::var_os("KINDS").is_some(){x.out.push(format!("KIND {o:?} {} @{tag}",format!("{e:?}").chars().take(110).collect::<String>()))} return None},_=>{x.c.refused+=1;x.out.push(format!("PANIC {tag}"));return None}};
  let ops:[&Body<f64>;2]=[a,b]; let n=&r.naming;
  let mut tl=Tally::default(); let bad=check(o,ops,&r,tag.len() as u64*31+x.c.ops as u64,&mut tl);
  x.c.faces+=tl.faces; x.c.held_refused+=tl.held_refused;
  let graft:BTreeMap<_,_>=n.graft_faces.iter().rev().copied().collect();
  let groups:BTreeMap<FaceKey,&Vec<FaceKey>>=n.merge_groups.iter().map(|(k,v)|(*k,v)).collect();
  if !groups.is_empty(){x.c.merged+=1}
  let lines:Vec<_>=n.discards.iter().enumerate().filter(|(_,d)|matches!(d.region,RegionCell::Line(_))).collect();
  if !lines.is_empty(){x.c.parted+=1}
  let de=FaceDescent::of(n);
  let mut mp=BTreeSet::new();
  for (i,d) in &lines{
    let res=match d.operand{Operand::A=>d.face,Operand::B=>graft.get(&d.face).copied().unwrap_or(d.face)};
    let lr=r.lost.of(d); let RegionCell::Line(e)=d.region else{unreachable!()}; let lb=lr.body(); let (v0,v1)=lb.edge_vertices(e).unwrap();
    let pt=|v|{let p=lb.get_point(lb.get_vertex(v).unwrap().point).unwrap();[p.x,p.y,p.z]}; let (p,q)=(pt(v0),pt(v1)); let dv=sub(q,p);
    // operand faces the line touches, coplanar with the face the row names
    let root=de_root(&de,d.operand,d.face,n); let rf=flat(ops[root.0],root.1);
    let near=|s:f64,side:f64|{let l=dot(dv,dv).sqrt(); let c=[rf.n[1]*dv[2]-rf.n[2]*dv[1],rf.n[2]*dv[0]-rf.n[0]*dv[2],rf.n[0]*dv[1]-rf.n[1]*dv[0]]; let mut m=[0.0;3]; for k in 0..3{m[k]=p[k]+s*dv[k]+side*1e-5*c[k]/l} m};
    let holds=|pp:P3|->BTreeSet<(usize,FaceKey)>{ops.iter().enumerate().flat_map(|(w,b)|b.faces().map(move|(f,_)|(w,f))).filter(|&(w,f)|{let m=flat(ops[w],f);(dot(m.n,rf.n).abs()-1.0).abs()<1e-9&&(m.o*dot(m.n,rf.n).signum()-rf.o).abs()<1e-7&&inside(&m,pp)}).collect()};
    let (mut diff,mut same,mut hit)=(0,0,false);
    for k in 0..20{let s=(k as f64+0.37)/20.0; let(l,rr)=(holds(near(s,1.0)),holds(near(s,-1.0))); hit|=l.contains(&root)||rr.contains(&root); if l==rr{same+=1}else{diff+=1}}
    let hit=match r.holdings.lost(*i){Some(Held::Faces(s))=>{let near_any=|m:&(usize,FaceKey)|(0..20).any(|k|{let s=(k as f64+0.37)/20.0;holds(near(s,1.0)).contains(m)||holds(near(s,-1.0)).contains(m)}); s.iter().any(near_any)},_=>true}||{let _=hit;false};
    if !hit{x.c.line_rows_wrong+=1; if x.show{x.out.push(format!("{tag} LINE ROW {i} names a face the line does not touch: {} {}",root.0,span(ops[root.0],root.1)))}}
    if groups.contains_key(&res){ mp.insert(res); x.c.mp_lines+=1; if diff==0{x.c.inside+=1}else if same==0{x.c.on_border+=1}else{x.c.mixed+=1} }
  }
  if !mp.is_empty(){ x.c.mp_ops+=1;
    // every live face on the planes of the parted merged faces is one of the pieces, or a neighbour
    for k in &mp{ let inv:BTreeMap<_,_>=n.graft_faces.iter().map(|&(s,d)|(d,s)).collect(); let roots:BTreeSet<_>=core::iter::once(k).chain(groups[k].iter()).map(|&g|{let(o,c,_)=n.operand_of(&inv,g);de_root(&de,o,c,n)}).collect(); if roots.len()==1{x.c.one_root_groups+=1}
      let some=roots.iter().next().unwrap(); let pl=flat(ops[some.0],some.1);
      for (f,_) in r.body.faces(){let fl=flat(&r.body,f); if (dot(fl.n,pl.n).abs()-1.0).abs()>1e-9||(fl.o*dot(fl.n,pl.n).signum()-pl.o).abs()>1e-7{continue}
        let mut rng=Rng(7); let pts=sample(&fl,300,&mut rng); let cover:Vec<f64>=roots.iter().map(|&(w,m)|{let mf=flat(ops[w],m);pts.iter().filter(|p|inside(&mf,**p)).count() as f64/pts.len().max(1) as f64}).filter(|&s|s>0.01).collect();
        if cover.is_empty(){continue} x.c.pieces+=1; if cover.len()>1{x.c.straddle+=1; if cover.iter().filter(|&&s|s<0.99).count()>1||cover.iter().all(|&s|s<0.99){x.c.straddle_apart+=1}} } } }
  // a piece's row is the last of its key: a group that absorbed one was merged again
  let made:BTreeSet<FaceKey>=n.face_fragments_a.rows().iter().map(|r|r.0).chain(n.graft_faces.iter().map(|g|g.1)).collect(); let _=made;
  if std::env::var("DUMP").is_ok_and(|d|d==tag){ println!("{tag} {o:?} groups {:?}\n graft {:?}\n fragA {:?}\n fragB {:?}\n subst {:?}\n uncut {:?} lines {}",n.merge_groups,n.graft_faces,n.face_fragments_a.rows(),n.face_fragments_b.rows(),n.substituted,n.uncut,lines.len());
    for d in &bad{ println!(" BAD wrong={} {}: {:?}",d.wrong,span(&r.body,d.face),loops(&r.body,d.face)); println!("   op {} {} {:?}",d.place,span(ops[d.place],d.m),loops(ops[d.place],d.m)); println!("   all it holds: {:?}",r.holdings.of(d.face)); for (g,_) in r.body.faces(){ if r.holdings.of(g).and_then(|h|h.faces()).is_some_and(|h|h.contains(&(d.place,d.m))){println!("   also held by {}",span(&r.body,g))}} }
    for (f,h) in r.holdings.faces(){ if let Held::Refused(e)=h{println!(" REFUSED {} {e:?}",span(&r.body,f))} } }
  if x.show{for (f,h) in r.holdings.faces(){ if let Held::Refused(e)=h{x.out.push(format!("{tag} {o:?} HELD REFUSED {} {e:?}",span(&r.body,f)))} }}
  if !bad.is_empty(){x.c.bad_ops+=1; if mp.is_empty(){x.c.bad_not_mp+=1} for d in &bad{ if d.wrong{x.c.wrong_faces+=1}else{x.c.left_faces+=1}
     if x.show{x.out.push(format!("{tag} {o:?} mp={} {} {} operand {} {} share {:.2}",!mp.is_empty(),if d.wrong{"WRONG"}else{"LEFTOUT"},span(&r.body,d.face),d.place,span(ops[d.place],d.m),d.share))}}}
  Some(r.body)
}
trait I2{fn index2(self)->usize;} impl I2 for Operand{fn index2(self)->usize{match self{Operand::A=>0,Operand::B=>1}}}
fn de_root(_:&FaceDescent,o:Operand,f:FaceKey,n:&BooleanNaming)->(usize,FaceKey){match o{Operand::A=>(0,n.face_fragments_a.root(f)),Operand::B=>(1,n.face_fragments_b.root(f))}}
fn doc(fam:&str,seed:u64,x:&mut Ctx)->Option<()>{ let h=fam.bytes().fold(0xcbf2_9ce4_8422_2325u64,|h,c|(h^u64::from(c)).wrapping_mul(0x100_0000_01b3)); let mut r=R(seed.wrapping_mul(0x1234_5678_9abc_def1)^h);
 match fam{
  "wlong"=>{ let n=5+r.k(3); let mut ws=vec![]; for _ in 0..n{let a=45.0*r.k(8) as f64;let b=a+r.of(&[45.0,45.0,90.0]);let(q1,q2)=(r.u(0.25,0.85),r.u(0.25,0.85));let x0=0.5+r.k(12) as f64/8.0;ws.push((a,b,q1,q2,(x0,x0+0.125*(1+r.k(11)) as f64)));}
    let rots:Vec<usize>=(0..n).map(|_|r.k(3)).collect(); let mut acc:Option<B>=None;
    for (i,&(a,b,q1,q2,xx)) in ws.iter().enumerate(){let at=|d:f64,l:f64|{let t=d.to_radians();let s=|v:f64|if v.abs()<1e-12{0.0}else{v};(2.0+l*s(t.cos()),1.0+l*s(t.sin()))}; let mut tri=vec![(2.0,1.0),at(a,q1),at(b,q2)];tri.rotate_left(rots[i]%3);let w=try_bar(&tri,xx)?; acc=match acc{None=>Some(w),Some(a)=>go(BooleanOp::Union,&a,&w,&format!("wlong/{seed}+{i}"),x)};acc.as_ref()?;}
    let l=acc?; let mut s=vec![(-1.0,-0.5),(5.0,-0.5),(5.0,1.0),(-1.0,1.0)];s.rotate_left(rots[0]%4);let s=try_bar(&s,(-1.0,5.0))?;
    for o in [BooleanOp::Union,BooleanOp::Intersect,BooleanOp::Subtract]{go(o,&l,&s,&format!("wlong/{seed}ls"),x);go(o,&s,&l,&format!("wlong/{seed}sl"),x);} }
  "chain"=>{ let step=0.25;let mut a:Option<B>=None; for i in 0..12{ let mut iv=||{let a=r.k(6);let b=a+1+r.k(6-a);(a as f64*step,b as f64*step)};let(xx,y,z)=(iv(),iv(),iv()); let b=match r.k(3){0=>try_bar(&[(y.0,z.0),(y.1,z.0),(y.1,z.1)],xx),1=>try_bar(&[(y.0,z.0),(y.1,z.0),(y.0,z.1)],xx),_=>{topo::test_support::brick::<f64>(xx,y,z,t()).into_fin()}};let b=b?;let o=r.of(&[BooleanOp::Union,BooleanOp::Union,BooleanOp::Union,BooleanOp::Subtract]); a=Some(match a{None=>b,Some(a)=>go(o,&a,&b,&format!("chain/{seed}/{i}"),x).unwrap_or(a)});} }
  // a stepped bar of one profile, grooves from below to z = 1 and flush steps at z = 1, cut to z = 1 by a box over part of it
  "steps"=>{ let cols=4+r.k(4); let mut top=vec![];let mut bot=vec![]; let mut any=false;
    let hs:Vec<f64>=(0..cols).map(|_|r.of(&[1.0,1.0,1.5,1.25])).collect();
    for i in 0..cols{let(l,h)=(i as f64,i as f64+1.0); if r.k(2)==0{any=true;let c:f64=l+f64::max(r.of(&[0.25,0.5,0.75,0.0]),if i==0{0.25}else{0.0}); let w=0.2; bot.push((c-w,0.0));bot.push((c,1.0));bot.push((c+w,0.0));} top.push((l,hs[i]));top.push((h,hs[i]));}
    if !any{return None} let mut p=vec![(-0.5,0.0)];p.extend(bot);p.push((cols as f64+0.5,0.0));p.push((cols as f64+0.5,*hs.last()?));top.reverse();p.extend(top);p.push((-0.5,hs[0])); 
    // drop repeated and collinear corners
    p.dedup(); let m=p.len(); let q:Vec<_>=(0..m).filter(|&i|{let(a,b,c)=(p[(i+m-1)%m],p[i],p[(i+1)%m]);((b.0-a.0)*(c.1-b.1)-(b.1-a.1)*(c.0-b.0)).abs()>1e-12}).map(|i|p[i]).collect();
    let xx=(0.0,2.0); let a=try_bar(&q,xx)?; let(y0,y1)=(r.of(&[-1.0,0.0,1.0]),cols as f64+r.of(&[1.0,0.0,-1.0])); let xs=r.of(&[(-1.0,3.0),(-1.0,3.0),(0.0,2.0),(-1.0,1.0)]);
    let cut=try_bar(&[(y0,1.0),(y1,1.0),(y1,3.0),(y0,3.0)],xs)?; let slab=try_bar(&[(-3.0,-1.0),(12.0,-1.0),(12.0,1.0),(-3.0,1.0)],(-1.0,3.0))?;
    go(BooleanOp::Subtract,&a,&cut,&format!("steps/{seed}-"),x);go(BooleanOp::Intersect,&a,&slab,&format!("steps/{seed}as"),x);go(BooleanOp::Intersect,&slab,&a,&format!("steps/{seed}sa"),x); }
  _=>panic!()}
 Some(()) }
trait F{fn into_fin(self)->Option<B>;} impl F for Body<f64>{fn into_fin(self)->Option<B>{<f64 as AtRestPolicy>::finish(Built::of(self),t()).ok()}}
fn main(){ let a:Vec<String>=std::env::args().collect(); let(fam,from,to)=(a[1].clone(),a[2].parse::<u64>().unwrap(),a[3].parse::<u64>().unwrap()); let show=a.len()>4;
  std::panic::set_hook(Box::new(|_|{})); let next=std::sync::atomic::AtomicU64::new(from); let all=Mutex::new(vec![]); let t0=std::time::Instant::now(); let done=std::sync::atomic::AtomicUsize::new(0);
  std::thread::scope(|s|for _ in 0..4{let(fam,next,all,done)=(&fam,&next,&all,&done);std::thread::Builder::new().stack_size(256<<20).spawn_scoped(s,move||{loop{let seed=next.fetch_add(1,std::sync::atomic::Ordering::Relaxed);if seed>=to||t0.elapsed().as_secs()>50{break} let mut c=C::default();let mut out=vec![];let _=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||doc(fam,seed,&mut Ctx{c:&mut c,out:&mut out,show})));done.fetch_add(1,std::sync::atomic::Ordering::Relaxed);all.lock().unwrap().push((seed,c,out));}}).unwrap();});
  let mut v=all.into_inner().unwrap(); v.sort_by_key(|x|x.0); let mut tot:BTreeMap<String,usize>=BTreeMap::new();
  for (_,c,out) in &v{for l in out{println!("{l}")} let s=format!("{c:?}"); for kv in s.trim_start_matches("C { ").trim_end_matches(" }").split(", "){let(k,n)=kv.split_once(": ").unwrap();*tot.entry(k.into()).or_default()+=n.parse::<usize>().unwrap();}}
  println!("{fam} {from}..{to} done {} {tot:?}",v.len()); }
