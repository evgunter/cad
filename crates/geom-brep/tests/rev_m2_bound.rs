//! Review probe: which scalars read a curved face. `Sym<Dual64>` does not
//! compile here, on a cylinder as on a spheroid; the base's bound was `Decide`.
fn reads<T: geom_brep::props::EdgeRule>() {}
#[test]
fn bound() {
    reads::<f64>();
    reads::<geom_core::Interval>();
    reads::<geom_core::Sym<geom_core::Interval>>();
    reads::<geom_core::Dual64>();
    reads::<geom_core::DualInterval>();
    // Does not compile, which is the finding: `Sym<Dual<f64>>` is not `Certifies`.
    reads::<geom_core::Sym<geom_core::Dual64>>();
}
