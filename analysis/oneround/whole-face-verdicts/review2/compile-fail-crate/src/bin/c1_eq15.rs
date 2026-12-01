fn main() {
use topo::boolean::tables::{LumpPosture, eq15_3_lump}; use topo::{BooleanOp, Operand}; let _ = eq15_3_lump(BooleanOp::Union, Operand::A, LumpPosture::Aligned);
}
