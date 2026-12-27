use editor_core::*; use editor_core::test_support::{evaluate,len,axes_at}; use editor_core::names::{EntityKey,Entry};
use geom_core::Tol; use facenames_lab::{span,flat};
type Doc=ProfileDoc; fn w()->Tol{Tol::witness()}
fn app(doc:Doc,e:DocEdit<ProfileProgram>)->(Doc,Option<RecipeNodeId>){let a=doc.apply(&e,w()).unwrap();(a.doc,a.record.minted)}
fn ins(doc:Doc,node:AuthoredNode)->(Doc,RecipeNodeId){let(d,m)=app(doc,DocEdit::InsertNode{node:Box::new(node),fresh:vec![]});(d,m.unwrap())}
fn poly(p:Vec<(f64,f64)>)->Vec<LoopEntry<Formula>>{vec![LoopEntry::Drawn(LoopProgram::polygon(p).unwrap())]}
fn extr(doc:Doc,p:Vec<(f64,f64)>,d:f64)->(Doc,RecipeNodeId,RecipeNodeId){let(doc,p)=ins(doc,Node::Profile(ProfileProgram{loops:poly(p),ids:vec![],on:None}));let(doc,e)=ins(doc,Node::Extrude{profile:p.into(),distance:len(d),slide:straight()});(doc,p,e)}
fn ev(doc:&Doc)->Evaluation<f64>{evaluate::<f64>(doc,None,&CancelToken::new(),&EvalOptions::default(),w())}
fn body<'a>(e:&'a Evaluation<f64>,id:RecipeNodeId)->Option<&'a topo::Body<f64>>{match &e.value(id)?.payload{ValuePayload::Boolean(BooleanValue::Body{body,..})=>Some(body.body()),ValuePayload::Body(b)=>Some(b.body()),_=>None}}
fn boxy(y0:f64,y1:f64,z0:f64)->Vec<(f64,f64)>{vec![(y0,z0),(y1,z0),(y1,3.),(y0,3.)]}
struct D{doc:Doc,qp:RecipeNodeId,cut:RecipeNodeId}
fn build(how:&str,part:Vec<(f64,f64)>,seat:f64)->D{
  let doc=Doc::empty_derived("towers",w()); let(doc,_,bar)=extr(doc,part,2.);
  let(doc,_,p)=extr(doc,boxy(-1.,seat,1.),4.); let(doc,qp,q)=extr(doc,boxy(seat,6.,1.),4.);
  let at=axes_at([0.,0.,-1.],[1.,0.,0.],[0.,1.,0.]);
  let(doc,p)=editor_core::test_support::against(doc,bar,p,&at,w()); let(doc,q)=editor_core::test_support::against(doc,bar,q,&at,w());
  let list=|v:[RecipeNodeId;2]|Bodies::spelled(v.map(|n|BodyRead::plain(Operand::output(n,0))).into());
  let(doc,cut)=match how{ "assembly"=>{let(doc,t)=ins(doc,Node::Assemble{members:list([p,q])}); ins(doc,Node::Subtract{from:bar.into(),tool:t.into()})}
    "union"=>{let(doc,t)=ins(doc,Node::Union{members:list([p,q])}); ins(doc,Node::Subtract{from:bar.into(),tool:t.into()})}
    "list"=>ins(doc,Node::Subtract{from:bar.into(),tool:list([p,q])}),
    _=>{let(doc,c)=ins(doc,Node::Subtract{from:bar.into(),tool:p.into()}); ins(doc,Node::Subtract{from:c.into(),tool:q.into()})} };
  D{doc,qp,cut}}
fn tops(d:&Doc,cut:RecipeNodeId)->Vec<(String,StableName)>{ let e=ev(d); let Some(b)=body(&e,cut) else{println!("   no value: {}",format!("{:?}",e.node_error(cut).map(|x|format!("{:?}",x.kind))).chars().take(300).collect::<String>());return vec![]};
  let mut v:Vec<_>=e.table_at(cut).unwrap().iter().filter_map(|(n,en)|match en{Entry::Unique(r)=>match r.key{EntityKey::Face(f) if (flat(b,f).n[1]-1.).abs()<1e-9&&flat(b,f).o>0.9=>Some((span(b,f).split_once('[').unwrap().1.to_string(),n.clone())),_=>None},_=>None}).collect(); v.sort_by(|a,b|a.0.cmp(&b.0)); v}
fn main(){std::thread::Builder::new().stack_size(256<<20).spawn(go).unwrap().join().unwrap()}
fn go(){
  let u=vec![(0.,0.),(5.,0.),(5.,1.5),(3.,1.5),(3.,0.5),(2.,0.5),(2.,1.5),(0.,1.5)];
  for how in ["assembly","union","list","one after the other"]{ println!("== {how}"); let d=build(how,u.clone(),2.5);
    let before=tops(&d.doc,d.cut); for(s,n) in &before{let t=format!("{n:?}");println!("   {s}: Merged {} Laterals {} Fragment {}",t.contains("Merged"),t.matches("Lateral").count(),t.contains("Fragment"))}
    // raise only the far box's bottom: 1.0 -> 1.1
    let Some(Node::Profile(p))=d.doc.node(d.qp) else{panic!()}; let ids:Vec<Vec<Option<StepId>>>=p.ids.iter().map(|l|l.iter().map(|&i|Some(i)).collect()).collect();
    for (what,prof) in [("the far box's bottom raised to 1.1",boxy(2.5,6.,1.1)),("the far box longer",boxy(2.5,7.,1.0))]{
      let(d2,_)=app(d.doc.clone(),DocEdit::SetProgram{node:d.qp,loops:poly(prof),ids:ids.clone(),fresh:vec![]});
      let after=tops(&d2,d.cut); for(s,n) in &before{println!("   {what}: the name of {s} is {}",match after.iter().find(|(_,m)|m==n){Some((t,_))if t==s=>"kept".to_string(),Some((t,_))=>format!("ON ANOTHER FACE {t}"),None=>"GONE".into()})}}
    // a fillet of the left tower's outer top edge, then the far box raised
    let e=ev(&d.doc); if let Some(b)=body(&e,d.cut){ let t=e.table_at(d.cut).unwrap(); for (nm,x) in [("left tower's outer edge",0.0),("left tower's inner edge",2.0),("right tower's outer edge",5.0)]{
      let Some(name)=t.iter().find_map(|(n,en)|match en{Entry::Unique(r)=>match r.key{EntityKey::Edge(k)=>{let(p,q)=b.edge_vertices(k).unwrap();let g=|v|*b.get_point(b.get_vertex(v).unwrap().point).unwrap();let(p,q)=(g(p),g(q));((p.x-x).abs()<1e-9&&(q.x-x).abs()<1e-9&&(p.y-1.).abs()<1e-9&&(q.y-1.).abs()<1e-9).then(||n.clone())}_=>None},_=>None}) else{println!("   no edge {nm}");continue};
      let(d1,fil)=ins(d.doc.clone(),Node::Fillet{radius:len(0.1),selection:Operand::select(d.cut,vec![name])}); let ok=body(&ev(&d1),fil).is_some();
      let(d2,_)=app(d1,DocEdit::SetProgram{node:d.qp,loops:poly(boxy(2.5,6.,1.1)),ids:ids.clone(),fresh:vec![]}); let e2=ev(&d2); println!("   fillet of the {nm}: {ok}, after the far box is raised: {}",if body(&e2,fil).is_some(){"builds".into()}else{format!("REFUSES {}",format!("{:?}",e2.node_error(fil).map(|x|format!("{:?}",x.kind))).chars().take(160).collect::<String>())}); } }
  } }
