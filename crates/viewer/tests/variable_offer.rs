//! **Taking the offer of a refused name joins the field that asked**:
//! text typed into a value field names a variable the document does not
//! hold, the Variables pane offers to create it, and the press declares
//! it and enters the text, as one undo step. Driven through the chrome.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

test_utils::loud_skip_marker!(
    feature = "app",
    row = app_lane_skipped_no_variable_offer_coverage_here,
    absent = "coverage of the offer to create a variable",
);

#[cfg(feature = "app")]
mod driven {
    use crate::common;
    use pncad::document::SlotId;
    use viewer::app::drive::Driver;
    use viewer::props::{SlotRow, SlotValue};
    use viewer::session::Selection;

    const CREATE: &str = "Create variable";

    fn click(driver: &mut Driver, label: &str) {
        driver
            .click(label, 0)
            .unwrap_or_else(|error| panic!("{label}: {error}\n{}", driver.dump()));
        driver.settle().expect("settles");
    }

    fn enter(driver: &mut Driver, text: &str) {
        driver.type_text(text).expect("types");
        driver
            .key(egui::Key::Enter, egui::Modifiers::NONE)
            .expect("Enter");
        driver.settle().expect("settles");
    }

    /// A rectangle drawn on a new profile, its editor open.
    fn rectangle(label: &str) -> Driver {
        let mut driver = Driver::start(
            common::tempdir(label).join("prefs.toml"),
            pncad::tolerance::witness(),
        )
        .expect("the app starts");
        for press in ["Add", "New profile", "Add rectangle loop"] {
            click(&mut driver, press);
        }
        driver
    }

    /// The keyboard in the profile's field reading `shown`, or in the
    /// distance of an extrude made of it, which takes it as it is made.
    fn open(driver: &mut Driver, what: &str, shown: &str) {
        if what == "extrude" {
            click(driver, "Extrude");
            assert!(driver.shows(shown), "{}", driver.dump());
        } else {
            click(driver, shown);
        }
    }

    /// The selected node's row of the slot labelled `label`.
    fn row(driver: &Driver, label: &str) -> SlotRow {
        let doc = driver.session().committed_doc();
        let Selection::Node(node) = driver.session().selection() else {
            panic!("a node is selected: {:?}", driver.session().selection());
        };
        viewer::props::slot_rows(doc, *node)
            .into_iter()
            .find(|row| match row.slot {
                SlotId::Profile { arg, .. } => arg.label() == label,
                _ => row.label == label,
            })
            .expect("the slot")
    }

    fn reads(driver: &Driver, label: &str) -> (Option<String>, f64) {
        let row = row(driver, label);
        let value = row.value.ok().and_then(|value| value.one());
        (row.source, value.expect("one value").as_f64())
    }

    fn held(driver: &Driver, name: &str) -> Option<SlotValue> {
        let doc = driver.session().committed_doc();
        viewer::props::variable_value(doc, doc.var_named(name)?)
    }

    fn states(driver: &Driver) -> usize {
        driver.session().history().len()
    }

    /// The name alone: nothing is asked, the variable starts at the
    /// field's number and the field reads it, at a profile's held
    /// argument as at a node's own value. The variable then moves the
    /// field, and one undo takes the whole taking back.
    #[test]
    fn a_name_typed_into_a_field_is_joined_to_it() {
        for (what, field, shown) in [
            ("profile", "width", "0.01 m"),
            ("extrude", "distance", "0.003 m"),
        ] {
            let mut driver = rectangle(&format!("offer-name-{what}"));
            open(&mut driver, what, shown);
            let (literal, was) = reads(&driver, field);
            let before = states(&driver);
            enter(&mut driver, "w");
            assert!(driver.shows("create variable w?"), "{}", driver.dump());
            assert!(!driver.shows("scalar"), "{what}: the field decides");
            click(&mut driver, CREATE);
            assert_eq!(reads(&driver, field), (Some("w".to_owned()), was), "{what}");
            assert_eq!(held(&driver, "w"), Some(SlotValue::Continuous(was)));
            assert_eq!(states(&driver), before + 1, "{what}: one undo step");
            // The keyboard is in the new variable's value.
            enter(&mut driver, "0.08");
            assert_eq!(reads(&driver, field).1, 0.08, "{what}: the field follows");
            click(&mut driver, "Undo");
            click(&mut driver, "Undo");
            assert_eq!(reads(&driver, field), (literal, was), "{what}: undone");
            assert_eq!(held(&driver, "w"), None, "{what}: undone");
        }
    }

    /// Text that is more than the name is asked about only where it does
    /// not decide the dimension, and a factor in it starts at one.
    #[test]
    fn a_text_that_decides_the_dimension_is_not_asked_about() {
        // The text, the dimension it decides, and what the variable and
        // the field then hold.
        for (text, decided, starts, field) in [
            ("2 * w", "length, 0.01 m", 0.01, 0.02),
            ("w + 5 mm", "length, 0.01 m", 0.01, 0.015),
            ("30 mm * sin(w)", "angle, 0 pi rad", 0.0, 0.0),
        ] {
            let mut driver = rectangle(&format!("offer-text-{}", text.len()));
            let before = states(&driver);
            click(&mut driver, "0.01 m");
            enter(&mut driver, text);
            assert!(driver.shows(decided), "{text}: {}", driver.dump());
            assert!(!driver.shows("scalar"), "{text}: nothing is asked");
            click(&mut driver, CREATE);
            assert_eq!(held(&driver, "w"), Some(SlotValue::Continuous(starts)));
            assert_eq!(reads(&driver, "width").1, field, "{text}");
            assert_eq!(states(&driver), before + 1, "{text}: one undo step");
        }
    }

