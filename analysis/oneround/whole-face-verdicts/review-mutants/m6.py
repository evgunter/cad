# M6: the definite (clear) sign read from above only: the below check dropped
p='/home/user/cad/crates/topo/src/splitting/parallel_face.rs'
s=open(p).read(); a="        NormalAlignment::Oblique(upper) => upper,"; assert a in s
open(p,'w').write(s.replace(a,"        NormalAlignment::Oblique(upper) => return Ok(FaceAlignment::Oblique(upper)),"))
