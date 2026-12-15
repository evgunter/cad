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
CA = "crates/geom/src/cover/carrier.rs"
sub(NR, "pub(crate) const RUN_CUTS: u32 = 4096;", '''pub(crate) const RUN_CUTS: u32 = 4096;

/// REVIEW PROBE: an env-switched mutant.
pub(crate) fn nr_mut(name: &str) -> bool {
    static M: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    M.get_or_init(|| std::env::var("NR_MUT").ok()).as_deref() == Some(name)
}
/// REVIEW PROBE: an env flag.
pub(crate) fn nr_flag(name: &'static str) -> bool {
    std::env::var(name).is_ok()
}
/// REVIEW PROBE: a trace line where NR_TRACE is set.
pub(crate) fn nr_trace(line: impl FnOnce() -> String) {
    static T: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *T.get_or_init(|| std::env::var("NR_TRACE").is_ok()) {
        eprintln!("[nr] {}", line());
    }
}''')
sub(PD, "use crate::injective::near_run::{", "use crate::injective::near_run::{nr_flag, nr_mut, nr_trace, ")
# 9,10 band; mine: inf not past
sub(PD, "fn past_the_band(d: f64, band: Band) -> bool {\n    d == f64::INFINITY\n", '''fn past_the_band(d: f64, band: Band) -> bool {
    let d = if nr_mut("m9") { 0.5 * d } else if nr_mut("m10") { 2.0 * d } else { d };
    (d == f64::INFINITY && !nr_mut("inf_not_past"))
''')
sub(PD, "p @ (FaceContainment::In | FaceContainment::Out) => p,", "FaceContainment::In | FaceContainment::Out if nr_mut(\"m1\") => FaceContainment::Out,\n                    p @ (FaceContainment::In | FaceContainment::Out) => p,")
sub(PD, "        high = run.high().map(|(h, _)| h);\n", "        high = run.high().map(|(h, _)| h);\n        if nr_mut(\"m2\") {\n            high = None;\n        }\n")
sub(PD, "            CellRegion::Undecided => true,\n        };", '''            CellRegion::Undecided if nr_mut("m3") => {
                let (cu, cv) = centre(cell.u, cell.v);
                let toward = w.surface.point_jet(cu, cv).point;
                let on = point_on(at, piece, &toward);
                let (u, v) = nearest_in(w.surface, cell, &on);
                keep_least(separation(&on, &w.surface.point_jet(u, v).point), high);
                true
            }
            CellRegion::Undecided => true,
        };''')
sub(PD, "    let reach = carrier_reach(surface)?;", "    let reach = if nr_mut(\"m4\") { carrier_reach(surface).map(|_| f64::INFINITY)? } else { carrier_reach(surface)? };")
sub(PD, "    if !past_the_band(0.25 * reach, band) {\n        return None;\n    }", "    if !nr_mut(\"m5\") && !past_the_band(0.25 * reach, band) {\n        return None;\n    }")
sub(PD, "            Some((_, placed)) if adjacent => placed,", "            Some((_, placed)) if adjacent || nr_mut(\"m6\") => placed,\n            _ if nr_mut(\"m6b\") && first_placed.is_some() => first_placed.unwrap_or(FaceContainment::Out),")
sub(PD, "    let mut run: Option<(Option<f64>, FaceContainment)> = None;", "    let mut run: Option<(Option<f64>, FaceContainment)> = None;\n    let mut first_placed: Option<FaceContainment> = None;")
sub(PD, "        run = Some((t.map(|(_, t1)| t1), placed));\n", "        first_placed.get_or_insert(placed);\n        run = Some((t.map(|(_, t1)| t1), placed));\n")
sub(PD, "            match region.part(w, cell, piece.enc, band) {", "            match if nr_mut(\"m7\") { PartGap::Unread } else { region.part(w, cell, piece.enc, band) } {")
sub(PD, "            CellRegion::Outside => return,\n            CellRegion::Inside => {\n                let (cu, cv)", "            CellRegion::Outside if !nr_mut(\"m8\") => return,\n            CellRegion::Outside | CellRegion::Inside => {\n                let (cu, cv)")
sub(PD, "            if !a_point_clear_of(own, &at, face, theirs, region, band) {", "            if !nr_mut(\"m11\") && (a_point_clear_of(own, &at, face, theirs, region, band) == nr_mut(\"m12\")) {")
sub(PD, "        if !past_the_band(bound, band) || !past_the_band(w, band) {", '''        let stop = if nr_mut("m13") {
            !past_the_band(bound, band)
                || !((cell.u.1 - cell.u.0) > (mine_w.root.u.1 - mine_w.root.u.0) / 128.0
                    || (cell.v.1 - cell.v.0) > (mine_w.root.v.1 - mine_w.root.v.0) / 128.0)
        } else if nr_mut("noprune") {
            !past_the_band(w, band)
        } else {
            !past_the_band(bound, band) || !past_the_band(w, band)
        };
        if stop {''')
