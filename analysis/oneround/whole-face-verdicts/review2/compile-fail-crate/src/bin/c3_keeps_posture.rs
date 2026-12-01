fn main() {
use topo::BooleanOp; use topo::boolean::tables::{LumpPosture, lump_keeps_one}; let _ = lump_keeps_one(BooleanOp::Union, LumpPosture::Aligned);
}
