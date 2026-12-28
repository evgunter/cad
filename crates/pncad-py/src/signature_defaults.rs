//! **No door's `#[pyo3(signature = ...)]` writes a default other than
//! `None`.** A value Python fills in for a parameter it was not given
//! is a default chosen in the binding; the kernel's constructor or
//! `Default` owns it, and the door forwards `None` to it.

#![allow(clippy::expect_used, clippy::panic)]

use std::collections::BTreeSet;

/// The defaults this rule admits, each with the reason it stands.
/// Shrink-only: an entry the scan no longer finds fails.
const ADMITTED: &[(&str, &str, &str, &str)] = &[
    (
        "store.rs",
        "create",
        "missing",
        "pydoor/python-write-doors-default-missing-the-kernel-requires",
    ),
    (
        "store.rs",
        "resave",
        "missing",
        "pydoor/python-write-doors-default-missing-the-kernel-requires",
    ),
    (
        "store.rs",
        "save_at",
        "missing",
        "pydoor/python-write-doors-default-missing-the-kernel-requires",
    ),
    (
        "store.rs",
        "save_as_new_document",
        "missing",
        "pydoor/python-write-doors-default-missing-the-kernel-requires",
    ),
];

/// Every `(fn, parameter, default)` whose signature in `text` writes a
/// default other than `None`, and how many signatures it read.
fn defaults(text: &str) -> (Vec<(String, String, String)>, usize) {
    use test_utils::source::{balanced_end, code_and_literals, skip_ws, top_level_split};
    let view = code_and_literals(text);
    let mut found = Vec::new();
    let mut read = 0;
    let mut from = 0;
    while let Some(off) = view[from..].find("signature") {
        let at = from + off;
        from = at + "signature".len();
        let eq = skip_ws(&view, from);
        if !view[eq..].starts_with('=') {
            continue;
        }
        let open = skip_ws(&view, eq + 1);
        if !view[open..].starts_with('(') {
            continue;
        }
        let close = balanced_end(&view, open)
            .unwrap_or_else(|| panic!("a signature's parameter list closes: {}", &view[at..]));
        read += 1;
        let fn_at = view[close..]
            .find("fn ")
            .map(|off| close + off + "fn ".len())
            .unwrap_or_else(|| panic!("a signature sits on a fn: {}", &view[at..close]));
        let name = test_utils::source::ident(&view, fn_at).to_owned();
        let inner = &view[open + 1..close];
        for range in top_level_split(inner, ',') {
            if let Some((param, value)) = inner[range].split_once('=') {
                let value = value.split_whitespace().collect::<Vec<_>>().join(" ");
                if value != "None" {
                    found.push((name.clone(), param.trim().to_owned(), value));
                }
            }
        }
        from = close;
    }
    (found, read)
}

/// The scan reads a signature that wraps and a literal of any kind,
/// and passes `None`: the `port = 0` this rule was written on is read.
#[test]
fn the_scan_reads_a_wrapped_signature_and_every_literal() {
    let (found, read) = defaults(
        "#[pyo3(signature = (node, port = 0))]\nfn output() {}\n\
         // #[pyo3(signature = (commented = 1))]\n\
         #[pyo3(signature = (\n    a,\n    b = None,\n    *,\n    missing = \"refuse\",\n    \
         flag = false,\n))]\nfn wrapped() {}\n",
    );
    assert_eq!(read, 2, "two signatures, the commented one not among them");
    assert_eq!(
        found,
        [
            ("output", "port", "0"),
            ("wrapped", "missing", "\"refuse\""),
            ("wrapped", "flag", "false"),
        ]
        .map(|(f, p, v)| (f.to_owned(), p.to_owned(), v.to_owned())),
        "each non-None default, by fn and parameter"
    );
}

#[test]
fn no_door_defaults_a_value_the_kernel_owns() {
    let dir = test_utils::source::crate_dir(env!("CARGO_MANIFEST_DIR")).join("src/py");
    let files = test_utils::source::rust_sources(&dir);
    let mut read = 0;
    let mut found: BTreeSet<(String, String, String, String)> = BTreeSet::new();
    for path in &files {
        let file = path
            .file_name()
            .and_then(|f| f.to_str())
            .expect("a source file has a name")
            .to_owned();
        let text = std::fs::read_to_string(path).expect("a listed source file reads");
        let (hits, n) = defaults(&text);
        read += n;
        found.extend(hits.into_iter().map(|(f, p, v)| (file.clone(), f, p, v)));
    }
    assert!(
        read > 0,
        "no `signature = (...)` read under {}: the rule was about to pass having read nothing",
        dir.display()
    );
    let admitted = |(file, func, param, _): &(String, String, String, String)| {
        ADMITTED
            .iter()
            .any(|&(f, n, p, _)| f == file && n == func && p == param)
    };
    let unadmitted: Vec<_> = found.iter().filter(|hit| !admitted(hit)).collect();
    assert!(
        unadmitted.is_empty(),
        "these doors default a value in the binding; forward `None` to the kernel's \
         constructor or `Default` instead: {unadmitted:?}"
    );
    let stale: Vec<_> = ADMITTED
        .iter()
        .filter(|&&(f, n, p, _)| {
            !found
                .iter()
                .any(|(file, func, param, _)| file == f && func == n && param == p)
        })
        .collect();
    assert!(
        stale.is_empty(),
        "these admitted defaults are no longer found; take them out: {stale:?}"
    );
}
