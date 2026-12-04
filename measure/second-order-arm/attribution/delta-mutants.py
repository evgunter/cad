import sys
M={
 'nodirneg':('crates/topo/src/rest_facts.rs',"tie.parting_dir = turned(tie.parting_dir);","tie.parting_dir = map.transform_vec(tie.parting_dir);"),
 'noswap':('crates/topo/src/rest_facts.rs',"tie.sides = [mate(b)?, mate(a)?];\n                    tie.edges = [tie.edges[1], tie.edges[0]];","tie.sides = [mate(a)?, mate(b)?];"),
 'norun':('crates/topo/src/injective.rs',"        return EndRead::Never;\n    };\n    let mut carried","        return EndRead::Undecided;\n    };\n    let mut carried"),
 'noexit':('crates/topo/src/injective.rs',".and_then(|f| f.ties.get(v))\n                .is_some_and(Vec::is_empty)",".and_then(|f| f.ties.get(v))\n                .is_some_and(|_| false)"),
}
for m in sys.argv[1:]:
    p,o,n=M[m]; s=open(p).read(); assert s.count(o)==1,(m,s.count(o)); open(p,'w').write(s.replace(o,n))
