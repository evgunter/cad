import sys, re, pathlib
root = pathlib.Path(sys.argv[1])
def sub(path, old, new, count=1):
    p = root / path
    s = p.read_text()
    n = s.count(old)
    assert n == count, f"{path}: {old[:60]!r} found {n}, want {count}"
    p.write_text(s.replace(old, new))

NR = "crates/topo/src/injective/near_run.rs"
PD = "crates/topo/src/clearance/part_distance.rs"
CL = "crates/topo/src/clearance.rs"
CA = "crates/geom/src/cover/carrier.rs"

# helper
sub(NR, "pub(crate) const RUN_CUTS: u32 = 4096;", '''pub(crate) const RUN_CUTS: u32 = 4096;

/// REVIEW PROBE: an env-switched mutant.
pub(crate) fn nr_mut(name: &str) -> bool {
    static M: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    M.get_or_init(|| std::env::var("NR_MUT").ok()).as_deref() == Some(name)
}
/// REVIEW PROBE: a trace line where NR_TRACE is set.
pub(crate) fn nr_trace(line: impl FnOnce() -> String) {
    static T: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *T.get_or_init(|| std::env::var("NR_TRACE").is_ok()) {
        eprintln!("[nr] {}", line());
    }
}''')
sub(NR, "if other.edges.contains_key(&key) || part.ends.iter().any(|e| met.contains(e)) {",
    "if other.edges.contains_key(&key)\n                || (!nr_mut(\"ownends\") && part.ends.iter().any(|e| met.contains(e)))\n                || (nr_mut(\"ownends\") && part.ends.iter().all(|e| met.contains(e)))\n            {")

sub(PD, "use crate::injective::near_run::{Keyed, PartAt, RUN_CUTS};",
    "use crate::injective::near_run::{Keyed, PartAt, RUN_CUTS, nr_mut, nr_trace};")
# reach
sub(PD, "    (r > 0.0).then_some(r)\n}", "    if nr_mut(\"reachinf\") {\n        return Some(f64::INFINITY);\n    }\n    (r > 0.0).then_some(r)\n}")
# floor2x
sub(PD, "    forms.max(level)\n}", "    let f = forms.max(level);\n    if nr_mut(\"floor2x\") && matches!(surface, geom::Surface::Sphere { .. }) {\n        return 2.0 * f;\n    }\n    f\n}")
# past_the_band
sub(PD, "fn past_the_band(d: f64, band: Band) -> bool {\n", '''fn past_the_band(d: f64, band: Band) -> bool {
    let d = if nr_mut("band2") {
        0.5 * d
    } else if nr_mut("bandhalf") {
        2.0 * d
    } else if nr_mut("bandeps") {
        d * band.k()
    } else {
        d
    };
''')
# L>=band
sub(PD, "    if !past_the_band(0.25 * reach, band) {\n        return None;\n    }",
    "    if !nr_mut(\"nolband\") && !past_the_band(0.25 * reach, band) {\n        return None;\n    }")
# one station / all off
sub(PD, "    let mut run: Option<(Option<f64>, FaceContainment)> = None;\n    let mut read = 0u32;",
    "    let mut run: Option<(Option<f64>, FaceContainment)> = None;\n    let mut first_placed: Option<FaceContainment> = None;\n    let mut read = 0u32;")
sub(PD, "        let placed = match run {\n            Some((_, placed)) if adjacent => placed,\n            _ => {",
    "        let placed = match run {\n            Some((_, placed)) if adjacent => placed,\n            _ if nr_mut(\"onestation\") && first_placed.is_some() => first_placed.unwrap_or(FaceContainment::Out),\n            _ if nr_mut(\"alloff\") => FaceContainment::Out,\n            _ if nr_mut(\"notrim\") => FaceContainment::In,\n            _ => {")
sub(PD, "        run = Some((t.map(|(_, t1)| t1), placed));\n", "        first_placed.get_or_insert(placed);\n        run = Some((t.map(|(_, t1)| t1), placed));\n")
# mean value
sub(PD, "            let range = *g + grad.dot(d1) * step;",
    "            let range = if nr_mut(\"mv_noderiv\") { *g } else { *g + grad.dot(d1) * step };")
