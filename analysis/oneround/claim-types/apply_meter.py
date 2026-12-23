"""Applies the per-decision meter to a checkout (not product code): every
named decision through `geom_core::k_stats::classify_quoting` is counted
per (predicate, outcome) and, where `CT_METER` names a directory, written
there at process exit, one file per process headed by the test it ran.
Usage: apply_meter.py <checkout>"""
import os
import sys
root = sys.argv[1]
# A scratch checkout only: a linked worktree holds a `.git` FILE. The
# patch turns `unsafe_code` to `allow` and edits `k_stats.rs`, which no
# checkout that is worked in should carry.
if not os.path.isfile(os.path.join(root, '.git')):
    sys.exit(f"apply_meter.py: {root} is not a linked worktree (its .git is not a file); "
             "make a scratch one with `git worktree add --detach <dir> <commit>`")
p = root + '/Cargo.toml'
s = open(p).read()
assert 'unsafe_code = "forbid"' in s
s = s.replace('unsafe_code = "forbid"', 'unsafe_code = "allow"', 1)
open(p, 'w').write(s)
p = root + '/crates/geom-core/src/k_stats.rs'
s = open(p).read()
old="""    // Both channels of the innermost open bracket: a definite sign as
    // a verdict, an indeterminate outcome as an escalation.
    match outcome {"""
assert old in s
new="""    ct_meter::note(
        name,
        match &outcome {
            Ok(d) if d.sign == Sign::Zero => "Zero",
            Ok(d) if d.sign == Sign::Positive => "Positive",
            Ok(_) => "Negative",
            Err(_) => "Refused",
        },
    );
"""+old
s=s.replace(old,new,1)
s+='''
/// METER (not product code): per (predicate, outcome) counts, written at exit.
mod ct_meter {
    use std::collections::HashMap;
    use std::sync::{Mutex, Once, OnceLock};
    type Map = HashMap<(&'static str, &'static str), u64>;
    static MAP: Mutex<Option<Map>> = Mutex::new(None);
    static INIT: Once = Once::new();
    static ON: OnceLock<Option<std::ffi::OsString>> = OnceLock::new();
    extern "C" fn dump() {
        let Some(Some(dir)) = ON.get() else { return };
        let map = MAP.lock().ok().and_then(|m| m.clone()).unwrap_or_default();
        let path = std::path::Path::new(dir).join(format!("{}.tsv", std::process::id()));
        let mut s = format!("#\\t{}\\n", std::env::args().skip(1).filter(|a| !a.starts_with("--")).collect::<Vec<_>>().join(" "));
        for ((n, o), c) in map {
            s.push_str(&format!("{n}\\t{o}\\t{c}\\n"));
        }
        let _ = std::fs::write(path, s);
    }
    unsafe extern "C" {
        fn atexit(cb: extern "C" fn()) -> i32;
    }
    pub(super) fn note(name: &'static str, outcome: &'static str) {
        if ON.get_or_init(|| std::env::var_os("CT_METER")).is_none() {
            return;
        }
        INIT.call_once(|| unsafe {
            atexit(dump);
        });
        if let Ok(mut m) = MAP.lock() {
            *m.get_or_insert_with(HashMap::new).entry((name, outcome)).or_insert(0) += 1;
        }
    }
}
'''
open(p,'w').write(s)
