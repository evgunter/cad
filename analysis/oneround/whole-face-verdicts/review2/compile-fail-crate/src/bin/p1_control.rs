fn main() {
use topo::boolean::tables::{LumpPosture, eq15_3_lump, lump_keeps_one, surviving_copy, posture_lump}; use topo::{BooleanOp, Operand}; fn with(v: topo::boolean::SameCarrier) { let _ = eq15_3_lump(BooleanOp::Union, Operand::A, v); let _ = lump_keeps_one(BooleanOp::Union, v); let _ = surviving_copy(BooleanOp::Union, v); let _ = posture_lump(BooleanOp::Union, Operand::A, LumpPosture::of(v)); let _: Option<topo::splitting::parallel_face::ParallelFace<f64>> = None; } let _ = with;
}