sub(PD, "        .zip(&over_box)\n        .map(|((g, _), (_, grad))| {",
    "        .zip(&over_box)\n        .map(|((g, gm), (_, gb))| {\n            let grad = if nr_mut(\"mv_gradmid\") { gm } else { gb };")
# boundary high
sub(PD, "        high = run.high().map(|(h, _)| h);\n        if let Some(h) = high",
    "        high = run.high().map(|(h, _)| h);\n        if nr_mut(\"nohigh\") {\n            high = None;\n        }\n        if let Some(h) = high")
sub(PD, "            && !past_the_band(hi(h), band)\n        {\n            return Read::InBand(h);\n        }\n        // **Beside a trim",
    "            && !past_the_band(hi(h), band)\n        {\n            nr_trace(|| \"part inband boundary\".into());\n            return Read::InBand(h);\n        }\n        // **Beside a trim")
sub(PD, "            && let Some(read) = by_placement(at, w, trim_low, region, band)\n        {\n            return read;",
    "            && let Some(read) = by_placement(at, w, trim_low, region, band)\n        {\n            nr_trace(|| format!(\"part {} placement\", match read { Read::Clear => \"clear\", Read::InBand(_) => \"inband\", Read::Undecided => \"undecided\" }));\n            return read;")
# cells
sub(PD, '''        let undecided = match region.ask(w, cell) {
            CellRegion::Outside => return,
            CellRegion::Inside => {''', '''        let asked = match region.ask(w, cell) {
            CellRegion::Outside if nr_mut("outside_kept") => CellRegion::Undecided,
            CellRegion::Outside if nr_mut("notrim") => CellRegion::Inside,
            r => r,
        };
        let undecided = match asked {
            CellRegion::Outside => return,
            CellRegion::Undecided if nr_mut("undecided_dropped") => return,
            CellRegion::Undecided if nr_mut("undecided_station") => {
                let (cu, cv) = centre(cell.u, cell.v);
                let toward = w.surface.point_jet(cu, cv).point;
                let on = point_on(at, piece, &toward);
                let (u, v) = nearest_in(w.surface, cell, &on);
                let station = w.surface.point_jet(u, v).point;
                keep_least(separation(&on, &station), high);
                true
            }
            CellRegion::Inside => {''')
sub(PD, "            match region.part(w, cell, piece.enc, band) {",
    "            match if nr_mut(\"partunread\") { PartGap::Unread } else { region.part(w, cell, piece.enc, band) } {")
sub(PD, '''        if let Some(h) = high
            && !past_the_band(hi(h), band)
        {
            return Read::InBand(h);
        }
        let high_at''', '''        if let Some(h) = high
            && !past_the_band(hi(h), band)
        {
            nr_trace(|| format!("part inband cells cuts={cuts}"));
            return Read::InBand(h);
        }
        let high_at''')
sub(PD, "        if past_the_band(low, band) {\n            return Read::Clear;\n        }\n        let Some((k, _)) = least else {\n            return Read::Undecided;\n        };\n        if cuts >= RUN_CUTS {\n            return Read::Undecided;\n        }",
    "        if past_the_band(low, band) {\n            nr_trace(|| format!(\"part clear cells cuts={cuts} live={} low={low:e}\", live.len()));\n            return Read::Clear;\n        }\n        let Some((k, _)) = least else {\n            nr_trace(|| \"part undecided nothing-live\".into());\n            return Read::Undecided;\n        };\n        if cuts >= RUN_CUTS {\n            nr_trace(|| \"part undecided budget\".into());\n            return Read::Undecided;\n        }")
sub(PD, "            // At the floor of both: keep it read, cut nothing more.\n            return Read::Undecided;",
    "            // At the floor of both: keep it read, cut nothing more.\n            nr_trace(|| format!(\"part undecided floor cuts={cuts}\"));\n            return Read::Undecided;")
