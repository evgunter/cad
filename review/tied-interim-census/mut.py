import sys,re
m=sys.argv[1]; root=sys.argv[2]
inj=root+'/crates/topo/src/injective.rs'; tv=root+'/crates/topo/src/tied_vertex.rs'
def sub(path,old,new):
    s=open(path).read(); assert s.count(old)==1,(m,old[:60],s.count(old)); open(path,'w').write(s.replace(old,new))
if m=='before':   # exit taken before separators: the tie read whatever first order said
    sub(inj,"    if !matches!(got, Outcome::Split { .. }) {\n        return got;\n    }\n    let tied","    let tied")
elif m=='nonear': # read the faces' whole boundaries, not near.vertices
    sub(inj,"    match near.vertices.iter().find(|v| tied(v)) {","    let all: Vec<VertexKey> = [x, y].iter().filter_map(|p| p.boundary.facts.as_ref()).flat_map(|f| f.tied.iter().copied()).collect();\n    match all.iter().find(|v| tied(v)) {")
elif m=='first':  # name the first near vertex
    sub(inj,"    match near.vertices.iter().find(|v| tied(v)) {","    match near.vertices.iter().find(|_| near.vertices.iter().any(|v| tied(v))) {")
elif m=='drop':   # refusal dropped
    sub(inj,"        Some(&v) => Outcome::Refuse(","        Some(&v) if false => Outcome::Refuse(")
elif m=='straight': # tier 3 keeps a StraightPair as a tie
    sub(tv,"                    Settled::StraightPair => {}","                    Settled::StraightPair => facts.keep_tie(vertex, crate::TiedVertex { sides: [x.he, y.he], ray: x.dir, across: x.dir, kappa_rel: x.dir.x - x.dir.x, parting: x.dir, arm: x.extent, horn: None }),")
