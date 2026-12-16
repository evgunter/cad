import sys, pathlib
root = pathlib.Path(sys.argv[1])
def sub(path, old, new, count=1):
    p = root / path
    s = p.read_text()
    n = s.count(old)
    assert n == count, f"{path}: {old[:70]!r} found {n}, want {count}"
    p.write_text(s.replace(old, new))
def append(path, text):
    p = root / path
    s = p.read_text().rstrip()
    assert s.endswith("}")
    p.write_text(s[:-1] + text + "}\n")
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
sub(PD, "    let reach = carrier_reach(surface)?;", "    let reach = if nr_mut(\"reachinf\") { carrier_reach(surface).map(|_| f64::INFINITY)? } else { carrier_reach(surface)? };")
sub(PD, "    if !past_the_band(0.25 * reach, band) {\n        return None;\n    }", "    if !nr_mut(\"m5\") && !past_the_band(0.25 * reach, band) {\n        return None;\n    }")
sub(PD, "            match region.part(w, cell, piece.enc, band) {", "            match if nr_mut(\"m7\") { PartGap::Unread } else { region.part(w, cell, piece.enc, band) } {")
sub(PD, "                Read::Clear => {}\n                Read::InBand(length) => {", "                Read::Clear => {}\n                Read::InBand(_) if nr_mut(\"m12\") => {}\n                Read::InBand(length) => {")
sub(PD, "        let on = matches!(at_station, Some(FaceContainment::In));", "        let on = nr_mut(\"on_forced\") || matches!(at_station, Some(FaceContainment::In));")
sub(PD, "                bound.min(hi(length) + w)", "                if nr_mut(\"inband_no_w\") { bound.min(hi(length)) } else { bound.min(hi(length) + w) }")
sub(PD, "        if !past_the_band(bound, band) {\n            count!(dropped_bound);", "        if !past_the_band(bound, band) || (nr_mut(\"m14\") && !past_the_band(w, band)) {\n            count!(dropped_bound);")
sub(PD, "            floor\n        } else {\n            key.min(toward_the_face(&cell))\n        };", "            if nr_mut(\"m16\") { key } else { floor }\n        } else if nr_mut(\"no_toward\") {\n            key\n        } else {\n            key.min(toward_the_face(&cell))\n        };")
sub(PD, "    if region.ask(other, (other.cell_on)(u, v)) != CellRegion::Inside {\n        return f64::INFINITY;\n    }\n    hi(d).max(-lo_signed(d))", "    if !nr_mut(\"foot_unchecked\") && region.ask(other, (other.cell_on)(u, v)) != CellRegion::Inside {\n        return f64::INFINITY;\n    }\n    if nr_mut(\"foot_low\") {\n        return lo(d.abs());\n    }\n    hi(d).max(-lo_signed(d))")
sub(PD, "    if past_the_band(first.floor, band) {", "    if !nr_mut(\"m18\") && past_the_band(first.floor, band) {")
sub(PD, "    let shared = sh.cell(x.boundary).unwrap_or(SharedCell::Face(x.face));", "    if nr_mut(\"noasks\") {\n        return None;\n    }\n    let shared = sh.cell(x.boundary).unwrap_or(SharedCell::Face(x.face));")
sub(CL, "                    if let Some(r) = asked {\n                        held.get_or_insert(r);\n                    }", '''                    if let Some(r) = asked {
                        use crate::injective::near_run::nr_mut;
                        if nr_mut("budget_not_held") && matches!(r, EngineRefusal::Budget { .. }) {
                            receipt.refused += 1;
                            if q.refuse_below(r).is_break() {
                                ended_at = Some(k);
                                break;
                            }
                            continue;
                        }
                        held.get_or_insert(r);
                    }''')
