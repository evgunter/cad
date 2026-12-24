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

/// **An offer is for a text that stands where it was typed**, and what the
/// variable it makes starts at.
#[cfg(feature = "app")]
mod standing {
    use crate::common;
    use viewer::app::drive::Driver;
    use viewer::props::SlotValue;
    use viewer::session::{DocSession, NamingEntry, Selection, SessionOp};

    const CREATE: &str = "Create variable";

    fn click(driver: &mut Driver, label: &str) {
        driver
            .click(label, 0)
            .unwrap_or_else(|error| panic!("{label}: {error}\n{}", driver.dump()));
        driver.settle().expect("settles");
    }

    fn enter(driver: &mut Driver, text: &str) {
        if !text.is_empty() {
            driver.type_text(text).expect("types");
        }
        driver
            .key(egui::Key::Enter, egui::Modifiers::NONE)
            .expect("Enter");
        driver.settle().expect("settles");
    }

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

    fn held(session: &DocSession, name: &str) -> Option<SlotValue> {
        let doc = session.committed_doc();
        viewer::props::variable_value(doc, doc.var_named(name)?)
    }

    fn states(driver: &Driver) -> usize {
        driver.session().history().len()
    }

    /// The selected node's slots, as `label: source = value`.
    fn slots(driver: &Driver) -> Vec<String> {
        let Selection::Node(node) = driver.session().selection() else {
            return vec![format!("{:?}", driver.session().selection())];
        };
        viewer::props::slot_rows(driver.session().committed_doc(), *node)
            .into_iter()
            .map(|row| {
                let value = row.value.ok().and_then(|value| value.one());
                format!("{}: {:?} = {value:?}", row.label, row.source)
            })
            .collect()
    }

    /// `t`, made from the rectangle's width, the keyboard in its row.
    fn with_t(label: &str) -> Driver {
        let mut driver = rectangle(label);
        click(&mut driver, "0.01 m");
        enter(&mut driver, "t");
        click(&mut driver, CREATE);
        assert_eq!(
            held(driver.session(), "t"),
            Some(SlotValue::Continuous(0.01))
        );
        driver
    }

    /// Text the person has replaced in a variable's row is not
    /// entered when the offer it raised is taken.
    #[test]
    fn a_variables_replaced_text_is_not_entered() {
        let mut driver = with_t("offer-replaced");
        enter(&mut driver, "gap");
        assert!(driver.shows("create variable gap?"), "{}", driver.dump());
        // Typed over again, and refused for another reason: nothing asks
        // for `gap` now, and its form goes.
        click(&mut driver, "gap");
        enter(&mut driver, "5 mm +");
        assert!(!driver.shows(CREATE), "{}", driver.dump());
        assert_eq!(held(driver.session(), "gap"), None);
        let doc = driver.session().committed_doc();
        let t = doc.var_named("t").expect("t");
        assert!(
            doc.var(t).expect("held").def().defined().is_none(),
            "`gap` was replaced by `5 mm +`, and is not entered: {}",
            driver.dump()
        );
    }

    /// The node goes, and the offer for its field is taken.
    #[test]
    fn an_offer_whose_node_is_gone_enters_nothing() {
        let mut driver = rectangle("offer-gone");
        click(&mut driver, "Extrude");
        enter(&mut driver, "zz");
        assert!(driver.shows("create variable zz?"), "{}", driver.dump());
        while driver
            .session()
            .node_rows()
            .iter()
            .any(|row| format!("{row:?}").contains("Extrude"))
        {
            click(&mut driver, "Undo");
        }
        if driver.shows(CREATE) {
            if driver.shows("scalar") {
                click(&mut driver, "length");
            }
            click(&mut driver, CREATE);
        }
        assert!(
            !driver
                .screen()
                .iter()
                .any(|run| run.text.contains("no such") || run.text.contains("not in")),
            "taking the offer raises no refusal about a node that is gone"
        );
    }

    /// A node made after an undo has the undone node's id, and
    /// is not given the text typed into that one.
    #[test]
    fn an_offer_does_not_reach_a_node_made_since() {
        let mut driver = rectangle("offer-reused");
        click(&mut driver, "Extrude");
        enter(&mut driver, "zz");
        while driver
            .session()
            .node_rows()
            .iter()
            .any(|row| format!("{row:?}").contains("Extrude"))
        {
            click(&mut driver, "Undo");
        }
        click(&mut driver, "Extrude");
        if driver.shows(CREATE) {
            click(&mut driver, "length");
            click(&mut driver, CREATE);
        }
        let made = slots(&driver);
        assert!(
            !made.iter().any(|row| row.contains("zz")),
            "`zz` was typed into the extrude that was undone: {made:#?}"
        );
    }

