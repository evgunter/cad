//! REVIEW PROBE 12187: main's and the PR's own rows, in a binary of their own.
#![allow(dead_code, unused)]
mod common {
    #[path = "../../../../crates/sweep/tests/common/approx.rs"]
    pub mod approx;
    #[path = "../../../../crates/sweep/tests/common/oracles.rs"]
    pub mod oracles;
    use geom_core::Point2;
    pub fn bulge(a: Point2<f64>, b: Point2<f64>, c: Point2<f64>) -> f64 {
        let (u, v) = (a - c, b - c);
        (u.perp_dot(v).atan2(u.dot(v)) / 4.0).tan()
    }
}
#[path = "../../../crates/sweep/tests/a_cone_cavitys_cap_holds_across_its_hyperbola.rs"]
mod a_cone_cavitys_cap_holds_across_its_hyperbola;
#[path = "../../../crates/sweep/tests/an_opened_face_is_no_wall.rs"]
mod an_opened_face_is_no_wall;
#[path = "../../../crates/sweep/tests/sf2b_r2_probes.rs"]
mod sf2b_r2_probes;
