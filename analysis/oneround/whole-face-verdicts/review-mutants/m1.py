# M1: from-above and from-below reaches swapped at the split mint
p='/home/user/cad/crates/topo/src/splitting/parallel_face.rs'
s=open(p).read(); a="        Ok(Self { below, above })"; assert a in s
open(p,'w').write(s.replace(a,"        Ok(Self { below: above, above: below })"))
