#![allow(clippy::all, missing_docs)]
//! `hunt <from> <to> <turns>`: drawn solids whose results have several edges in one face.
use rvlab::*; use topo::BooleanOp::{self,*}; use std::fmt::Write as _;
type P2=(f64,f64);
fn hole(r: &mut R, c: P2, d: P2, w: f64, h: f64, z: P2) -> Option<B> {
    // a prism whose corner `c` is on a side with inward way `d`
    let n=(-d.1,d.0); let at=|s:f64,t:f64|(c.0+s*n.0+t*d.0,c.1+s*n.1+t*d.1);
    let mut p=match r.k(5){0|1=>vec![at(0.0,0.0),at(-w,h),at(w,h)],2=>vec![at(0.0,0.0),at(-w,h/2.0),at(0.0,h),at(w,h/2.0)],3=>vec![at(0.0,0.0),at(0.0,h),at(w,h)],_=>vec![at(0.0,0.0),at(-w,h/2.0),at(-w,h),at(w,h),at(w,h/2.0)]};
    // counter-clockwise
    let area:f64=(0..p.len()).map(|i|{let(a,b)=(p[i],p[(i+1)%p.len()]);a.0*b.1-a.1*b.0}).sum(); if area<0.0{p.reverse();}
    let l=p.len(); p.rotate_left(r.k(l)); let mut q:Vec<_>=p.into_iter().map(|p|(p,0.0)).collect(); if r.k(4)==0{let l=q.len();q[r.k(l)].1=0.0+r.of(&[0.1,-0.1]);} arcs(&q,z)
}
fn doc(seed: u64, turns: usize) -> String {
    let mut out=String::new(); let r=&mut R(seed.wrapping_mul(0x9234_5678_9abc_def1)^77);
    let _=(||->Option<()>{
        let kind=r.k(5);
        let shape: Vec<P2>=match kind {0|1|2=>vec![(0.0,0.0),(4.0,0.0),(4.0,4.0),(0.0,4.0)],3=>vec![(0.0,0.0),(4.0,0.0),(4.0,4.0),(2.0,4.0),(2.0,2.0),(0.0,2.0)],_=>vec![(0.0,0.0),(4.0,0.0),(4.0,3.0),(3.0,3.0),(3.0,2.0),(1.0,2.0),(1.0,3.0),(0.0,3.0)]};
        let sz=r.of(&[(0.0,1.0),(0.0,1.0),(0.0,2.0)]);
        let s=poly(&shape,sz)?; if std::env::var_os("SHOW").is_some(){eprintln!("PLATE {shape:?} {sz:?}");}
        // corners standing on sides
        let mut tools=vec![];
        for _ in 0..2+r.k(4) {
            let z=r.of(&[(-1.0,3.0),(-1.0,3.0),(-1.0,3.0),(0.25,3.0),(-1.0,0.75),(0.25,0.75)]);
            let t=match r.k(8) {
                // a wedge along x whose edge lies in the side y = 0
                0=>{let zz=r.of(&[0.5,0.25,0.75]);let x=r.of(&[(0.5,3.5),(-1.0,5.0),(1.0,2.0),(0.0,1.5)]);along_x(&[(0.0,zz),(1.0,zz-0.25),(1.0,zz+0.25)],x)?}
                // a wedge in the top
                1=>{let y=0.5*(1+r.k(4))as f64;let x=r.of(&[(0.5,3.5),(-1.0,5.0),(1.0,2.0)]);along_x(&[(y,sz.1),(y-0.25,sz.1-0.5),(y+0.25,sz.1-0.5)],x)?}
                k=>{ let side=if k<6{0}else{r.k(shape.len())}; let (a,b)=(shape[side],shape[(side+1)%shape.len()]); let l=((b.0-a.0).powi(2)+(b.1-a.1).powi(2)).sqrt(); let d=((b.0-a.0)/l,(b.1-a.1)/l); let t=0.5*r.k((2.0*l)as usize) as f64;
                    let (w,h)=(r.of(&[0.5,0.5,0.25]),r.of(&[1.0,0.5])); let mut inn=(-d.1,d.0); if r.k(12)==0{inn=((inn.0+d.0)/1.0,(inn.1+d.1)/1.0);} hole(r,(a.0+t*d.0,a.1+t*d.1),inn,w,h,z)? } };
            if std::env::var_os("SHOW").is_some(){ let g=geo(&t); eprintln!("TOOL {:?}", g.v.values().collect::<Vec<_>>()); } tools.push(t);
        }
        if r.k(5)==0 { tools.push(poly(&[(1.25,-3.0),(1.75,-3.0),(1.75,5.0),(1.25,5.0)],(0.4,0.6))?); }
        let mut pairs: Vec<(String,B,B,BooleanOp)>=vec![];
        let wide=poly(&[(-1.0,-1.0),(5.0,-1.0),(5.0,5.0),(-1.0,5.0)],r.of(&[sz,sz,(-0.5,2.5),(0.0,sz.1/2.0)]))?;
        // one at a time from the plate, each step audited
        let mut p=s.clone(); for (i,t) in tools.iter().enumerate(){ pairs.push((format!("cut{i}"),p.clone(),t.clone(),Subtract)); if let Ok(x)=run(Subtract,&p,t){p=x.body;} }
        let mut w=wide.clone(); let mut good=true; for t in &tools{ match run(Subtract,&w,t){Ok(x)=>w=x.body,_=>good=false} }
        let _=good; pairs.push(("s∩w".into(),s.clone(),w.clone(),Intersect)); pairs.push(("w∩s".into(),w.clone(),s.clone(),Intersect)); pairs.push(("s∖w".into(),s.clone(),w.clone(),Subtract)); pairs.push(("w∖s".into(),w.clone(),s.clone(),Subtract));
        for rev in [false,true]{ let mut l:Option<B>=None; let mut ts=tools.clone(); if rev{ts.reverse();} for t in &ts{ l=Some(match l{None=>t.clone(),Some(l)=>match run(Union,&l,t){Ok(x)=>x.body,_=>l}}); } let l=l?; pairs.push((format!("s∖T{rev}"),s.clone(),l.clone(),Subtract)); if !rev{pairs.push(("s∩T".into(),s.clone(),l.clone(),Intersect));pairs.push(("T∩s".into(),l,s.clone(),Intersect));} }
        for (name,a,b,o) in &pairs {
            let first=run(*o,a,b); let n=if turns>0{sites(*o,a,b)}else{0};
            let mut got=vec![(0,first)]; let step=((n.max(1)-1)/turns.max(1)).max(1); let mut by=1; while by<n&&got.len()<=turns{got.push((by,turned(*o,a,b,n,by)));by+=step;}
            let mut base: Option<(Vec<String>,Vec<String>)>=None;
            let mut v=None;
            for (by,x) in &got { match x { Err(e)=>{writeln!(out,"{seed}/{name}@{by} n{n} ERR {e}").unwrap();}
                Ok(x)=>{ let (g,bad,lost,skip)=audit(x); let w=whole(x,[a,b],&g); if std::env::var_os("SHOW").is_some_and(|v|v.to_str()==Some(name)){ eprintln!("ROWS {name}@{by}:\n {}\nOPB {:x}",w.1.join("\n "),fnv(&format!("{:?}{:?}",{let mut v:Vec<_>=geo(a).v.values().map(|p|q(*p)).collect();v.sort();v},{let mut v:Vec<_>=geo(b).v.values().map(|p|q(*p)).collect();v.sort();v}))); for f in &w.0{eprintln!("  F {f}");} } let vl=vol(&x.body);
                    writeln!(out,"{seed}/{name}@{by} n{n} BODY f{} e{} c{} skip{skip} V{vl:.6} {:x} {}",g.f.len(),g.e.len(),w.1.len(),fnv(&format!("{w:?}")),census(x)).unwrap();
                    for z in bad.iter(){writeln!(out,"{seed}/{name}@{by} {z}").unwrap();} for z in lost.iter(){writeln!(out,"{seed}/{name}@{by} {z}").unwrap();}
                    if let Some(v)=v{ if (vl-v as f64).abs()>1e-6{writeln!(out,"{seed}/{name}@{by} VOLTURN {v} {vl}").unwrap();} } v=Some(vl);
                    match &base{None=>base=Some(w),Some(z)=>{ if z.0!=w.0{writeln!(out,"{seed}/{name}@{by} FACESDIFFER").unwrap();} if z.1!=w.1{writeln!(out,"{seed}/{name}@{by} RECORDSDIFFER {} {}",z.1.iter().filter(|c|!w.1.contains(c)).cloned().collect::<Vec<_>>().join(" ; "),w.1.iter().filter(|c|!z.1.contains(c)).map(|c|format!("+{c}")).collect::<Vec<_>>().join(" ; ")).unwrap();} } }
                } } }
            // the volume by its complement
            if let Some(v)=v{ let other=match o{Subtract=>run(Intersect,a,b),Intersect=>run(Subtract,a,b),_=>continue}; let c=match other{Ok(c)=>vol(&c.body),Err(e) if e=="EMPTY"=>0.0,_=>continue}; if (v+c-vol(a)).abs()>1e-6{writeln!(out,"{seed}/{name} VOLBAD {v}+{c} {}",vol(a)).unwrap();} }
        }
        Some(())
    })(); out
}
fn fnv(s:&str)->u64{s.bytes().fold(0xcbf2_9ce4_8422_2325,|h,c|(h^u64::from(c)).wrapping_mul(0x100_0000_01b3))}
fn main(){ let a:Vec<u64>=std::env::args().skip(1).map(|s|s.parse().unwrap()).collect(); std::panic::set_hook(Box::new(|_|{}));
    let next=std::sync::Arc::new(std::sync::atomic::AtomicU64::new(a[0])); let to=a[1]; let t=a[2] as usize;
    let hs:Vec<_>=(0..4).map(|_|{let next=next.clone();std::thread::Builder::new().stack_size(256<<20).spawn(move||loop{let s=next.fetch_add(1,std::sync::atomic::Ordering::SeqCst);if s>=to{break}let d=std::panic::catch_unwind(||doc(s,t)).unwrap_or_else(|_|format!("{s} DOCPANIC\n"));print!("{d}");}).unwrap()}).collect(); for h in hs{h.join().unwrap();} }