sub(PD, "    if past_the_band(first.floor, band) {\n        return Read::Clear;", "    if !nr_mut(\"m14\") && past_the_band(if nr_mut(\"floor2x\") { 2.0 * first.floor } else { first.floor }, band) {\n        nr_trace(|| \"part clear floor\".into());\n        return Read::Clear;")
sub(PD, "            let range = *g + grad.dot(d1) * step;", "            let range = if nr_mut(\"m17\") { *g } else { *g + grad.dot(d1) * step };")
sub(PD, "        .map(|((g, _), (_, grad))| {", "        .map(|((g, gm), (_, gb))| {\n            let grad = if nr_mut(\"m18\") { gm } else { gb };")
# mine, claim 2
sub(PD, "        let on = placed == CellRegion::Inside\n", "        let on = nr_mut(\"witness_any\")\n            || placed == CellRegion::Inside\n")
sub(PD, "        .max_by(|(_, a), (_, b)| a.0.total_cmp(&b.0).then(a.2.total_cmp(&b.2)))", "        .max_by(|(_, a), (_, b)| if nr_mut(\"order_rev\") { b.0.total_cmp(&a.0).then(a.2.total_cmp(&b.2)) } else { a.0.total_cmp(&b.0).then(a.2.total_cmp(&b.2)) })")
sub(PD, "    if across_u >= across_v {", "    let across_u = if nr_mut(\"halve_param\") { u.1 - u.0 } else { across_u };\n    let across_v = if nr_mut(\"halve_param\") { v.1 - v.0 } else { across_v };\n    if across_u >= across_v {")
# traces
sub(PD, "        if read >= WITNESS_CELLS {\n            return false;\n        }", "        if read >= WITNESS_CELLS {\n            nr_trace(|| format!(\"whole refused budget live={}\", live.len()));\n            return false;\n        }")
sub(PD, "            Read::Clear if on => return true,", "            Read::Clear if on => {\n                nr_trace(|| format!(\"whole found cell read={read}\"));\n                return true;\n            }")
sub(PD, "            live.push((far, bound, width(&cell.enc), cell));\n        }\n    }\n    false\n}", "            live.push((far, bound, width(&cell.enc), cell));\n        }\n    }\n    nr_trace(|| format!(\"whole refused exhausted read={read}\"));\n    false\n}")
sub(PD, "        .any(|p| matches!(clears(p, region), Read::Clear))\n    {\n        return true;", "        .any(|p| matches!(clears(p, region), Read::Clear))\n    {\n        nr_trace(|| \"whole found boundary\".into());\n        return true;")
sub(PD, "        if cuts >= RUN_CUTS {\n            return Read::Undecided;\n        }", "        if cuts >= RUN_CUTS {\n            nr_trace(|| \"stop cells_runcuts\".into());\n            return Read::Undecided;\n        }")
sub(PD, "        if read > PLACEMENT_PIECES {\n            return None;\n        }", "        if read > PLACEMENT_PIECES {\n            nr_trace(|| \"stop placement_pieces\".into());\n            return None;\n        }")
sub(PD, "        high = run.high().map(|(h, _)| h);\n", "        if run.cuts() >= RUN_CUTS / 4 {\n            nr_trace(|| \"stop boundary_quarter\".into());\n        }\n        high = run.high().map(|(h, _)| h);\n")
sub(PD, "            && let Some(read) = by_placement(at, w, trim_low, region, band)\n        {\n            return read;", "            && let Some(read) = by_placement(at, w, trim_low, region, band)\n        {\n            nr_trace(|| format!(\"part {} placement\", match read { Read::Clear => \"clear\", Read::InBand(_) => \"inband\", Read::Undecided => \"undecided\" }));\n            return read;")
sub(PD, "        if past_the_band(low, band) {\n            return Read::Clear;\n        }\n        let Some((k, _)) = least else {\n            return Read::Undecided;\n        };", "        if past_the_band(low, band) {\n            nr_trace(|| format!(\"part clear cells cuts={cuts} live={} high={}\", live.len(), high.is_some()));\n            return Read::Clear;\n        }\n        let Some((k, _)) = least else {\n            nr_trace(|| \"part undecided nothing-live\".into());\n            return Read::Undecided;\n        };")
# ask: noasks, force budget
sub(PD, "    let shared = sh.cell(x.boundary).unwrap_or(SharedCell::Face(x.face));", "    if nr_mut(\"noasks\") {\n        return None;\n    }\n    let shared = sh.cell(x.boundary).unwrap_or(SharedCell::Face(x.face));")
sub(PD, "                Read::InBand(length) => {\n                    return Some(EngineRefusal::Sliver {", "                Read::InBand(_) if nr_flag(\"NR_FORCE_BUDGET\") => {\n                    return Some(budget);\n                }\n                Read::InBand(length) => {\n                    return Some(EngineRefusal::Sliver {")
sub(CL, "                    if let Some(r) = asked {\n                        held.get_or_insert(r);\n                    }", '''                    if let Some(r) = asked {
                        use crate::injective::near_run::nr_mut;
                        if nr_mut("m19") {
                        } else if nr_mut("m20")
                            || (nr_mut("m21") && matches!(r, EngineRefusal::Budget { .. }))
                        {
                            receipt.refused += 1;
                            if q.refuse_below(r).is_break() {
                                ended_at = Some(k);
                                break;
                            }
                            continue;
                        } else {
                            held.get_or_insert(r);
                        }
                    }''')
sub(CA, "    let (sin, cos) = half_angle.sin_cos();\n    Some([\n        (rho * cos - h * sin, out * cos - a * sin),\n        (rho * cos + h * sin, out * cos + a * sin),\n    ])", '''    let (sin, cos) = half_angle.sin_cos();
    let m = std::env::var("NR_MUT").ok();
    let (sin, cos) = if m.as_deref() == Some("m16") { (cos, sin) } else { (sin, cos) };
    if m.as_deref() == Some("m15") {
        return Some([
            (rho * cos - h * sin, out * cos - a * sin),
            (rho * cos - h * sin, out * cos - a * sin),
        ]);
    }
    Some([
        (rho * cos - h * sin, out * cos - a * sin),
        (rho * cos + h * sin, out * cos + a * sin),
    ])''')
print("ok")
