fn main() {
use topo::BooleanOp; use topo::boolean::tables::{LumpPosture, surviving_copy}; let _ = surviving_copy(BooleanOp::Union, LumpPosture::Aligned);
}
