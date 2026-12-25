mod common { pub mod oracles {
    pub fn volume_slack(m: &topo::MassProperties<f64>, want: f64) -> f64 {
        m.volume_pad + m.surface_area * geom_core::Tol::witness().eps() + 1e-12 * want.abs().max(1.0)
    }
} }
#[path = "/root/wt-head/crates/sweep/tests/an_offset_corner_travels_along_its_held_edge.rs"]
mod rows;
