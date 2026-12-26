//! `demo_tour::soapdish`'s tests.

mod tests {
    /// The stops build, and with them the assertions `soapdish::stops`
    /// makes: the closed forms at every pair of counts, what the second
    /// edit reuses, and the refusal of slots that run together.
    #[test]
    fn the_stops_follow_both_counts() {
        let stops = demo_tour::soapdish::stops(pncad::geom_core::Tol::witness());
        assert_eq!(stops.len(), 2, "the dish as built, and after both edits");
    }
}
