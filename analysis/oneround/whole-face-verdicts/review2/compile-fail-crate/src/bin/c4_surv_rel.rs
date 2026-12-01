fn main() {
use topo::BooleanOp; use topo::boolean::tables::surviving_copy; let _ = surviving_copy(BooleanOp::Union, geom_brep::CarrierRelation::SameOriented);
}
