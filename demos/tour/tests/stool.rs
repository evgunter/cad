//! `demo_tour::stool`'s tests.

mod tests {
    use demo_tour::stool::stop;
    use pncad::geom_core::Tol;

    /// The stop builds, and with it the assertions `stool::stop` makes:
    /// the closed forms of the seat, a leg and the whole stool, where each
    /// leg meets its screw's hole, and where its foot stands, as first built and after each edit.
    #[test]
    fn the_stool_follows_its_screw_and_its_legs() {
        assert_eq!(stop(Tol::witness()).bodies.len(), 1, "one body");
    }
}
