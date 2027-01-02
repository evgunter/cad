//! **Every writer of a sweep CSV writes the header this lint accepts.**
//!
//! [`EXPECTED_HEADER`] is the one header `lint_csv` reads a file under,
//! and each writer spells it by hand in a cargo root this crate cannot
//! import. A column added or renamed at a writer makes the lint refuse
//! that writer's every file as harness breakage. This pin reds at the
//! edit instead.
//!
//! It reads each writer's source text and checks one string literal. It
//! does not check that the rows under the header are in its order, and
//! [`PRODUCERS`] is kept by hand, so a new writer is unseen until it is
//! listed.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use k_lint::EXPECTED_HEADER;
use test_utils::source;

/// The sweep's CSV writers, as `(path, text)`.
///
/// **A path here is also a trigger** in `.github/workflows/ci.yml`'s
/// `tools` row; a new entry adds its path there.
const PRODUCERS: [(&str, &str); 4] = [
    (
        "crates/sweep/tests/k_report.rs",
        include_str!("../../../crates/sweep/tests/k_report.rs"),
    ),
    (
        "crates/editor-core/tests/m4_pr8_k_probe.rs",
        include_str!("../../../crates/editor-core/tests/m4_pr8_k_probe.rs"),
    ),
    (
        "crates/editor-core/tests/m10_3_driver_k_probe_interval.rs",
        include_str!("../../../crates/editor-core/tests/m10_3_driver_k_probe_interval.rs"),
    ),
    (
        "demos/tour/src/probe.rs",
        include_str!("../../../demos/tour/src/probe.rs"),
    ),
];

/// Every string literal in `text`'s code that opens with the header's
/// first column, without the newline escape a writer may end it with.
fn header_literals(searched: &str, text: &str) -> Vec<String> {
    let view = source::blanked(source::code_and_literals, searched, text);
    let first = EXPECTED_HEADER.split(',').next().unwrap();
    let opening = format!("\"{first},");
    view.match_indices(&opening)
        .map(|(at, _)| {
            let body = &view[at + 1..];
            let end = body.find('"').expect("the literal closes");
            let literal = &body[..end];
            literal.strip_suffix("\\n").unwrap_or(literal).to_string()
        })
        .collect()
}

#[test]
fn every_sweep_writer_writes_the_header_this_lint_accepts() {
    for (path, text) in PRODUCERS {
        assert_eq!(
            header_literals(path, text),
            [EXPECTED_HEADER],
            "{path} does not write `EXPECTED_HEADER` exactly once, so this lint would refuse \
             its CSV as harness breakage. Change the writers and `EXPECTED_HEADER` together"
        );
    }
}

/// A changed column is read as the writer spells it.
#[test]
fn a_changed_header_is_read_as_written() {
    let text = r#"let mut csv = String::from("shape,predicate,extra\n");"#;
    assert_eq!(
        header_literals("a fixture", text),
        ["shape,predicate,extra"]
    );
}