# wholeness
sub(PD, "        .any(|p| matches!(clears(p, region), Read::Clear))\n    {\n        return true;\n    }",
    "        .any(|p| matches!(clears(p, region), Read::Clear))\n    {\n        nr_trace(|| \"whole found boundary\".into());\n        return true;\n    }")
sub(PD, "            for k in 1..8 {\n                let t = t0 + (t1 - t0) * f64::from(k) / 8.0;",
    "            let n: u32 = std::env::var(\"NR_SAMPLES\").ok().and_then(|s| s.parse().ok()).unwrap_or(8);\n            for k in 1..n {\n                let t = t0 + (t1 - t0) * f64::from(k) / f64::from(n);")
sub(PD, "        if read >= WITNESS_CELLS {\n            return false;\n        }",
    "        if read >= WITNESS_CELLS {\n            nr_trace(|| format!(\"whole refused budget live={}\", live.len()));\n            return false;\n        }")
sub(PD, "        let wide = past_the_band(width(&cell.enc), band);\n        let halve = match region.ask(mine_w, cell) {",
    "        let wide = if nr_mut(\"oldcount\") {\n            let r = mine_w.root;\n            (cell.u.1 - cell.u.0) > (r.u.1 - r.u.0) / 128.0 || (cell.v.1 - cell.v.0) > (r.v.1 - r.v.0) / 128.0\n        } else {\n            past_the_band(width(&cell.enc), band)\n        };\n        let halve = match region.ask(mine_w, cell) {")
sub(PD, "                    Read::Clear => return true,\n                    Read::InBand(length) => {",
    "                    Read::Clear => {\n                        nr_trace(|| format!(\"whole found cell read={read}\"));\n                        return true;\n                    }\n                    Read::InBand(length) => {")
sub(PD, "            live.push((key(&cell), cell));\n        }\n    }\n    false\n}",
    "            live.push((key(&cell), cell));\n        }\n    }\n    nr_trace(|| format!(\"whole refused exhausted read={read}\"));\n    false\n}")
# ask
sub(PD, "    let shared = sh.cell(x.boundary)?;\n", "    if nr_mut(\"noasks\") {\n        return None;\n    }\n    let shared = sh.cell(x.boundary)?;\n")
sub(PD, "    for (mine, w, face, theirs, of) in sides {\n", "    for (mine, w, face, theirs, of) in sides.into_iter().take(if nr_mut(\"oneside\") { 1 } else { 2 }) {\n")
sub(PD, "            if !a_point_clear_of(own, &at, face, theirs, region, band) {\n                return Some(budget);\n            }",
    "            if nr_mut(\"whole_skip\") {\n                continue;\n            }\n            if a_point_clear_of(own, &at, face, theirs, region, band) == nr_mut(\"whole_inv\") {\n                if nr_mut(\"budgetnone\") {\n                    continue;\n                }\n                return Some(budget);\n            }")
sub(PD, "                Read::Undecided => {\n                    return Some(budget);\n                }",
    "                Read::Undecided => {\n                    if nr_mut(\"budgetnone\") {\n                        continue;\n                    }\n                    return Some(budget);\n                }")
# clearance
sub(CL, "                        Some(r @ EngineRefusal::Sliver { near: Some(_), .. }) => {",
    "                        Some(r @ EngineRefusal::Sliver { near: Some(_), .. })\n                            if !crate::injective::near_run::nr_mut(\"atonce\") =>\n                        {")
sub(CL, "            let lower_refusal = held.or(lower_refusal);",
    "            let lower_refusal = if crate::injective::near_run::nr_mut(\"heldrop\") { lower_refusal } else { held.or(lower_refusal) };")
# cone
sub(CA, "    let (sin, cos) = half_angle.sin_cos();\n    Some([\n        (rho * cos - h * sin, out * cos - a * sin),\n        (rho * cos + h * sin, out * cos + a * sin),\n    ])",
    '''    let (sin, cos) = half_angle.sin_cos();
    let m = std::env::var("NR_MUT").ok();
    let (sin, cos) = if m.as_deref() == Some("cone_swap") { (cos, sin) } else { (sin, cos) };
    if m.as_deref() == Some("cone_one") {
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
