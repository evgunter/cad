import sys, pathlib
root = pathlib.Path(sys.argv[1])
def sub(path, old, new, count=1):
    p = root / path
    s = p.read_text()
    n = s.count(old)
    assert n == count, f"{path}: {old[:70]!r} found {n}, want {count}"
    p.write_text(s.replace(old, new))
NR = "crates/topo/src/injective/near_run.rs"
PD = "crates/topo/src/clearance/part_distance.rs"
CL = "crates/topo/src/clearance.rs"
sub(NR, "pub(crate) const RUN_CUTS: u32 = 4096;", '''pub(crate) const RUN_CUTS: u32 = 4096;

/// REVIEW PROBE: an env-switched mutant.
pub(crate) fn nr_mut(name: &str) -> bool {
    static M: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    M.get_or_init(|| std::env::var("NR_MUT").ok()).as_deref() == Some(name)
}''')
sub(PD, "\nuse crate::injective::near_run::{", "\nuse crate::injective::near_run::{nr_mut, ")
sub(PD, "        let on = matches!(at_station, Some(FaceContainment::In));", "        let on = nr_mut(\"m13\") || matches!(at_station, Some(FaceContainment::In));")
sub(PD, "            tally.best(floor, uv, w);\n            floor\n", "            tally.best(floor, uv, w);\n            if nr_mut(\"m16\") { 0.0 } else if nr_mut(\"m27\") { key } else { floor }\n")
sub(PD, "                Whole::WithinBand(length) => {", "                Whole::WithinBand(_) if nr_mut(\"m12a\") => continue,\n                Whole::WithinBand(length) => {")
sub(PD, "                Read::Clear => {}\n                Read::InBand(length) => {", "                Read::Clear => {}\n                Read::InBand(_) if nr_mut(\"m12b\") => {}\n                Read::InBand(length) => {")
sub(CL, "            let lower_refusal = held.or(lower_refusal);", "            let lower_refusal = if crate::injective::near_run::nr_mut(\"m26\") { lower_refusal } else { held.or(lower_refusal) };")
sub(CL, "                    if let Some(r) = asked {\n                        held.get_or_insert(r);\n                    }", '''                    if let Some(r) = asked {
                        if crate::injective::near_run::nr_mut("m25") && matches!(r, EngineRefusal::Budget { .. }) {
                            receipt.refused += 1;
                            if q.refuse_below(r).is_break() {
                                ended_at = Some(k);
                                break;
                            }
                            continue;
                        }
                        held.get_or_insert(r);
                    }''')
sub(CL, "                    Least::AtBand(separation) => Some(EngineRefusal::BandGap {", "                    Least::AtBand(_) if crate::injective::near_run::nr_mut(\"bandgap_never\") => None,\n                    Least::Undecided(_) if crate::injective::near_run::nr_mut(\"bracketbudget_never\") => None,\n                    Least::AtBand(separation) => Some(EngineRefusal::BandGap {")
print("ok")
