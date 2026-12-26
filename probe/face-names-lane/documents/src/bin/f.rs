// select on the trimmed part with a shallow groove, then deepen the groove to the trim's height
use editor_core::*; use editor_core::test_support::{evaluate,len,axes_at}; use editor_core::names::{EntityKey,Entry};
use geom_core::Tol; use facenames_lab::{span,flat};
type Doc=ProfileDoc; fn w()->Tol{Tol::witness()}
fn app(doc:Doc,e:DocEdit<ProfileProgram>)->(Doc,Option<RecipeNodeId>){let a=doc.apply(&e,w()).unwrap();(a.doc,a.record.minted)}
fn ins(doc:Doc,node:AuthoredNode)->(Doc,RecipeNodeId){let(d,m)=app(doc,DocEdit::InsertNode{node:Box::new(node),fresh:vec![]});(d,m.unwrap())}
fn extr(doc:Doc,p:Vec<(f64,f64)>,d:f64)->(Doc,RecipeNodeId,RecipeNodeId){let(doc,p)=ins(doc,Node::Profile(ProfileProgram{loops:vec![LoopEntry::Drawn(LoopProgram::polygon(p).unwrap())],ids:vec![],on:None}));let(doc,e)=ins(doc,Node::Extrude{profile:p.into(),distance:len(d),slide:straight()});(doc,p,e)}
fn prof(apex:f64)->Vec<(f64,f64)>{vec![(0.,0.),(1.5,0.),(2.,apex),(2.5,0.),(5.,0.),(5.,1.),(4.,1.),(4.,1.5),(0.,1.5)]}
fn ev(doc:&Doc)->Evaluation<f64>{evaluate::<f64>(doc,None,&CancelToken::new(),&EvalOptions::default(),w())}
fn body<'a>(e:&'a Evaluation<f64>,id:RecipeNodeId)->Option<&'a topo::Body<f64>>{match &e.value(id)?.payload{ValuePayload::Boolean(BooleanValue::Body{body,..})=>Some(body.body()),ValuePayload::Body(b)=>Some(b.body()),_=>None}}
fn main(){std::thread::Builder::new().stack_size(256<<20).spawn(go).unwrap().join().unwrap()}
fn go(){ for (what,y) in [("box over all",(-1.,6.)),("box over the block",(0.,4.))]{ println!("=== {what}");
  let doc=Doc::empty_derived("trim",w()); let(doc,pr,part)=extr(doc,prof(0.8),2.); let(doc,_,tool)=extr(doc,vec![(y.0,1.),(y.1,1.),(y.1,3.),(y.0,3.)],4.);
  let(doc,tool)=editor_core::test_support::against(doc,part,tool,&axes_at([0.,0.,-1.],[1.,0.,0.],[0.,1.,0.]),w()); let(doc,cut)=ins(doc,Node::Subtract{from:part.into(),tool:tool.into()});
  let e0=ev(&doc); let b=body(&e0,cut).unwrap(); let t=e0.table_at(cut).unwrap();
  // the edges of the top face: the long front one, and the step's own end x = 5
  for (nm,at) in [("top's front edge",(2.5,2.0)),("step's outer end",(5.0,1.0)),("block's outer end",(0.0,1.0))]{
    let (name,_)=t.iter().find(|(_,en)|matches!(en,Entry::Unique(r) if match r.key{EntityKey::Edge(k)=>{let(p,q)=b.edge_vertices(k).unwrap();let g=|v|*b.get_point(b.get_vertex(v).unwrap().point).unwrap();let(p,q)=(g(p),g(q));(p.y-1.).abs()<1e-9&&(q.y-1.).abs()<1e-9&&((p.x+q.x)/2.-at.0).abs()<1e-9&&((p.z+q.z)/2.-at.1).abs()<1e-9} _=>false})).expect("edge");
    let(d1,fil)=ins(doc.clone(),Node::Fillet{radius:len(0.1),selection:Operand::select(cut,vec![name.clone()])});
    println!(" fillet of the {nm}: apex 0.8 -> {}",match body(&ev(&d1),fil){Some(b)=>format!("{} faces",b.faces().count()),None=>format!("{:?}",ev(&d1).stand(fil)).chars().take(200).collect()});
    // deepen the groove, every step keeps its id
    let Some(Node::Profile(p))=d1.node(pr) else{panic!()}; let ids=p.ids.iter().map(|l|l.iter().map(|&i|Some(i)).collect()).collect();
    let(d2,_)=app(d1.clone(),DocEdit::SetProgram{node:pr,loops:vec![LoopEntry::Drawn(LoopProgram::polygon(prof(1.0)).unwrap())],ids,fresh:vec![]});
    let r=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||{let e=ev(&d2); match body(&e,fil){Some(b)=>{let mut s=String::from("BUILDS, no refusal; new faces:");for(f,_)in b.faces(){let fl=facenames_lab::loops(b,f); let _=flat; if fl[0].len()>=2&&b.face_surface(f).is_ok_and(|x|!matches!(x,topo::Surface::Plane{..})){s+=&format!(" round {}",span(b,f))}}s}
       None=>format!("refuses: {:?}",e.stand(fil)).chars().take(420).collect()}}));
    println!("   groove deepened to 1.0 -> {}",r.unwrap_or_else(|_|"PANIC".into()));
  }
  // what the step's own top and the box's bottom resolve to after
 }}
