#!/usr/bin/env python3
"""Applies the per-decision meter to a checkout (argv[1]): every
classification through `geom_core::k_stats`'s one classification body
is tallied by (thread name, predicate, scalar, outcome) and appended to the
file `VU_METER` names when the thread ends. The test harness names each
test's thread for the test, so a row one side adds is told apart from
the rows both run; an unnamed thread's (a rayon worker's, which need not
end before the process does) are held in one shared tally that the next
named thread to end writes beside its own. Not product code: applied to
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
    use std::cell::{Cell, RefCell};
    use std::collections::HashMap;
    use std::sync::Mutex;

    type Key = (&'static str, &'static str, &'static str);

    /// Unnamed threads' tallies (rayon's workers, which may never end
    /// before the process does): drained by a named thread as it ends.
    static SHARED: Mutex<Option<HashMap<Key, u64>>> = Mutex::new(None);

    struct Tally(HashMap<Key, u64>);

    fn write(who: &str, tally: &HashMap<Key, u64>) {
        use std::io::Write;
        let Some(path) = std::env::var_os("VU_METER") else {
            return;
        };
        let mut out = String::new();
        for ((name, ty, outcome), n) in tally {
            out.push_str(&format!("{who}\\t{name}\\t{ty}\\t{outcome}\\t{n}\\n"));
        }
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
            let _ = f.write_all(out.as_bytes());
        }
    }

    impl Drop for Tally {
        fn drop(&mut self) {
            let who = std::thread::current()
                .name()
                .unwrap_or("-")
                .replace('\\t', " ");
            write(&who, &self.0);
            let shared = SHARED.lock().ok().and_then(|mut s| s.take());
            if let Some(shared) = shared {
                write(&format!("{who} (workers)"), &shared);
            }
        }
    }

    thread_local! {
        static TALLY: RefCell<Tally> = RefCell::new(Tally(HashMap::new()));
        static NAMED: Cell<Option<bool>> = const { Cell::new(None) };
    }

    pub(super) fn note(name: &'static str, ty: &'static str, outcome: &'static str) {
        let named = NAMED.with(|n| {
            *n.get().get_or_insert_with(|| std::thread::current().name().is_some())
        });
        if named {
            let _ = TALLY.try_with(|t| *t.borrow_mut().0.entry((name, ty, outcome)).or_insert(0) += 1);
        } else if let Ok(mut shared) = SHARED.lock() {
            *shared
                .get_or_insert_with(HashMap::new)
                .entry((name, ty, outcome))
                .or_insert(0) += 1;
        }
    }
}
"""
open(path, "w").write(s)
