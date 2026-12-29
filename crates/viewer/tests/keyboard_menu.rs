//! **A menu by the keyboard, and a tool's commit after it**
//! (`crates/viewer/README.md`, the keyboard's rules): `Tab` reaches a
//! menu's first entry first, an entry picked by a key closes the menu, and
//! a press that settles what a commit waited for hands it the keyboard.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

test_utils::loud_skip_marker!(
    feature = "app",
    row = app_lane_skipped_no_keyboard_menu_coverage_here,
    absent = "coverage of menus by the keyboard",
);

#[cfg(feature = "app")]
mod driven {
    use crate::common;
    use egui::{Key, Modifiers, Vec2};
    use viewer::app::drive::Driver;

    /// Every menu of the toolbar and its first entry that can be pressed:
    /// `Add part…` cannot, in a document of no file.
    const MENUS: [(&str, &str); 5] = [
        ("Add", "New profile"),
        ("Combine", "Boolean tool…"),
        ("Reshape", "Blend tool…"),
        ("Assemble", "Place…"),
        ("Require", "Assertion tool…"),
    ];

    fn started(
        label: &str,
        document: Option<pncad::document::Doc<pncad::document::ProfileProgram>>,
    ) -> Driver {
        let prefs = common::tempdir(label).join("prefs.toml");
        let mut d =
            Driver::start_on(prefs, pncad::tolerance::witness(), document).expect("the app starts");
        d.resize(Vec2::new(1400.0, 1000.0));
        d.settle().expect("settles");
        d
    }

    fn click(d: &mut Driver, label: &str) {
        d.click(label, 0)
            .unwrap_or_else(|error| panic!("{label}: {error}\n{}", d.dump()));
        d.settle().expect("settles");
    }

    fn key(d: &mut Driver, key: Key) {
        d.key(key, Modifiers::NONE).expect("pressed");
        d.settle().expect("settles");
    }

    /// `label` given the keyboard by `Tab`, and pressed with `Enter`.
    fn press(d: &mut Driver, label: &str) {
        for _ in 0..90 {
            if d.focused().as_deref() == Some(label) {
                key(d, Key::Enter);
                return;
            }
            for pressed in [true, false] {
                d.step(vec![egui::Event::Key {
                    key: Key::Tab,
                    physical_key: None,
                    pressed,
                    repeat: false,
                    modifiers: Modifiers::NONE,
                }]);
            }
        }
        panic!("Tab reaches `{label}`: {}", d.dump());
    }

    /// **The first stop in a menu is its first entry.** Red where the
    /// menu's own background takes the keyboard: the second `Tab` is then
    /// on that entry still.
    #[test]
    fn tab_into_a_menu_stops_on_no_empty_place() {
        for (at, (menu, first)) in MENUS.into_iter().enumerate() {
            let mut d = started(&format!("keyboard-menu-stop-{at}"), None);
            press(&mut d, menu);
            assert!(d.shows(first), "{menu} opens by the keyboard: {}", d.dump());
            key(&mut d, Key::Tab);
            assert_eq!(d.focused().as_deref(), Some(first), "{menu}");
            key(&mut d, Key::Tab);
            assert_ne!(d.focused().as_deref(), Some(first), "{menu}: an empty stop");
        }
    }

    /// **An entry picked by either key closes the menu**, and does what a
    /// click on it does.
    #[test]
    fn an_entry_picked_by_a_key_closes_the_menu() {
        for (at, pressed) in [Key::Enter, Key::Space].into_iter().enumerate() {
            let mut d = started(&format!("keyboard-menu-pick-{at}"), None);
            press(&mut d, "Reshape");
            key(&mut d, Key::Tab);
            key(&mut d, pressed);
            assert!(d.shows("Commit blend"), "{pressed:?}: {}", d.dump());
            assert!(!d.shows("Shell tool…"), "{pressed:?}: {}", d.dump());
        }
    }

