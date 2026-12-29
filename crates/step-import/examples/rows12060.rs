//! The PR's own rows, built alone so that a mutant of `topo` runs them quickly.
#![allow(warnings, clippy::all, clippy::pedantic)]
#[cfg(test)]
mod common {
    pub mod oracles {
        pub fn volume_slack(m: &topo::MassProperties<f64>, want: f64) -> f64 {
            m.volume_pad + m.surface_area * geom_core::Tol::witness().eps() + 1e-12 * want.abs().max(1.0)
        }
    }
    pub fn own_import_options() -> step_import::ImportOptions { step_import::ImportOptions::default() }
}
#[cfg(test)]
#[path = "../../sweep/tests/a_flat_across_a_rod_joint_moves_along_its_loops.rs"]
mod joint;
#[cfg(test)]
#[path = "../tests/a_rod_joint_read_back_moves_its_flat.rs"]
mod back;
#[cfg(test)]
#[path = "../../sweep/tests/an_offset_corner_travels_along_its_held_edge.rs"]
mod held;
fn main() {}
