//! **The enclosures the solved-value door admits inside, by name**
//! (`geom_core::solved::Encloses`).
//!
//! The door refuses a candidate outside the enclosure its search proved
//! and hands on the enclosure's length as the reach, so what an
//! enclosure claims is the door's whole bound. The trait is public (the
//! searches live in crates `geom-core` cannot name), so the rule that
//! only a proving search mints one is held here: every implementor in
//! the tree is in [`ROSTER`], with the search that mints it. A new
//! implementor moves this row, and lands only with the search that
//! proves it named.
//!
//! What it reads: the code of every `.rs` file under `crates/*/src`
//! (comments and literals blanked), for `Encloses for <Type>`; an
//! integration suite states an enclosure through the test door and
//! implements none. What it cannot see:
//! that the named type has no constructor outside its search; that is
//! each type's own doc and visibility, which review reads.

#![allow(clippy::expect_used)]

use test_utils::source::{code_only, repo_root, rust_sources};

/// Each implementor: the file it is implemented in, the type, and the
/// search that mints it.
const ROSTER: &[(&str, &str, &str)] = &[
    (
        "crates/geom-brep/src/curve_face/composite/walk.rs",
        "Bracket",
        "the ring composite's walk, about the metred residual's sign change on a monotone stretch",
    ),
    (
        "crates/geom-brep/src/half_angle.rs",
        "Bisected",
        "a conic's bisection, on a piece the walk showed monotone",
    ),
    (
        "crates/geom-brep/src/curve_face/line_patch.rs",
        "Advance",
        "a line's walk of a spline chart, on a region shown to hold one crossing",
    ),
    (
        "crates/geom-brep/src/curve_face/spline_face.rs",
        "MeetingBox",
        "the spline-face walk's Krawczyk box, from its own `Isolated`",
    ),
    (
        "crates/geom/src/curves/one_foot.rs",
        "Enclosed",
        "the one foot's search, about the along-residual's proved sign change",
    ),
    (
        "crates/geom-core/src/test_support.rs",
        "Stated",
        "the test door, which only test builds compile",
    ),
];

#[test]
fn every_enclosure_the_door_admits_inside_is_on_the_roster() {
    let root = repo_root(env!("CARGO_MANIFEST_DIR"));
    let mut found: Vec<(String, String)> = Vec::new();
    let crates = std::fs::read_dir(root.join("crates")).expect("the crates directory");
    let sources = crates
        .map(|entry| entry.expect("a readable entry").path().join("src"))
        .filter(|src| src.is_dir())
        .flat_map(|src| rust_sources(&src));
    for path in sources {
        let text = std::fs::read_to_string(&path).expect("a readable source");
        // A file whose text never spells it holds no implementor; the
        // blanked view is read only where it might.
        if !text.contains("Encloses for") {
            continue;
        }
        let code = code_only(&text);
        let rel = path
            .strip_prefix(&root)
            .expect("under the root")
            .to_string_lossy()
            .replace('\\', "/");
        for (at, _) in code.match_indices("Encloses for ") {
            let rest = &code[at + "Encloses for ".len()..];
            let ty: String = rest
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            found.push((rel.clone(), ty));
        }
    }
    found.sort();
    let mut expected: Vec<(String, String)> = ROSTER
        .iter()
        .map(|(file, ty, _)| ((*file).to_owned(), (*ty).to_owned()))
        .collect();
    expected.sort();
    assert_eq!(
        found, expected,
        "the implementors of `Encloses` in the tree against the roster: a new one is named here with \
         the search that proves it"
    );
}
