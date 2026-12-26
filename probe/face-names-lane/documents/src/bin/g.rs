use editor_core::*; use editor_core::test_support::{evaluate,len,axes_at}; use editor_core::names::{EntityKey,Entry};
use geom_core::Tol; use facenames_lab::{span,flat};
type Doc=ProfileDoc; fn w()->Tol{Tol::witness()}
fn app(doc:Doc,e:DocEdit<ProfileProgram>)->(Doc,Option<RecipeNodeId>){let a=doc.apply(&e,w()).unwrap();(a.doc,a.record.minted)}
fn ins(doc:Doc,node:AuthoredNode)->(Doc,RecipeNodeId){let(d,m)=app(doc,DocEdit::InsertNode{node:Box::new(node),fresh:vec![]});(d,m.unwrap())}
fn extr(doc:Doc,p:Vec<(f64,f64)>,d:f64)->(Doc,RecipeNodeId,RecipeNodeId){let(doc,p)=ins(doc,Node::Profile(ProfileProgram{loops:vec![LoopEntry::Drawn(LoopProgram::polygon(p).unwrap())],ids:vec![],on:None}));let(doc,e)=ins(doc,Node::Extrude{profile:p.into(),distance:len(d),slide:straight()});(doc,p,e)}
fn ev(doc:&Doc)->Evaluation<f64>{evaluate::<f64>(doc,None,&CancelToken::new(),&EvalOptions::default(),w())}
fn main(){std::thread::Builder::new().stack_size(256<<20).spawn(go).unwrap().join().unwrap()}
const P:[(f64,f64);11]=[(-1.,0.),(1.5,0.),(2.,1.),(2.5,0.),(5.,0.),(5.,1.),(4.,1.),(4.,1.5),(0.,1.5),(0.,1.),(-1.,1.)];
fn go(){ let mut seen=std::collections::BTreeMap::<String,Vec<String>>::new(); let mut base:Option<Vec<Option<StepId>>>=None; let mut doc0=None;
 for rot in 0..11{ let mut p=P.to_vec();p.rotate_left(rot);
  let(doc,cut)=if rot==0{ let doc=Doc::empty_derived("trim",w()); let(doc,pr,part)=extr(doc,p,2.); let(doc,_,tool)=extr(doc,vec![(-2.,1.),(6.,1.),(6.,3.),(-2.,3.)],4.);
    let(doc,tool)=editor_core::test_support::against(doc,part,tool,&axes_at([0.,0.,-1.],[1.,0.,0.],[0.,1.,0.]),w()); let(doc,cut)=ins(doc,Node::Subtract{from:part.into(),tool:tool.into()});
    let Some(Node::Profile(q))=doc.node(pr) else{panic!()}; base=Some(q.ids[0].iter().map(|&i|Some(i)).collect()); println!("authored steps {}",q.ids[0].len()); doc0=Some((doc.clone(),pr,cut)); (doc,cut)
  }else{ let(doc,pr,cut)=doc0.clone().unwrap(); let ids=base.clone().unwrap(); 
    // the steps are At(p0), LineTo(p1).. LineTo(start): line k ends at corner k+1, so a rotated drawing keeps each line's id
    let mut lines:Vec<_>=ids[ids.len()-11..].to_vec(); lines.rotate_left(rot); let mut n:Vec<_>=ids[..ids.len()-11].to_vec(); n.extend(lines);
    (app(doc,DocEdit::SetProgram{node:pr,loops:vec![LoopEntry::Drawn(LoopProgram::polygon(p).unwrap())],ids:vec![n],fresh:vec![]}).0,cut)};
  let r=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||{let e=ev(&doc); let Some(v)=e.value(cut) else{return vec![(format!("no value {:?}",e.stand(cut)),String::new())]}; let ValuePayload::Boolean(BooleanValue::Body{body,..})=&v.payload else{panic!()}; let b=body.body();
    e.table_at(cut).unwrap().iter().filter_map(|(n,en)|match en{Entry::Unique(r)=>match r.key{EntityKey::Face(f) if (flat(b,f).n[1]-1.).abs()<1e-9=>Some((format!("{n:?}"),span(b,f).split_once('[').unwrap().1.to_string())),_=>None},_=>None}).collect()}));
  match r{Err(_)=>println!("rot {rot}: PANIC"),Ok(v)=>for(n,s) in v{ let h=n.bytes().fold(7u64,|h,c|h.wrapping_mul(131)^c as u64); let c=n.matches("Lateral").count(); println!("rot {rot}: name #{:04x} laterals cited {c} fragment {} at {s}",h&0xffff,n.contains("Fragment")); seen.entry(n).or_default().push(s);}}
 }
 for (n,v) in &seen{let mut u=v.clone();u.sort();u.dedup();if u.len()>1{println!("ONE NAME, TWO PLACES: {u:?}\n   {}",n.chars().take(2600).collect::<String>())}}
}
