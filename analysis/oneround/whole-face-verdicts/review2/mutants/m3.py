# M3 (first review's): a straddle served as its Zero
from lib import *
sub(PF, "        NormalAlignment::Parallel(lower) => Err(geom_core::k_stats::straddle(", "        NormalAlignment::Parallel(lower) => Ok(FaceAlignment::Parallel(ParallelFace { normal: lower })),\n        #[allow(unreachable_patterns)]\n        NormalAlignment::Parallel(lower) => Err(geom_core::k_stats::straddle(")