    /// The name alone over a defined variable, whose number the
    /// new variable takes.
    #[test]
    fn a_name_over_a_defined_variable_changes_nothing_built() {
        let mut driver = with_t("offer-defined");
        enter(&mut driver, "2 * u");
        click(&mut driver, CREATE);
        assert_eq!(
            held(driver.session(), "t"),
            Some(SlotValue::Continuous(0.02))
        );
        let row = driver
            .screen()
            .iter()
            .map(|run| run.text.clone())
            .find(|text| text.starts_with("t = "))
            .expect("t's row");
        click(&mut driver, &row);
        enter(&mut driver, "v");
        assert!(driver.shows("create variable v?"), "{}", driver.dump());
        click(&mut driver, CREATE);
        assert_eq!(
            held(driver.session(), "t"),
            Some(SlotValue::Continuous(0.02))
        );
        assert_eq!(
            held(driver.session(), "v"),
            Some(SlotValue::Continuous(0.02))
        );
    }

    /// Enter over an untouched field writes nothing, and a blur
    /// over standing refused text enters nothing.
    #[test]
    fn an_echo_and_a_blur_write_nothing() {
        let mut driver = rectangle("offer-echo");
        let before = states(&driver);
        click(&mut driver, "0.01 m");
        enter(&mut driver, "");
        assert_eq!(states(&driver), before, "Enter over the value's own echo");
        click(&mut driver, "0.01 m");
        enter(&mut driver, "w");
        click(&mut driver, "Cancel");
        click(&mut driver, "New variable…");
        driver.type_text("w").expect("types");
        click(&mut driver, "length");
        click(&mut driver, CREATE);
        let before = states(&driver);
        click(&mut driver, "w");
        click(&mut driver, "Variables");
        assert_eq!(states(&driver), before, "a blur over the standing text");
        assert!(
            slots(&driver)[2].contains("0.01 m"),
            "not entered: {:?}",
            slots(&driver)
        );
    }

    /// Two refused texts, the first one's name offered last.
    #[test]
    fn two_refused_texts_enter_only_the_one_that_stands() {
        let mut driver = rectangle("offer-two-fields");
        click(&mut driver, "0.01 m");
        enter(&mut driver, "aa");
        click(&mut driver, "0.01 m");
        enter(&mut driver, "bb");
        click(&mut driver, CREATE);
        let after = slots(&driver);
        assert_eq!(
            after.iter().filter(|row| row.contains("bb")).count(),
            1,
            "{after:#?}"
        );
        assert!(!after.iter().any(|row| row.contains("aa")), "{after:#?}");
    }

    /// The pointer rests on Create through a text of two unknown
    /// names: where it is pressed, the next offer's Create stands.
    #[test]
    fn create_stays_under_the_pointer_from_one_offer_to_the_next() {
        let mut driver = rectangle("offer-still");
        click(&mut driver, "0.01 m");
        enter(&mut driver, "a + b");
        click(&mut driver, "length");
        let at = driver.find(CREATE, 0).expect("Create");
        click(&mut driver, CREATE);
        let after = driver.find(CREATE, 0).expect("Create again");
        assert_eq!(at, after, "{}", driver.dump());
    }

    /// What the form asks for each text at a length.
    #[test]
    fn what_each_text_asks() {
        let all = ["length", "angle", "count", "scalar"].as_slice();
        for (text, asks) in [
            ("w", ["length, 0.01 m"].as_slice()),
            ("(w)", &["length, 0.01 m"]),
            ("w / 2", &["length, 0.01 m"]),
            ("20 mm - w", &["length, 0.01 m"]),
            ("30 mm * w", &["scalar, 1"]),
            ("30 mm / w", &["scalar, 1"]),
            ("w + 5 mm * sin(w)", all),
        ] {
            let mut driver = rectangle(&format!("offer-ask-{}", text.len()));
            click(&mut driver, "0.01 m");
            enter(&mut driver, text);
            let asked: Vec<String> = driver
                .screen()
                .iter()
                .map(|run| run.text.clone())
                .filter(|run| {
                    all.iter()
                        .any(|dim| run == dim || run.starts_with(&format!("{dim}, ")))
                })
                .collect();
            assert_eq!(asked, asks, "{text}");
        }
    }