append("crates/topo/src/near_run_bodies/mod.rs", r'''
    /// REVIEW PROBE (delta 2, claim 2): new charts, finer depths, three budgets.
    #[test]
    fn review_probe_cap_scan_2() {
        use crate::clearance::witness_stats;
        let tol = Tol::witness();
        let band = band();
        let depths = [0.5, 0.9, 0.98, 1.02, 1.05, 1.1, 1.2, 1.35, 1.5, 1.7, 2.0, 2.5, 3.0, 7.0, 30.0, 300.0, 3000.0];
        let budgets: Vec<u32> = std::env::var("NR_BUDGETS").ok().map_or(vec![4096], |s| s.split(',').filter_map(|b| b.parse().ok()).collect());
        let n: usize = std::env::var("NR_FRAMES").ok().and_then(|s| s.parse().ok()).unwrap_or(40);
        let mut x = 0.6180339_f64;
        let mut next = || {
            x = (x * 9.871 + 0.2113).fract();
            2.0 * x - 1.0
        };
        let mut bad = Vec::new();
        let mut most = 0u32;
        let (mut clear, mut refused, mut unbuilt) = (0u32, 0u32, 0u32);
        for k in 0..n {
            let rnd = [next(), next(), next(), next(), next(), next()];
            for &kk in &depths {
                let h = kk * band;
                let z = h - 1.0;
                let r = (1.0 - z * z).sqrt();
                // Adversarial families: the chart's pole inside the cap, on its rim, just outside;
                // the seam through the cap at a high latitude; generic.
                let (name, axis, uref) = match k % 5 {
                    0 => ("pole-in-cap", Vec3::new(r * 0.9 * rnd[0], r * 0.9 * rnd[1] * 0.4, -1.0), Vec3::new(0.0, 1.0, r * 0.9 * rnd[1] * 0.4)),
                    1 => ("pole-near-rim", Vec3::new(r * (1.0 + 0.2 * rnd[0]), 0.0, z), Vec3::new(0.0, 1.0, 0.0)),
                    2 => ("seam-high-lat", Vec3::new(1e-3 * (1.5 + rnd[0]), 0.0, 1.0), Vec3::new(1.0, 0.0, -1e-3 * (1.5 + rnd[0]))),
                    3 => ("equator-skew", Vec3::new(1.0, rnd[0], 1e-4 * rnd[1]), Vec3::new(-rnd[0], 1.0, 0.0)),
                    _ => ("generic", Vec3::new(rnd[0], rnd[1], rnd[2] + 0.03), Vec3::new(rnd[3] + 0.02, rnd[4], rnd[5])),
                };
                let frame = std::panic::catch_unwind(|| Frame::new(Point3::origin(), axis, uref));
                let Ok(frame) = frame else { unbuilt += 1; continue };
                let mut per_budget = Vec::new();
                for &b in &budgets {
                    let got = std::panic::catch_unwind(|| {
                        let (body, cap) = crate::test_support_fixtures::sphere_cap_framed(z, frame, tol);
                        let disc = body.faces().map(|(f, _)| f).find(|&f| f != cap).unwrap();
                        witness_stats::take();
                        let out = witness_stats::with_budget(b, || {
                            [[disc, cap], [cap, disc]].map(|faces| match body.asks_of(faces, Band::linear(tol).unwrap()) {
                                Ok(None) => 'C',
                                Ok(Some(EngineRefusal::Budget { stop: CellBudget::WitnessCells { .. }, .. })) => 'W',
                                Ok(Some(EngineRefusal::Budget { stop: CellBudget::WitnessFloor, .. })) => 'F',
                                Ok(Some(EngineRefusal::Budget { .. })) => 'R',
                                Ok(Some(EngineRefusal::Sliver { .. })) => 'S',
                                Ok(Some(_)) => '?',
                                Err(_) => 'n',
                            })
                        });
                        let cells = witness_stats::take().iter().filter(|s| s.stop == "found").map(|s| s.read).max().unwrap_or(0);
                        (out, cells)
                    });
                    match got {
                        Ok(([a, c], cells)) => {
                            most = most.max(cells);
                            per_budget.push(format!("{a}{c}"));
                        }
                        Err(_) => per_budget.push("PP".into()),
                    }
                }
                let first = per_budget[0].clone();
                if first == "PP" {
                    unbuilt += 1;
                } else if first == "CC" {
                    clear += 1;
                } else {
                    refused += 1;
                }
                let moved = per_budget.iter().any(|p| *p != first);
                let wrong = (kk >= 1.02 && first != "CC" && first != "PP") || (kk <= 0.98 && first.contains('C')) || first.contains('W') || first.contains('F') || first.contains('R') || first.contains('n') || first.contains('?');
                if moved || wrong {
                    bad.push(format!("frame {k} {name} axis {axis:?} depth {kk}: {per_budget:?}"));
                }
            }
        }
        eprintln!("[probe] cap scan 2: {clear} clear, {refused} refused, {unbuilt} unbuilt, most cells before a witness {most}, budgets {budgets:?}");
        for b in &bad {
            eprintln!("[probe] ODD {b}");
        }
    }
''')
print("ok")
