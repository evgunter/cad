//! `demo_tour::adapter`'s tests.

mod tests {
    use pncad::geom_core::Tol;

    /// The solid adapter still does not shell. When it does, this goes
    /// red and says what to do with the scene.
    #[test]
    fn the_solid_adapter_does_not_shell() {
        demo_tour::adapter::wall_probe(Tol::witness());
    }
}