    /// An angle and its unit, by the name alone and in a formula.
    #[test]
    fn an_angle_field_gives_its_number() {
        for text in ["w", "2 * w", "w / 2"] {
            let mut driver = rectangle(&format!("offer-angle-{}", text.len()));
            common::revolve_about_a_side(&mut driver);
            let Some(shown) = driver
                .screen()
                .iter()
                .map(|run| run.text.clone())
                .find(|run| run.ends_with(" pi rad"))
            else {
                panic!("an angle: {}", driver.dump())
            };
            click(&mut driver, &shown);
            enter(&mut driver, text);
            click(&mut driver, CREATE);
            assert!(slots(&driver).iter().any(|row| row.contains('w')), "{text}");
        }
    }

    /// The name alone keeps the value's unit and tolerance.
    #[test]
    fn a_name_alone_keeps_the_values_unit_and_tolerance() {
        use pncad::document::{Dimension, DocEdit, FreeVar, SlotId, VarName};
        let tol = pncad::tolerance::witness();
        for text in ["w", " w ", "(w)"] {
            let mut driver = rectangle(&format!("offer-tolerance-{}", text.len()));
            click(&mut driver, "Extrude");
            enter(&mut driver, "7 mm");
            let Selection::Node(node) = *driver.session().selection() else {
                panic!("the extrude")
            };
            let doc = driver.session().committed_doc();
            let own = doc.slot(node, SlotId::Distance).expect("its value");
            let edit = DocEdit::SetVarDistribution {
                var: own.into(),
                distribution: Some(pncad::document::Distribution::Band {
                    lo: -0.001,
                    hi: 0.002,
                }),
            };
            let doc = pncad::document::apply(doc, &edit, tol).expect("a band").doc;
            let was = doc.var(own).expect("held").def().clone();
            let mut session = DocSession::inline(doc, tol);
            let out = session.perform(SessionOp::DeclareInto {
                name: VarName::from_static("w"),
                value: FreeVar::continuous(Dimension::Length, 0.007),
                entry: NamingEntry::Slot {
                    node,
                    slot: SlotId::Distance,
                    text: text.to_owned(),
                },
            });
            assert!(out.refusal.is_none(), "{:?}", out.refusal);
            let doc = session.committed_doc();
            let w = doc.var_named("w").expect("w");
            let now = doc.var(w).expect("held").def();
            assert_eq!(*now, was, "{text:?}");
        }
    }

    /// A variable's row keeps the text it refused, with why under it, as
    /// any value field does: Enter over it enters it once the name exists,
    /// and Escape puts back the value.
    #[test]
    fn a_variables_row_keeps_the_text_it_refused() {
        let mut driver = with_t("row-keeps");
        enter(&mut driver, "gap");
        assert!(driver.shows("gap"), "{}", driver.dump());
        click(&mut driver, "Cancel");
        assert!(driver.shows("gap"), "it stands: {}", driver.dump());
        driver
            .key(egui::Key::Escape, egui::Modifiers::NONE)
            .expect("Escape");
        driver.settle().expect("settles");
        assert!(!driver.shows("gap"), "put back: {}", driver.dump());
        click(&mut driver, "0.01");
        enter(&mut driver, "2 deg");
        assert!(
            driver.shows("2 deg"),
            "another dimension: {}",
            driver.dump()
        );
        click(&mut driver, "2 deg");
        enter(&mut driver, "0.02");
        assert!(!driver.shows("2 deg"), "typed over: {}", driver.dump());
        assert_eq!(
            held(driver.session(), "t"),
            Some(SlotValue::Continuous(0.02))
        );
    }

    /// `SessionOp` is a public door: an entry that does not read the name
    /// is refused, and does not stop the app.
    #[test]
    fn a_variable_entry_that_reads_no_variable_is_refused() {
        let driver = with_t("offer-panic");
        let t = driver.session().committed_doc().var_named("t").expect("t");
        let mut session = DocSession::inline(
            driver.session().committed_doc().clone(),
            pncad::tolerance::witness(),
        );
        let out = session.perform(SessionOp::DeclareInto {
            name: pncad::document::VarName::from_static("gap"),
            value: pncad::document::FreeVar::continuous(pncad::document::Dimension::Length, 0.005),
            entry: NamingEntry::Variable {
                var: t,
                text: "5 mm".to_owned(),
            },
        });
        assert!(
            matches!(
                out.refusal,
                Some(viewer::session::Refusal::EntryReadsNoVariable { .. })
            ),
            "{:?}",
            out.refusal
        );
        assert_eq!(held(&session, "gap"), None, "neither is written");
    }

