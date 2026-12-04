#!/usr/bin/env python3
"""Applies the per-decision meter to a checkout (argv[1]): every
classification through `geom_core::k_stats`'s one classification body
is tallied per thread by (thread name, predicate, scalar, outcome) and
appended to the file `VU_METER` names when the thread ends. The test
harness names each test's thread for the test, so a row one side adds
is told apart from the rows both run. Not product code: applied to
the base and the head alike, never committed to either."""
import sys

path = sys.argv[1] + "/crates/geom-core/src/k_stats.rs"
s = open(path).read()
anchor = "    CURRENT.with(|c| c.set(prev));\n"
assert s.count(anchor) == 1, "the classification body moved"
s = s.replace(anchor, anchor + """    vu_meter::note(
        name,
        std::any::type_name::<T>(),
        match &outcome {
            Ok(d) => match d.sign {
                Sign::Zero => "Zero",
                Sign::Positive => "Positive",
                Sign::Negative => "Negative",
            },
            Err(_) => "Indeterminate",
        },
    );
""")
s += """
mod vu_meter {
    use std::cell::RefCell;
    use std::collections::HashMap;

    type Key = (&'static str, &'static str, &'static str);

    struct Tally(HashMap<Key, u64>);

    fn thread() -> String {
        std::thread::current().name().unwrap_or("-").replace('\\t', " ")
    }

    impl Drop for Tally {
        fn drop(&mut self) {
            use std::io::Write;
            let Some(path) = std::env::var_os("VU_METER") else {
                return;
            };
            let mut out = String::new();
            let who = thread();
            for ((name, ty, outcome), n) in &self.0 {
                out.push_str(&format!("{who}\\t{name}\\t{ty}\\t{outcome}\\t{n}\\n"));
            }
            if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
                let _ = f.write_all(out.as_bytes());
            }
        }
    }

    thread_local! {
        static TALLY: RefCell<Tally> = RefCell::new(Tally(HashMap::new()));
    }

    pub(super) fn note(name: &'static str, ty: &'static str, outcome: &'static str) {
        let _ = TALLY.try_with(|t| *t.borrow_mut().0.entry((name, ty, outcome)).or_insert(0) += 1);
    }
}
"""
open(path, "w").write(s)
