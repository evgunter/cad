#!/usr/bin/env python3
"""Applies reviewer r1's decision tally to a tree's crates/geom-core/src/k_stats.rs (argv[1] = tree root).
Every classified decision is counted by (predicate, sign or ESC) and every logged escalation by predicate;
the test thread writes the process's tally to $CAD_REVIEW_TALLY/<thread name>.tally when it ends."""
import sys
p=sys.argv[1]+'/crates/geom-core/src/k_stats.rs'
s=open(p).read()
assert 'review_tally' not in s
a="""    CURRENT.with(|c| c.set(prev));
"""
assert s.count(a)==1
s=s.replace(a,a+"""    review_tally::count(name, match &outcome {
        Ok(d) => match d.sign {
            Sign::Positive => "Positive",
            Sign::Negative => "Negative",
            Sign::Zero => "Zero",
        },
        Err(_) => "Undecided",
    });
""")
b="""fn record_escalation(source: Indeterminate) -> Indeterminate {
"""
assert s.count(b)==1
s=s.replace(b,b+"""    review_tally::count(source.predicate.unwrap_or("?"), "LoggedEscalation");
""")
s+='''
/// Reviewer r1's tally (PR 7262): not part of the unit.
pub(crate) mod review_tally {
    use std::collections::BTreeMap;
    use std::sync::Mutex;

    static TALLY: Mutex<BTreeMap<(&'static str, &'static str), u64>> = Mutex::new(BTreeMap::new());

    struct Flush;

    impl Drop for Flush {
        fn drop(&mut self) {
            let Some(dir) = std::env::var_os("CAD_REVIEW_TALLY") else {
                return;
            };
            let name = std::env::var("NEXTEST_TEST_NAME")
                .ok()
                .or_else(|| std::thread::current().name().map(str::to_owned))
                .unwrap_or_else(|| "unnamed".to_owned())
                .replace(['/', ' '], "_");
            let bin = std::env::var("NEXTEST_BINARY_ID").unwrap_or_default().replace("::", "-");
            let Ok(tally) = TALLY.lock() else { return };
            let mut out = String::new();
            for ((predicate, what), n) in tally.iter() {
                out.push_str(&format!("{predicate}\\t{what}\\t{n}\\n"));
            }
            let _ = std::fs::write(std::path::Path::new(&dir).join(format!("{bin}__{name}.tally")), out);
        }
    }

    thread_local! {
        static FLUSH: Flush = const { Flush };
    }

    pub(crate) fn count(predicate: &'static str, what: &'static str) {
        if std::env::var_os("CAD_REVIEW_TALLY").is_none() {
            return;
        }
        FLUSH.with(|_| ());
        if let Ok(mut tally) = TALLY.lock() {
            *tally.entry((predicate, what)).or_default() += 1;
        }
    }
}
'''
open(p,'w').write(s)
print("patched",p)
