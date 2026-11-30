# M3: a straddle served as its Zero
p='/home/user/cad/crates/topo/src/splitting/parallel_face.rs'
s=open(p).read(); a="        NormalAlignment::Parallel(lower) => Err(geom_core::k_stats::straddle("; assert a in s
s=s.replace(a,"        NormalAlignment::Parallel(lower) => Ok(FaceAlignment::Parallel(ParallelFace { normal: lower })),\n        #[allow(unreachable_patterns)]\n        NormalAlignment::Parallel(lower) => Err(geom_core::k_stats::straddle(")
open(p,'w').write(s)
