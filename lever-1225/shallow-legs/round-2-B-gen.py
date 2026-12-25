import math,sys; sys.path.insert(0,'.')
from sim import *
rows=[]
for sl in (1e-5,3e-6,1e-6):
    best={}
    for k in range(60):
        up=900*(1-.0037*k); back=round(up*.8*math.sqrt(1.09),8); h=round(5*sl,9)
        p=[('at',0,0),('toward',.6,.8),('line',up),('toward',.3,-1),('line',back),('toward',1,sl),('aty',h)]
        a=run(p,'d'); 
        L=a[-1][0]-a[-2][0]
        if not (D('0.5')<L<D(100)): continue
        e=float(D(run(p,'f',True)[-1][0])-a[-1][0])/1e-9
        s=e>0
        if s not in best or abs(e)>abs(best[s][0]): best[s]=(e,up,back,sl,h,float(a[-1][0]))
    rows+=best.values()
for r in rows: print(r)
body=",\n".join("(%r,%r,%r,%r,%r,%r)"%r for r in rows)
t='''
#[test]
#[ignore = "probe"]
fn probe_union() {
    use editor_core::{Bodies, BooleanValue};
    for (e, up, back, slope, h, x) in [%s] as [(f64,f64,f64,f64,f64,f64); %d] {
        let doc = ProfileDoc::empty_derived("probe_union", Tol::witness());
        let steps = vec![at(0.0,0.0), toward(0.6,0.8), line(up), toward(0.3,-1.0), line(back), toward(1.0,slope), at_y(h), toward(0.0,-1.0), at_y(-1.0), to(0.0,-1.0), home()];
        let (doc, p) = fixture::insert(doc, Node::Profile(ProfileProgram { loops: vec![LoopProgram::Chain(steps)], ids: Vec::new(), on: None }));
        let (doc, a) = fixture::insert(doc, Node::Extrude { profile: p.into(), distance: len(1.0), slide: editor_core::straight() });
        let (doc, b) = crate::blocks::block_on(doc, a, (x, x + 1.0), (-1.0, h), 0.0, 1.0);
        let (doc, u) = fixture::insert(doc, Node::Union { members: Bodies::spelled(vec![a.into(), b.into()]) });
        let ev = crate::blocks::run(&doc);
        for n in [p, a, b, u] { if let Some(err) = ev.node_error(n) { eprintln!("UNION off {e:.1} eps: node {n} refuses: {}", err.kind); } }
        if let Some(v) = ev.value(u) { if let ValuePayload::Boolean(BooleanValue::Body { body, kind, .. }) = &v.payload {
            let s = body.body();
            eprintln!("UNION off {e:.1} eps: {kind:?} solids {} faces {} vertices {} contacts {:?}", s.solids().count(), s.faces().count(), s.vertices().count(), v.contacts());
            for (k, q) in s.vertices() { let _ = q; let q = topo::readback::vertex_point(s, k).expect("live"); if (q.x - x).abs() < 1e-5 { eprintln!("    vertex x-x0 = {:.1} eps, y {} z {}", (q.x - x) / 1e-9, q.y, q.z); } }
        } }
    }
}
'''%(body,len(rows))
f='copy/crates/editor-core/tests/review_11210_a_written_coordinates_place.rs'
s=open(f).read().split('\n#[test]\n#[ignore = "probe"]\nfn probe_union')[0]
open(f,'w').write(s+t)