    fn escape(driver: &mut Driver) {
        driver
            .key(egui::Key::Escape, egui::Modifiers::NONE)
            .expect("Escape");
        driver.settle().expect("settles");
    }

    /// Presses the form's Create, picking a length where it asks.
    fn create(driver: &mut Driver) {
        if driver.shows("scalar") {
            let nth = driver
                .screen()
                .iter()
                .filter(|run| run.text == "length")
                .count()
                - 1;
            driver.click("length", nth).expect("the form's length");
            driver.settle().expect("settles");
        }
        click(driver, CREATE);
    }

    /// How the variable `name` is defined, where it is.
    fn defined(driver: &Driver, name: &str) -> bool {
        let doc = driver.session().committed_doc();
        let var = doc.var_named(name).expect("declared");
        doc.var(var).expect("held").def().defined().is_some()
    }

    /// Escape in the field closes the form its text opened, in a value's
    /// field and in a variable's row, and nothing is declared or entered.
    #[test]
    fn escape_ends_the_offer() {
        let mut driver = rectangle("offer-escape-slot");
        click(&mut driver, "0.01 m");
        enter(&mut driver, "gap");
        escape(&mut driver);
        assert!(!driver.shows(CREATE), "{}", driver.dump());
        assert_eq!(held(driver.session(), "gap"), None);
        assert!(
            !slots(&driver).iter().any(|row| row.contains("gap")),
            "{:?}",
            slots(&driver)
        );

        let mut driver = with_t("offer-escape-row");
        enter(&mut driver, "gap");
        escape(&mut driver);
        assert!(!driver.shows(CREATE), "{}", driver.dump());
        assert_eq!(held(driver.session(), "gap"), None);
        assert!(!defined(&driver, "t"), "{}", driver.dump());
    }

    /// `t`, and an extrude of the rectangle whose distance refused `gap`.
    fn with_t_and_gap(label: &str) -> (Driver, pncad::document::RecipeNodeId) {
        let mut driver = with_t(label);
        click(&mut driver, "Extrude");
        enter(&mut driver, "gap");
        let Selection::Node(extrude) = *driver.session().selection() else {
            panic!("the extrude")
        };
        assert!(driver.shows("create variable gap?"), "{}", driver.dump());
        (driver, extrude)
    }

    fn sources(driver: &Driver, node: pncad::document::RecipeNodeId) -> Vec<String> {
        viewer::props::slot_rows(driver.session().committed_doc(), node)
            .into_iter()
            .map(|row| format!("{:?}", row.source))
            .collect()
    }

    /// The same text refused in a value's field and then in a variable's
    /// row is entered where it was refused last.
    #[test]
    fn one_text_at_two_fields_is_entered_in_the_last() {
        let (mut driver, extrude) = with_t_and_gap("offer-same-text");
        click(&mut driver, "0.01");
        enter(&mut driver, "gap");
        click(&mut driver, CREATE);
        assert!(defined(&driver, "t"), "{}", driver.dump());
        let rows = sources(&driver, extrude);
        assert!(!rows.iter().any(|row| row.contains("gap")), "{rows:?}");
    }

    /// Another field refused for a reason that offers nothing leaves the
    /// standing offer where it was, and keeps its own text.
    #[test]
    fn a_second_field_refused_leaves_the_first_ones_offer() {
        let (mut driver, extrude) = with_t_and_gap("offer-second-field");
        click(&mut driver, "0.01");
        enter(&mut driver, "5 deg");
        click(&mut driver, CREATE);
        assert!(!defined(&driver, "t"), "{}", driver.dump());
        let rows = sources(&driver, extrude);
        assert!(rows.iter().any(|row| row.contains("gap")), "{rows:?}");
        assert!(driver.shows("5 deg"), "it stands: {}", driver.dump());
    }