    /// Two names the document does not hold: the first cannot be decided
    /// while the second is unknown, so it is asked for; its text is then
    /// entered again, and the second offered, decided by the first.
    #[test]
    fn a_text_of_two_unknown_names_is_offered_one_after_the_other() {
        let mut driver = rectangle("offer-two");
        click(&mut driver, "0.01 m");
        enter(&mut driver, "a + b");
        assert!(driver.shows("create variable a?"), "{}", driver.dump());
        click(&mut driver, "length");
        click(&mut driver, CREATE);
        assert!(driver.shows("create variable b?"), "{}", driver.dump());
        assert!(!driver.shows("scalar"), "the first decides the second");
        click(&mut driver, CREATE);
        assert_eq!(
            reads(&driver, "width"),
            (Some("a + b".to_owned()), 0.02),
            "each a length, so each at the field's number"
        );
    }

    /// A text refused for a second reason once its name exists stays in
    /// its field, with that reason under it, at a profile's argument and
    /// at a node's own value.
    #[test]
    fn a_text_still_refused_stays_with_its_reason() {
        for (what, shown) in [("profile", "0.01 m"), ("extrude", "0.003 m")] {
            let mut driver = rectangle(&format!("offer-second-{what}"));
            open(&mut driver, what, shown);
            enter(&mut driver, "w + 2");
            click(&mut driver, "length");
            click(&mut driver, CREATE);
            assert!(held(&driver, "w").is_some(), "{what}: declared");
            assert!(driver.shows("w + 2"), "{what}: {}", driver.dump());
            says(&driver, "cannot apply `add` to length and count");
        }
        // Read, and of a dimension the field does not take.
        let mut driver = rectangle("offer-second-area");
        open(&mut driver, "extrude", "0.003 m");
        enter(&mut driver, "w * 2 deg");
        click(&mut driver, "scalar");
        click(&mut driver, CREATE);
        assert!(driver.shows("w * 2 deg"), "{}", driver.dump());
        says(&driver, "angle");
    }

    /// Some line on the screen says `words`.
    fn says(driver: &Driver, words: &str) {
        assert!(
            driver.screen().iter().any(|run| run.text.contains(words)),
            "{words}: {}",
            driver.dump()
        );
    }

    /// A variable's own row asks as a value does: the variable typed over
    /// is defined by the one its text named, which starts at its value.
    #[test]
    fn a_name_typed_into_a_variables_row_defines_it() {
        let mut driver = rectangle("offer-variable");
        click(&mut driver, "0.01 m");
        enter(&mut driver, "t");
        click(&mut driver, CREATE);
        let before = states(&driver);
        // The keyboard is in `t`'s own row.
        enter(&mut driver, "gap");
        assert!(driver.shows("create variable gap?"), "{}", driver.dump());
        assert!(!driver.shows("scalar"), "the row decides");
        click(&mut driver, CREATE);
        assert_eq!(held(&driver, "gap"), Some(SlotValue::Continuous(0.01)));
        assert_eq!(states(&driver), before + 1, "one undo step");
        enter(&mut driver, "0.05");
        assert_eq!(held(&driver, "t"), Some(SlotValue::Continuous(0.05)));
        assert_eq!(reads(&driver, "width").1, 0.05);
    }

    /// Text that stands in its field un-entered, and that the document
    /// has come to admit another way, is entered by Enter, typed again
    /// or not.
    #[test]
    fn enter_enters_the_text_that_stands_in_a_field() {
        for (what, retyped) in [("again", "w"), ("as it stands", "")] {
            let mut driver = rectangle(&format!("offer-enter-{}", retyped.len()));
            click(&mut driver, "0.01 m");
            enter(&mut driver, "w");
            click(&mut driver, "Cancel");
            click(&mut driver, "New variable…");
            driver.type_text("w").expect("types");
            click(&mut driver, "length");
            click(&mut driver, CREATE);
            enter(&mut driver, "0.07");
            assert_eq!(reads(&driver, "width").1, 0.01, "{what}: not entered yet");
            click(&mut driver, "w");
            if !retyped.is_empty() {
                driver.type_text(retyped).expect("types");
            }
            driver
                .key(egui::Key::Enter, egui::Modifiers::NONE)
                .expect("Enter");
            driver.settle().expect("settles");
            assert_eq!(
                reads(&driver, "width"),
                (Some("w".to_owned()), 0.07),
                "{what}"
            );
        }
    }

    /// Enter in a one-field form presses its commit, where the commit
    /// would take the press, and changes nothing where it would not.
    #[test]
    fn enter_commits_a_one_field_form() {
        let mut driver = rectangle("offer-forms");
        click(&mut driver, "New variable…");
        enter(&mut driver, "t");
        assert_eq!(held(&driver, "t"), None, "no dimension is picked");
        click(&mut driver, "length");
        click(&mut driver, "t");
        enter(&mut driver, "");
        assert_eq!(held(&driver, "t"), Some(SlotValue::Continuous(0.0)));

        click(&mut driver, "New…");
        enter(&mut driver, "");
        assert!(!driver.session().node_rows().is_empty(), "no name, no file");
        click(&mut driver, "document name");
        enter(&mut driver, "bracket");
        click(&mut driver, "Create it");
        assert!(driver.session().node_rows().is_empty(), "a new document");
        assert!(driver.shows("bracket"), "{}", driver.dump());
    }
}
