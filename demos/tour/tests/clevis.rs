//! `demo_tour::clevis`'s tests.

mod tests {
    /// The stop builds, and with it the assertions `clevis::stop`
    /// makes: the half, its mirror image and the bored part at their
    /// closed forms, and the part symmetric about the mirror plane.
    #[test]
    fn the_stop_builds_the_mirrored_clevis() {
        let stop = demo_tour::clevis::stop(pncad::geom_core::Tol::witness());
        assert_eq!(stop.bodies.len(), 1, "the bored clevis");
    }
}
