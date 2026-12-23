"""NEVER MERGE. beside.py TREE OLD_REV: in TREE's chart_region.rs, runs
OLD_REV's region reader beside the tree's own on every pair, and appends one
line a pair to $ZZ_LOG: outcome change (or SAME), scalar, test, edges a*b, ns old, ns new."""
import re, subprocess, sys
tree, rev = sys.argv[1:]
F = "crates/topo/src/chart_region.rs"
m = subprocess.check_output(["git", "-C", tree, "show", f"{rev}:{F}"], text=True)
NAMES = ["matched_area", "proper_crossings", "shared_area", "walked_area"]
def fn(n):
    i = m.index("\nfn " + n + "<") + 1
    return m[i:m.index("\n}\n", i) + 3]
old = ""
for n in NAMES:
    t = fn(n)
    for k in NAMES:
        t = re.sub(r"\b" + k + r"\b(?=[<(])", k + "_old", t)
    old += "#[allow(clippy::disallowed_methods)]\n" + t.replace("AreaReading::", "OldReading::") + "\n"
old += "#[derive(Clone, Copy)]\nenum OldReading { Match(usize), Walk, Witness }\n"
s = open(f"{tree}/{F}").read()
H = "fn shared_area<T: Decide + Bounds>("
wrap = '''#[allow(clippy::disallowed_methods)]
fn shared_area<T: Decide + Bounds>(
    a: &ScaledFace<T>, b: &ScaledFace<T>, same_face: bool,
    witness: Option<&dyn Fn() -> WitnessOutcome>, band: Band,
) -> Result<ChartOverlap, ChartRegionError> {
    use geom_core::k_stats::{detached, splice};
    use std::io::Write;
    let t0 = std::time::Instant::now();
    let (was, l0) = detached(|| shared_area_old(a, b, same_face, witness, band));
    let t1 = std::time::Instant::now();
    let (now, l1) = detached(|| shared_area_new(a, b, same_face, witness, band));
    let t2 = std::time::Instant::now();
    let kind = |r: &Result<ChartOverlap, ChartRegionError>| format!("{r:?}").chars().take_while(|c| *c != '{').collect::<String>();
    let (k0, k1, e0, e1) = (kind(&was), kind(&now), l0.recorded().escalations.len(), l1.recorded().escalations.len());
    let line = if (&k0, e0) == (&k1, e1) { "SAME".to_owned() } else { format!("{k0} e{e0} -> {k1} e{e1}") };
    if let Ok(p) = std::env::var("ZZ_LOG") {
        let test = std::thread::current().name().unwrap_or("?").to_owned();
        let row = format!("{line}\\t{}\\t{test}\\t{}\\t{}\\t{}\\n", std::any::type_name::<T>(), a.outer.len() * b.outer.len(), (t1 - t0).as_nanos(), (t2 - t1).as_nanos());
        let _ = std::fs::OpenOptions::new().create(true).append(true).open(p).and_then(|mut f| f.write_all(row.as_bytes()));
    }
    splice(l1);
    now
}
'''
i = s.index(H)
s = s[:i] + wrap + H.replace("shared_area<", "shared_area_new<") + s[i + len(H):]
i = s.index("/// [`shared_area`] of two regions with no interior")
open(f"{tree}/{F}", "w").write(s[:i] + old + s[i:])
