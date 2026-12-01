fn main() {
use topo::BooleanOp; use topo::boolean::tables::lump_keeps_one; let _ = lump_keeps_one(BooleanOp::Union, geom_brep::CarrierRelation::SameOriented);
}
