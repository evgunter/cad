//! `demo_tour::soapdish`'s tests.

mod tests {
    use demo_tour::soapdish::{Closed, dish_of, document, eval, stops, with_count};
    use pncad::document::NodeErrorKind;
    use pncad::geom_core::Tol;

    /// The stop builds, and with it the assertions `soapdish::stops`
    /// makes: the closed forms as first built and after each edit, and
    /// what each edit reuses.
    #[test]
    fn the_dish_follows_both_counts() {
        assert_eq!(stops(Tol::witness()).len(), 1, "one stop");
    }

    /// One slot and one row, the least a person would edit to, make a
    /// dish like any other.
    #[test]
    fn one_slot_and_one_row_are_a_dish() {
        let tol = Tol::witness();
        let recipe = document(4, 2, tol).expect("the dish is written");
        let recipe = with_count(&recipe, "slots", 1, tol).expect("one slot");
        let recipe = with_count(&recipe, "rows", 1, tol).expect("one row");
        let ev = eval(&recipe, None, tol).expect("nothing stops the run");
        let body = dish_of(&recipe, &ev, tol).expect("the dish builds");
        Closed::of(1, 1).holds("one slot, one row", &body);
    }

    /// At 24 slots the pitch is 4.6 mm and a slot 5 mm wide, so the ribs
    /// are used up: each slot runs into the next, and the last one past
    /// the end of the plate, at 110.4 mm of its 110. The plate's profile
    /// refuses, naming that slot by its member, against the outline.
    #[test]
    fn more_slots_than_the_plate_holds_are_refused_by_member() {
        let tol = Tol::witness();
        let recipe = document(4, 2, tol).expect("the dish is written");
        let recipe = with_count(&recipe, "slots", 24, tol).expect("the edit applies");
        let ev = eval(&recipe, None, tol).expect("nothing stops the run");
        let error = ev.node_error(recipe.dish).expect("no dish builds");
        let NodeErrorKind::RepeatedProfile { at, .. } = &error.kind else {
            panic!("the refusal is the repeated slots' own: {:?}", error.kind);
        };
        let k = recipe.doc.var_named("k").expect("the slots' index");
        assert_eq!(
            at.as_slice(),
            [(0, 0, vec![]), (24, 1, vec![(k, 23)])],
            "the outline, and the last slot: {}",
            error.spoken(&recipe.doc, &ev)
        );
    }
}
