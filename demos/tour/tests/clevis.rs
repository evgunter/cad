//! `demo_tour::clevis`'s tests.

mod tests {
    /// The stop builds: the half and its mirror image at the same
    /// closed form, and the bored part at its own.
    #[test]
    fn the_stop_builds_the_mirrored_clevis() {
        let stop = demo_tour::clevis::stop(pncad::geom_core::Tol::witness());
        assert_eq!(stop.bodies.len(), 1, "the bored clevis");
    }
}
