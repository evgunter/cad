use native_check::{TEXTS, Verdict, compare};

/// The fonts of `text-outlines`' tests: kerning, letters that join and
/// letters that change shape, in both kinds of curve.
#[test]
fn a_reader_says_what_its_libraries_give() {
    let fonts = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../crates/text-outlines/tests/fonts"
    );
    let mut same = 0;
    for entry in std::fs::read_dir(fonts).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|end| end == "md") {
            continue;
        }
        let font = std::fs::read(&path).unwrap();
        let read = TEXTS.iter().filter(|text| {
            let verdict = compare(&font, text);
            let verdict = verdict.unwrap_or_else(|what| panic!("{what}: {path:?} {text:?}"));
            assert_ne!(verdict, Verdict::LeavesNothing, "{path:?} {text:?}");
            verdict == Verdict::Same
        });
        same += read.count();
    }
    // The arrows have letters for none of the texts, and the rest for some.
    assert!(same >= 20, "{same} texts were read at all");
}