    /// **A theme picked by a key closes its menu too**: the entry is no
    /// button, and its menu is another panel's.
    #[test]
    fn a_choice_picked_by_a_key_closes_the_menu() {
        let mut d = started("keyboard-menu-theme", None);
        let themes = viewer::theme::Theme::ALL;
        let label = |d: &Driver| {
            (d.screen().iter())
                .find(|landed| landed.text.starts_with("Theme:"))
                .map(|landed| landed.text.clone())
                .unwrap_or_else(|| panic!("the theme's menu: {}", d.dump()))
        };
        let menu = label(&d);
        press(&mut d, &menu);
        assert!(d.shows(themes[1].name), "{}", d.dump());
        press(&mut d, themes[1].name);
        assert_ne!(label(&d), menu, "it is chosen");
        assert!(!d.shows(themes[0].name), "{}", d.dump());
    }

    /// **The boss joined to its plate by the keyboard**: the offer taken
    /// hands the keyboard to the commit, and one more `Enter` makes it. A
    /// click on the offer had no keyboard to hand on, and hands none.
    #[test]
    fn an_offer_taken_by_a_key_leads_to_the_commit() {
        for by_key in [true, false] {
            let mut d = started(&format!("keyboard-menu-offer-{by_key}"), None);
            for pressed in [
                "Add",
                "New profile",
                "Add rectangle loop",
                "Extrude",
                "Zoom to fit",
            ] {
                click(&mut d, pressed);
            }
            let top = d.in_viewport(0.5, 0.4).expect("the viewport is drawn");
            d.click_at(top, egui::PointerButton::Primary, Modifiers::NONE, 1)
                .expect("clicked");
            d.settle().expect("settles");
            for pressed in [
                "Add",
                "New profile on a face…",
                "New profile on a face",
                "Add circle loop",
                "Extrude",
                "Combine",
                "Boolean tool…",
            ] {
                click(&mut d, pressed);
            }
            if !by_key {
                click(&mut d, "Pick Extrude 1 too");
                assert_eq!(d.focused(), None, "a click reached for no key");
                continue;
            }
            press(&mut d, "Pick Extrude 1 too");
            assert_eq!(d.focused().as_deref(), Some("Commit boolean"));
            key(&mut d, Key::Enter);
            assert!(d.shows("Union 1"), "{}", d.dump());
        }
    }

    /// **A split's half chosen by a key leads to the commit** that waited
    /// for it.
    #[test]
    fn a_half_chosen_by_a_key_leads_to_the_commit() {
        let tol = pncad::tolerance::witness();
        let (session, _, split) = common::drawn::split_box([0.02, 0.02, 0.02], tol);
        // One half is placed, so there is a product to open on.
        let half = pncad::select::SplitHalf::Below;
        let at = pncad::geom_core::RigidMotion::identity();
        let (session, _) = common::drawn::half_placed(&session, split, half, &at, tol);
        let doc = session.committed_doc();
        let name = viewer::nodes::name_of(doc, split);
        let mut d = started("keyboard-menu-half", Some(doc.clone()));
        for pressed in [name.as_str(), "Combine", "Boolean tool…"] {
            click(&mut d, pressed);
        }
        press(&mut d, "above");
        assert_eq!(
            d.focused().as_deref(),
            Some("Commit boolean"),
            "{}",
            d.dump()
        );
    }

    /// **The dump marks what cannot be pressed, and a click on it fails
    /// with its reason**: the blend's commit with nothing picked. A live
    /// button beside it, and a sentence, are not marked.
    #[test]
    fn a_disabled_control_is_marked_and_refuses_a_click() {
        let mut d = started("keyboard-menu-disabled", None);
        for pressed in ["Reshape", "Blend tool…"] {
            click(&mut d, pressed);
        }
        for dump in [d.dump(), d.dump_all()] {
            let line = |text: &str| {
                (dump.lines())
                    .find(|line| line.contains(text))
                    .unwrap_or_else(|| panic!("{text}: {dump}"))
                    .to_owned()
            };
            assert!(
                line("Commit blend").ends_with("Commit blend [disabled]"),
                "{dump}"
            );
            assert!(line(" Cancel").ends_with("Cancel"), "{dump}");
            assert!(!line("pick the edges").contains("[disabled]"), "{dump}");
        }
        let refused = d.click("Commit blend", 0).expect_err("nothing is picked");
        let said = refused.to_string();
        let why = said
            .strip_prefix("`Commit blend` is disabled: ")
            .unwrap_or_else(|| panic!("its reason is said: {said}"));
        assert!(d.shows(why), "{why}: {}", d.dump());
    }
}
