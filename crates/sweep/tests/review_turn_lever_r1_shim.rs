//! The unit's head: the reach's two bounds.
pub fn lever(
    body: &topo::Body<f64>,
    edge: topo::EdgeKey,
    band: geom_core::Band,
) -> (f64, Option<f64>) {
    let read = topo::edge_wedge_reach(body, edge, band).unwrap();
    let bounds = read.bounds();
    (
        bounds.below().length(),
        bounds.above().map(geom_core::Lever::length),
    )
}