    /// **A variable's row goes with the name an Undo takes off it**, the
    /// value's own variable staying: the text refused in the row is not
    /// entered in the value it was once a row of, and nothing built moves.
    #[test]
    fn an_offer_whose_row_is_undone_enters_nothing() {
        let mut driver = with_t("offer-row-undone");
        enter(&mut driver, "gap");
        click(&mut driver, "Undo");
        assert_eq!(held(driver.session(), "t"), None, "premise: `t` is undone");
        let was = slots(&driver);
        if driver.shows(CREATE) {
            create(&mut driver);
        }
        let now = slots(&driver);
        assert_eq!(
            now,
            was,
            "`gap` was typed in the row of `t`, which is gone: {}",
            driver.dump()
        );
    }

    /// The text a row refused is said to go with the row, as a node's is.
    #[test]
    fn a_rows_text_undone_away_is_said() {
        let mut driver = with_t("offer-row-undone-said");
        enter(&mut driver, "gap");
        click(&mut driver, "Undo");
        assert_eq!(held(driver.session(), "t"), None, "premise: `t` is undone");
        assert!(driver.dump().contains("discarded"), "{}", driver.dump());
    }

    /// A variable declared on its own, its row's text refused, and undone
    /// away: said, and entered nowhere.
    #[test]
    fn an_offer_whose_own_variable_is_undone_enters_nothing() {
        let mut driver = rectangle("offer-own-var-undone");
        click(&mut driver, "New variable…");
        enter(&mut driver, "u");
        create(&mut driver);
        assert!(held(driver.session(), "u").is_some(), "{}", driver.dump());
        enter(&mut driver, "gap");
        assert!(driver.shows("gap"), "{}", driver.dump());
        click(&mut driver, "Undo");
        assert_eq!(held(driver.session(), "u"), None, "premise");
        assert!(driver.dump().contains("discarded"), "{}", driver.dump());
        let was = slots(&driver);
        if driver.shows(CREATE) {
            create(&mut driver);
        }
        assert_eq!(slots(&driver), was);
    }

    /// A form the person typed another name in is their own: it stays as
    /// the text that opened it goes, and enters nothing.
    #[test]
    fn a_form_of_the_persons_own_name_outlives_the_text() {
        let mut driver = with_t("offer-own-name");
        enter(&mut driver, "gap");
        // The first `gap` is the row's text, the last the form's name.
        let nth = (driver.screen().iter())
            .filter(|run| run.text == "gap")
            .count();
        driver.click("gap", nth - 1).expect("the form's name");
        driver
            .key(egui::Key::A, egui::Modifiers::COMMAND)
            .expect("selects it all");
        driver.type_text("hop").expect("types");
        driver.settle().expect("settles");
        assert!(!driver.shows("create variable gap?"), "{}", driver.dump());
        click(&mut driver, "gap");
        escape(&mut driver);
        assert!(!driver.shows("gap"), "put back: {}", driver.dump());
        assert!(driver.shows("hop"), "{}", driver.dump());
        create(&mut driver);
        assert!(held(driver.session(), "hop").is_some());
        assert!(!defined(&driver, "t"), "{}", driver.dump());
    }

    /// The question "create variable gap?" goes with the text that asked
    /// it: put back by Escape, or gone with its field.
    #[test]
    fn the_question_goes_with_its_text() {
        let mut still = Vec::new();
        for way in ["Escape", "Undo", "another selection"] {
            let mut driver = with_t(&format!("offer-question-{}", way.len()));
            if way == "another selection" {
                click(&mut driver, "0.01 m");
                enter(&mut driver, "gap");
                assert!(driver.shows("create variable gap?"));
                click(&mut driver, "0.01");
            } else {
                enter(&mut driver, "gap");
                assert!(driver.shows("create variable gap?"));
                match way {
                    "Escape" => escape(&mut driver),
                    _ => click(&mut driver, "Undo"),
                }
            }
            if driver.shows("create variable gap?") {
                still.push(way);
            }
        }
        assert!(still.is_empty(), "still asked after: {still:?}");
    }

    /// Text standing in a node's field survives another node selected: the
    /// offer enters it there, in one step, or, where the document would
    /// refuse it still, says that it was not entered.
    #[test]
    fn an_offer_of_a_field_not_shown_enters_it_there() {
        for (text, now) in [("zz", true), ("zz + 2", false)] {
            let mut driver = rectangle(&format!("offer-unseen-{}", text.len()));
            click(&mut driver, "Extrude");
            enter(&mut driver, text);
            let Selection::Node(extrude) = *driver.session().selection() else {
                panic!("the extrude")
            };
            let before = states(&driver);
            click(&mut driver, "Profile 1");
            assert_ne!(
                *driver.session().selection(),
                Selection::Node(extrude),
                "premise"
            );
            create(&mut driver);
            let doc = driver.session().committed_doc();
            let rows: Vec<String> = viewer::props::slot_rows(doc, extrude)
                .into_iter()
                .map(|row| format!("{:?}", row.source))
                .collect();
            assert_eq!(rows.iter().any(|row| row.contains("zz")), now, "{rows:?}");
            assert_eq!(states(&driver), before + 1, "{text}");
            assert_eq!(driver.dump().contains("was not entered"), !now, "{text}");
        }
    }

