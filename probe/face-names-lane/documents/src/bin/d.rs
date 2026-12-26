use editor_core::*; use editor_core::test_support::{evaluate,len,axes_at}; use editor_core::names::{EntityKey,Entry};
use geom_core::Tol; use facenames_lab::{span,flat};
type Doc=ProfileDoc;
fn ins(doc:Doc,node:AuthoredNode)->(Doc,RecipeNodeId){ let a=doc.apply(&DocEdit::InsertNode{node:Box::new(node),fresh:Vec::new()},Tol::witness()).unwrap(); let id=a.record.minted.unwrap(); (a.doc,id)}
fn extr(doc:Doc,p:Vec<(f64,f64)>,d:f64)->(Doc,RecipeNodeId){ let(doc,p)=ins(doc,Node::Profile(ProfileProgram{loops:vec![LoopEntry::Drawn(LoopProgram::polygon(p).unwrap())],ids:vec![],on:None})); ins(doc,Node::Extrude{profile:p.into(),distance:len(d),slide:straight()})}
fn main(){ std::thread::Builder::new().stack_size(256<<20).spawn(go).unwrap().join().unwrap() }
fn build(apex:f64,(y0,y1):(f64,f64))->(Doc,RecipeNodeId,RecipeNodeId,RecipeNodeId){
  let doc=Doc::empty_derived("trim",Tol::witness());
  // a block 1.5 high on y 0..4, a step 1 high on y 4..5, a groove from below with its apex at (2, apex)
  let (doc,part)=extr(doc,vec![(0.,0.),(1.5,0.),(2.,apex),(2.5,0.),(5.,0.),(5.,1.),(4.,1.),(4.,1.5),(0.,1.5)],2.);
  let (doc,tool)=extr(doc,vec![(y0,1.),(y1,1.),(y1,3.),(y0,3.)],4.);
  let (doc,tool)=editor_core::test_support::against(doc,part,tool,&axes_at([0.,0.,-1.],[1.,0.,0.],[0.,1.,0.]),Tol::witness());
  let tool_id=tool; let (doc,cut)=ins(doc,Node::Subtract{from:part.into(),tool:tool.into()});
  (doc,part,tool_id,cut)}
fn go(){
  for (w,span_y) in [("box over all",(-1.,6.)),("box over the block",(0.,4.))]{ for apex in [0.8,1.0]{
    let (doc,part,tool,cut)=build(apex,span_y); println!("== {w}, groove apex at {apex}: part {part:?} tool {tool:?} cut {cut:?}");
    let ev=evaluate::<f64>(&doc,None,&CancelToken::new(),&EvalOptions::default(),Tol::witness());
    let Some(v)=ev.value(cut) else{println!("  no value {:?}",ev.stand(cut));continue};
    let ValuePayload::Boolean(BooleanValue::Body{body,..})=&v.payload else{println!("not a body");continue}; let b=body.body();
    let t=ev.table_at(cut).unwrap();
    for (n,e) in t.iter(){ let rs=match e{Entry::Unique(r)=>vec![r],Entry::Tied(r)=>r.iter().collect()};
      for r in rs{ match r.key{ EntityKey::Face(f)=>{let fl=flat(b,f); if (fl.n[1]-1.).abs()<1e-9{println!("  FACE y{} {}\n      {n:?}",if rs_len(e)>1{" TIED"}else{""},span(b,f))}}
        EntityKey::Edge(k)=>{let(p,q)=b.edge_vertices(k).unwrap();let g=|v|*b.get_point(b.get_vertex(v).unwrap().point).unwrap();let(p,q)=(g(p),g(q)); if (p.y-1.).abs()<1e-9&&(q.y-1.).abs()<1e-9&&(p.z-2.).abs()<1e-9&&(q.z-2.).abs()<1e-9{println!("  EDGE x {:.2}..{:.2}\n      {n:?}",p.x,q.x)}} _=>{} } } }
  }}
}
fn rs_len(e:&Entry)->usize{match e{Entry::Unique(_)=>1,Entry::Tied(r)=>r.len()}}
