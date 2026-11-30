# M4: the author's corner-lever mutant: both reaches the shortest boundary edge's
p='/home/user/cad/crates/topo/src/splitting/parallel_face.rs'
s=open(p).read(); a="            .reduce(Lever::max)"; assert a in s
s=s.replace(a,"            .reduce(Lever::min)").replace("        Ok(Self { below, above })","        let _ = above;\n        Ok(Self { below, above: below })")
open(p,'w').write(s)