    /// A new document takes the offer with it.
    #[test]
    fn a_replaced_document_ends_the_offer() {
        let mut driver = with_t("offer-replaced-doc");
        enter(&mut driver, "gap");
        let path = common::tempdir("offer-replaced-doc-file").join("doc.pncad");
        driver.save(&path).expect("saves");
        driver.open(&path).expect("opens");
        driver.settle().expect("settles");
        assert!(!driver.shows("create variable gap?"), "{}", driver.dump());
        if driver.shows(CREATE) {
            create(&mut driver);
        }
        assert!(!defined(&driver, "t"));
    }

    /// Every reason a row can refuse text for keeps it, says why once, and
    /// ends with a value that lands.
    #[test]
    fn a_row_says_each_reason_once() {
        for text in ["5 deg", "t", "t + 1 mm", "5 mm +", "gap", "3", "gap + 2"] {
            let mut driver = with_t(&format!("row-reasons-{}", text.len()));
            enter(&mut driver, text);
            let runs: Vec<String> = driver.screen().iter().map(|run| run.text.clone()).collect();
            assert!(!defined(&driver, "t"), "{text}");
            let shown = runs.iter().filter(|run| *run == text).count();
            if text != "3" {
                assert!(shown >= 1, "{text} stands: {runs:?}");
            }
            let mut long: Vec<&String> = runs.iter().filter(|run| run.len() > 25).collect();
            long.sort();
            let all = long.len();
            long.dedup();
            assert_eq!(long.len(), all, "{text}: said twice");
            escape(&mut driver);
            let value = if text == "3" { 3.0 } else { 0.01 };
            assert_eq!(
                held(driver.session(), "t"),
                Some(SlotValue::Continuous(value)),
                "{text}"
            );
            assert!(
                driver
                    .screen()
                    .iter()
                    .any(|run| run.text == format!("{value}")),
                "{text} put back: {}",
                driver.dump()
            );
        }
    }

    /// One press over a driven value and a defined variable is one step,
    /// which one Undo takes back whole.
    #[test]
    fn one_undo_takes_back_the_variable_and_its_entry() {
        let mut driver = with_t("offer-one-undo");
        let slots_was = slots(&driver);
        // The width, driven by `t`.
        let before = states(&driver);
        click(&mut driver, "0.01 m");
        enter(&mut driver, "v");
        click(&mut driver, CREATE);
        assert_eq!(
            held(driver.session(), "v"),
            Some(SlotValue::Continuous(0.01))
        );
        assert_eq!(states(&driver), before + 1, "one step");
        click(&mut driver, "Undo");
        assert_eq!(held(driver.session(), "v"), None);
        assert_eq!(slots(&driver), slots_was);
        assert_eq!(
            held(driver.session(), "t"),
            Some(SlotValue::Continuous(0.01))
        );
    }

    /// The refusal of an entry that reads no variable, in full.
    #[test]
    fn the_entry_refusal_is_said_in_words() {
        let driver = with_t("offer-words");
        let doc = driver.session().committed_doc().clone();
        let t = doc.var_named("t").expect("t");
        for text in [
            "5 mm",
            "t",
            "",
            "(",
            "5 mm + 1 mm",
            "5 deg",
            "gap2",
            "0 * gap",
        ] {
            let mut session = DocSession::inline(doc.clone(), pncad::tolerance::witness());
            let out = session.perform(SessionOp::DeclareInto {
                name: pncad::document::VarName::from_static("gap"),
                value: pncad::document::FreeVar::continuous(
                    pncad::document::Dimension::Length,
                    0.005,
                ),
                entry: NamingEntry::Variable {
                    var: t,
                    text: text.to_owned(),
                },
            });
            if text != "0 * gap" {
                assert!(out.refusal.is_some(), "{text}");
                assert_eq!(held(&session, "gap"), None, "{text}: nothing is written");
            }
        }
    }
}
