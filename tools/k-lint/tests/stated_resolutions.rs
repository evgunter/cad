//! **No production door states an ε-derived resolution.**
//!
//! `[tolerance.measure]` has no default: the caller states its
//! resolution. A kernel or binding door that builds `Resolution(` from ε
//! is a reporting target, which that clause retired, under another name.
//! What a door builds its resolution from is written only at the call, so
//! this reads the kernel's source text, lexed into a view with prose and
//! literals blanked in place (`test_utils::source`).
//!
//! It sees a `Resolution(` whose argument names `eps`. It does not see a
//! resolution computed from ε under another name and passed in.
//!
//! `cargo test` in this crate does not run the whole obligation: reading
//! kernel source through `test_utils::source` puts this file in the walk
//! of `crates/test-utils/tests/reader_census.rs`, which runs from the
//! workspace root (`cargo test -p test-utils --test reader_census`). CI
//! runs both.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use test_utils::source;

/// `text`'s code view with every `#[cfg(test)] mod tests { … }` item
/// blanked out: from the attribute through the module's balanced closing
/// brace, never to end of file, so a kernel item after a test module is
/// still read. A `#[cfg(test)]` on anything but `mod tests` is kernel code
/// and stays.
fn kernel_only(searched: &str, text: &str) -> String {
    let code = source::blanked(source::code_only, searched, text);
    let regions = test_modules(&code, searched);
    let mut bytes = code.into_bytes();
    for region in regions {
        for b in &mut bytes[region] {
            if *b != b'\n' {
                *b = b' ';
            }
        }
    }
    String::from_utf8(bytes).expect("a region starts at `#` and ends after `}`")
}

/// The byte range of every `#[cfg(test)] mod tests` item in `code`, a
/// [`source::code_only`] view: from the attribute through the module's
/// closing brace.
fn test_modules(code: &str, searched: &str) -> Vec<std::ops::Range<usize>> {
    code.match_indices("#[cfg(test)]")
        .filter_map(|(at, _)| {
            let mut head = at;
            while code[head..].starts_with("#[") {
                let close = source::balanced_end(code, head + 1).expect("an attribute closes");
                head = source::skip_ws(code, close + 1);
            }
            let is_module = source::word_at(code, head, "mod")
                && source::ident(code, source::skip_ws(code, head + "mod".len())) == "tests";
            is_module.then(|| {
                source::attributed_extent(code, at).unwrap_or_else(|| {
                    panic!("the `#[cfg(test)] mod tests` at byte {at} in {searched} never closes")
                })
            })
        })
        .collect()
}

/// Read over every `crates/*/src` file, test modules blanked
/// ([`kernel_only`]); test-support files and `topo`'s `test_support`
/// module (the suites' `pinned_resolution`, a stated test resolution) are
/// not production and are skipped.
#[test]
fn no_production_door_states_an_eps_derived_resolution() {
    let crates = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../crates");
    let mut files = Vec::new();
    let mut stack = vec![crates];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).expect("the tree reads") {
            let path = entry.expect("an entry reads").path();
            let name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or_default()
                .to_owned();
            if path.is_dir() {
                if name != "tests" && name != "examples" && name != "benches" && name != "target" {
                    stack.push(path);
                }
            } else if name.ends_with(".rs")
                && path.components().any(|c| c.as_os_str() == "src")
                && !name.contains("test_support")
                && name != "tests.rs"
                && !name.ends_with("_tests.rs")
            {
                files.push(path);
            }
        }
    }
    files.sort();
    assert!(
        files.len() > 100,
        "the walk reaches the workspace's sources"
    );
    let mut found = Vec::new();
    for path in &files {
        let text = std::fs::read_to_string(path).expect("a source reads");
        let shown = path.display().to_string();
        let mut code = kernel_only(&shown, &text);
        if let Some(at) = code.find("pub mod test_support {") {
            let open = at + code[at..].find('{').expect("the module opens");
            let close = source::balanced_end(&code, open).expect("the module closes");
            let blank: String = code[at..=close]
                .chars()
                .map(|c| if c == '\n' { c } else { ' ' })
                .collect();
            code.replace_range(at..=close, &blank);
        }
        for (at, _) in code.match_indices("Resolution(") {
            let open = at + "Resolution".len();
            let Some(close) = source::balanced_end(&code, open) else {
                continue;
            };
            if code[open..close].contains("eps") {
                let line = code[..at].matches('\n').count() + 1;
                found.push(format!("{shown}:{line}: {}", code[at..=close].trim()));
            }
        }
    }
    assert!(
        found.is_empty(),
        "a production door states an ε-derived resolution, a reporting target by another \
         name: the caller states its resolution (`[tolerance.measure]`, no default):\n{}",
        found.join("\n")
    );
}

/// **The test-module blanking swallows tests and nothing else**: a door
/// before the module, one after it, and a `#[cfg(test)]` statement inside
/// a kernel `fn` all survive it. Blanking too much would be silent, a
/// door the row above never reads.
#[test]
fn the_test_module_blanking_keeps_every_kernel_item() {
    let fixture = concat!(
        "fn before() { Resolution(a_before); }\n",
        "fn hooked() {\n",
        "    #[cfg(test)]\n",
        "    tests::HOOK.with(|h| h.set(true));\n",
        "    Resolution(b_hooked);\n",
        "}\n",
        "#[cfg(test)]\n",
        "#[allow(clippy::unwrap_used)]\n",
        "mod tests {\n",
        "    fn nested() { if x { Resolution(c_in_tests); } }\n",
        "}\n",
        "fn after() { Resolution(d_after); }\n",
    );
    let code = kernel_only("the fixture", fixture);
    assert_eq!(code.len(), fixture.len(), "blanked, not stripped");
    for kept in ["a_before", "tests::HOOK", "b_hooked", "d_after"] {
        assert!(code.contains(kept), "{kept} is kernel code");
    }
    assert!(!code.contains("c_in_tests"), "the test module is blanked");
}
