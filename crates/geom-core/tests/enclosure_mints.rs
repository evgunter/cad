//! **The enclosures the solved-value door admits inside, by name**
//! (`geom_core::solved::Encloses`).
//!
//! The door refuses a candidate outside the enclosure its search proved
//! and hands on the enclosure's length as the reach, so what an
//! enclosure claims is the door's whole bound. The trait is public (the
//! searches live in crates `geom-core` cannot name), so the rule that
//! only a proving search mints one is held here: every implementor in
//! the workspace is in [`ROSTER`], with the search that mints it. A new
//! implementor moves this row, and lands only with the search that
//! proves it named.
//!
//! What it reads: the code (comments and literals blanked) of every
//! `.rs` file under `crates/`, `benches/`, `demos/` and `tools/`, build
//! directories aside. In each, an `impl` of `Encloses` by that name, and
//! two spellings that would hide one: the trait imported under another
//! name (`Encloses as …`), and an `impl` whose trait or type is a macro
//! metavariable in a file that names `Encloses`.
//!
//! What it cannot see: that the named type has no constructor outside
//! its search (each type's own doc and visibility, which review reads);
//! an `impl` that a macro defined elsewhere expands to, where the file
//! that calls the macro never names the trait; and code outside these
//! roots.

#![allow(clippy::expect_used)]

use test_utils::source::{code_only, repo_root, rust_sources};

/// Each implementor: the file it is implemented in, the type, and the
/// search that mints it.
const ROSTER: &[(&str, &str, &str)] = &[
    (
        "crates/geom-brep/src/curve_face/cross.rs",
        "Held",
        "a searched door's own bracket: the ring composite's walk, a conic's bisection, a \
         line's walk of a spline chart, each minted by its search alone",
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
        "the test door, behind the `test-support` feature no non-dev edge enables",
    ),
];

/// What one file's code holds: its implementors of `Encloses`, or the
/// spelling that hides one.
fn implementors(code: &str) -> Result<Vec<String>, String> {
    if code.contains("Encloses as ") || code.contains("Encloses as\n") {
        return Err("imports `Encloses` under another name".to_owned());
    }
    if code.contains("Encloses") {
        for (at, _) in code.match_indices("impl") {
            let head: String = code[at..].chars().take_while(|c| *c != '{').collect();
            if head.contains('$') {
                return Err(format!(
                    "names `Encloses` and implements a macro metavariable: `{}`",
                    head.trim()
                ));
            }
        }
    }
    Ok(code
        .match_indices("Encloses for ")
        .map(|(at, _)| {
            code[at + "Encloses for ".len()..]
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect()
        })
        .collect())
}

#[test]
fn every_enclosure_the_door_admits_inside_is_on_the_roster() {
    let root = repo_root(env!("CARGO_MANIFEST_DIR"));
    let mut found: Vec<(String, String)> = Vec::new();
    let mut hidden: Vec<String> = Vec::new();
    for top in ["crates", "benches", "demos", "tools"] {
        let dir = root.join(top);
        if !dir.is_dir() {
            continue;
        }
        for path in rust_sources(&dir) {
            if path.components().any(|c| c.as_os_str() == "target") {
                continue;
            }
            let text = std::fs::read_to_string(&path).expect("a readable source");
            // A file whose text never spells the trait holds none.
            if !text.contains("Encloses") {
                continue;
            }
            let rel = path
                .strip_prefix(&root)
                .expect("under the root")
                .to_string_lossy()
                .replace('\\', "/");
            match implementors(&code_only(&text)) {
                Ok(types) => found.extend(types.into_iter().map(|ty| (rel.clone(), ty))),
                Err(why) => hidden.push(format!("{rel}: {why}")),
            }
        }
    }
    assert!(
        hidden.is_empty(),
        "a spelling that hides an implementor of `Encloses`: {hidden:#?}"
    );
    found.sort();
    let mut expected: Vec<(String, String)> = ROSTER
        .iter()
        .map(|(file, ty, _)| ((*file).to_owned(), (*ty).to_owned()))
        .collect();
    expected.sort();
    assert_eq!(
        found, expected,
        "the implementors of `Encloses` in the workspace against the roster: a new one is named \
         here with the search that proves it"
    );
}

/// **The two evasions a reviewer planted are refused**: the trait
/// imported under another name, and a macro whose `impl` takes the trait
/// and the type as metavariables, in a file that names the trait.
#[test]
fn a_renamed_import_or_a_metavariable_impl_of_the_trait_is_refused() {
    let renamed = "use geom_core::solved::Encloses as Holds;\nimpl Holds for AnyPair {}\n";
    assert!(
        implementors(renamed).is_err(),
        "a renamed import hides the implementor"
    );
    let macro_impl = "use geom_core::solved::Encloses;\nmacro_rules! hold { ($tr:path, $t:ty) => \
                      { impl $tr for $t {} }; }\nhold!(Encloses, AnyPair);\n";
    assert!(
        implementors(macro_impl).is_err(),
        "a metavariable impl hides the implementor"
    );
    let plain = "impl geom_core::solved::Encloses for Bracket {}\n";
    assert_eq!(
        implementors(plain),
        Ok(vec!["Bracket".to_owned()]),
        "a plain impl is read"
    );
}
