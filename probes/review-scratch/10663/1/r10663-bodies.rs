use super::*;
use crate::injective::r10663 as mt;

/// The notch's corner filled by a part whose two edges run on past the notch's far
/// corners: one records' body, `p1` and `p3` the filler's far ends.
fn long(p1: (f64, f64), p3: (f64, f64), whole3: bool, lean: f64) -> (Body<f64>, crate::ContactRecords) {
    let block = notched(lean);
    let filler = [p1, (0.0, 0.0), p3, (-2.4, 1.5)];
    let (body, all) = a_filled_notch(&block, &block[3..], &filler, None);
    let pt = |v: VertexKey| body.vertex_points().find(|(w, _)| *w == v).unwrap().1;
    let ends = |e| crate::query::edge_ends(&body, e);
    let mut pairs = Vec::new();
    let vv: Vec<_> = all.rows().iter().filter_map(|r| match r.record.kind() {
        crate::ContactKind::VertexVertex(a, b) => Some((a, b)), _ => None }).collect();
    let ee: Vec<_> = all.rows().iter().filter_map(|r| match r.record.kind() {
        crate::ContactKind::EdgeEdge(a, b) => Some((a, b)), _ => None }).collect();
    for &(a, b) in &vv {
        let near = |v: VertexKey, q: (f64, f64)| (pt(v).x - q.0).hypot(pt(v).y - q.1) == 0.0;
        let corner = near(a, (0.0, 0.0)) && near(b, (0.0, 0.0));
        let third = [a, b].iter().any(|&v| near(v, block[5]));
        if corner || (whole3 && third) {
            pairs.push((crate::Cell::Vertex(a), crate::Cell::Vertex(b)));
            continue;
        }
        let (mine, theirs) = if near(a, block[3]) || near(a, block[5]) { (a, b) } else { (b, a) };
        let e = ee.iter().flat_map(|&(e, f)| [e, f]).find(|&e| { let (s, t) = ends(e); s == theirs || t == theirs }).unwrap();
        pairs.push((crate::Cell::Vertex(mine), crate::Cell::Edge(e)));
    }
    for &(a, b) in &ee { pairs.push((crate::Cell::Edge(a), crate::Cell::Edge(b))); }
    let r = decided(&pairs);
    (body, r)
}

fn short(e: &Embedding) -> String { let s = format!("{e:?}"); s.chars().take(110).collect() }

fn show(what: &str, body: &Body<f64>, records: &crate::ContactRecords) {
    let read = crate::census::self_ties(body, records, false, band());
    for m in ["off", "", "noends"] {
        mt::set(m);
        mt::take();
        let at = std::time::Instant::now();
        let (refused, got) = told_over(body, 4096, records);
        let (asked, fired, ms) = mt::take();
        println!("{what:44} [{m:6}] gate-refuses {refused} (unread {} sides {}) question {} | asked {asked} fired {fired} {ms:.2}ms of {:.0}ms",
            read.unread.len(), read.sides.len(), short(&got), at.elapsed().as_secs_f64() * 1e3);
    }
    if !read.unread.is_empty() { println!("      unread {:?}", read.unread.iter().map(|u| u.2).collect::<Vec<_>>()); }
    if let Some(s) = read.sides.first() { println!("      side {}", format!("{s:?}").chars().take(160).collect::<String>()); }
}

/// An edge tied in part: the far end is the other body's vertex resting in it.
#[test]
#[ignore]
fn cut_ends() {
    let eps = tol().eps();
    for by in [0.0, 0.5, 3.0, 30.0, 1e4, 1e6, 1e7] {
        let a = by * eps;
        show(&format!("turned over, both edges in part, {by}e"),
            &long((1.5 * a, 1.5), (-2.4, 0.0), false, 0.0).0, &long((1.5 * a, 1.5), (-2.4, 0.0), false, 0.0).1);
        let (b, r) = long((1.5 * a, 1.5), (-1.3, 0.0), true, 0.0);
        show(&format!("one in part, one whole, {by}e"), &b, &r);
        let b2 = turned(&b);
        show(&format!("  same, turned, {by}e"), &b2, &r);
        // rigid turn of the filler about the corner: into the face on one side, off it on the other
        let (s, c) = a.sin_cos();
        let (b, r) = long((1.5 * s, 1.5 * c), (-2.4 * c, 2.4 * s), false, 0.0);
        show(&format!("rigidly turned about the corner {by}e rad"), &b, &r);
    }
}

/// One shared edge alone, false record: what the question reads without this change.
#[test]
#[ignore]
fn one_edge() {
    let eps = tol().eps();
    let block = [(0.0, 1.0), (0.0, -1.0), (1.7, -1.0), (1.7, 1.0)];
    for by in [0.0, 3.0, 30.0, 1e4, 1e6] {
        let d = by * eps;
        let (b, r) = a_filled_notch(&block, &block[..2], &[(d, 1.0), (d, -1.0), (-1.3, -1.0), (-1.3, 1.0)], None);
        show(&format!("one edge whole, over all along {by}e"), &b, &r);
        let (b, r) = a_filled_notch(&block, &block[..2], &[(d, 1.0), (0.0, -1.0), (-1.3, -1.0), (-1.3, 1.0)], None);
        show(&format!("one edge whole, over at an end {by}e"), &b, &r);
    }
}

/// Unions of a notched block and a filler moved a little: what the Boolean's own records hold.
#[test]
#[ignore]
fn made() {
    let eps = tol().eps();
    let prism = |points: &[(f64, f64)], z: (f64, f64)| crate::test_support::prism_z::<f64>(points, z.0, z.1, tol()).body;
    for lean in [0.0, 0.3] {
        for by in [0.0, 0.3, 0.6, 0.9, 1.1, 1.6, 2.5, 5.0, 30.0] {
            for how in ["slide x", "slide xy", "turn", "far end"] {
                let d = by * eps;
                let mut nb = notched(lean).to_vec();
                nb[0].0 = -3.0;
                nb.extend([(-1.3, 1.0), (-3.0, 1.0)]);
                let block = prism(&nb, (0.0, 1.0));
                let base = [(0.0, 0.0), (1.5 * lean, 1.5), (-2.4, 1.5), (-2.4, 0.0)];
                let past = base.map(|(x, y)| match how {
                    "slide x" => (x + d, y),
                    "slide xy" => (x + d * 0.7, y - d * 0.7),
                    "turn" => (x + d * y, y - d * x),
                    _ => if y > 1.0 && x > -1.0 { (x + 1.5 * d, y) } else { (x, y) },
                });
                let filler = prism(&past, (-1.0, 0.0));
                let mut line = String::new();
                for m in ["", "off", "noends"] {
                    mt::set(m);
                    let [a, b] = [&block, &filler].map(|b| crate::finish(crate::Built::of(turned(b)), tol()).unwrap());
                    let got = match crate::union(&a, &b, tol()) {
                        Ok(BooleanResult::Body(r)) => {
                            let mut gap = 0.0_f64;
                            let pt = |v: VertexKey| r.body.vertex_points().find(|(w, _)| *w == v).unwrap().1;
                            for row in r.body.records().rows() {
                                if let crate::ContactKind::VertexVertex(a, b) = row.record.kind() { gap = gap.max((pt(a) - pt(b)).norm() / eps); }
                            }
                            let n = r.body.records().rows().len();
                            format!("ok records {n} vv-gap {gap:.2}")
                        }
                        Ok(_) => "none".into(),
                        Err(e) => format!("ERR {}", format!("{e:?}").chars().take(90).collect::<String>()),
                    };
                    line += &format!(" [{m}] {got}");
                }
                println!("lean {lean} {how} {by}e:{line}");
            }
        }
    }
}

/// The same with the ties kept as the exact body's records read (the question over a false tie,
/// as `verdict_tied` rows ask it): the keys are the same.
#[test]
#[ignore]
fn cut_ends_planted() {
    let eps = tol().eps();
    let budgets = crate::clearance::Budgets { max_cell_pairs: 4096, ..GATE_BUDGETS };
    for (what, whole3) in [("both in part", false), ("one in part", true)] {
        let p3 = if whole3 { (-1.3, 0.0) } else { (-2.4, 0.0) };
        let (b0, r0) = long((0.0, 1.5), p3, whole3, 0.0);
        let read = crate::census::self_ties(&b0, &r0, false, band());
        assert!(read.unread.is_empty() && read.sides.is_empty(), "{read:?}");
        println!("{what}: spans {} edges {} on_edges {}", read.ties.spans.len(), read.ties.edges.len(), read.ties.on_edges.len());
        for by in [0.0, 0.5, 1.5, 3.0, 30.0, 1e4, 1e6, 1e7] {
            let (b, _) = long((1.5 * by * eps, 1.5), p3, whole3, 0.0);
            for (b, pose) in [(turned(&b), "turned"), (b, "as built")] {
                let mut line = String::new();
                for m in ["off", "", "noends"] {
                    mt::set(m);
                    mt::take();
                    let got = short(&verdict_within(&b, read.ties.clone(), budgets));
                    let (asked, fired, _) = mt::take();
                    line += &format!(" [{m}] asked {asked} fired {fired} {got}");
                }
                println!("{what} over at the resting corner by {by}e {pose}:{line}");
            }
        }
    }
    // the same false tie end to end, both faces' own ends at the far corner: what the check sees
    let block = notched(0.0);
    let q = |by: f64| [(by * eps, 1.0), (0.0, 0.0), (-1.3, 0.0), (-1.3, 1.0)];
    let (b0, r0) = a_filled_notch(&block, &block[3..], &q(0.0), None);
    let read = crate::census::self_ties(&b0, &r0, false, band());
    for by in [0.0, 0.5, 1.5, 3.0, 30.0, 1e4, 1e6] {
        let (b, _) = a_filled_notch(&block, &block[3..], &q(by), None);
        let mut line = String::new();
        for m in ["off", "", "noends", "nearends"] {
            mt::set(m);
            line += &format!(" [{m}] {}", short(&verdict_within(&b, read.ties.clone(), budgets)));
        }
        println!("end to end, over at the far corner by {by}e:{line}");
    }
}

/// The two in-plane faces alone, over a tie planted with the far end resting in the filler's edge;
/// and what the census reads of the records at the same offset.
#[test]
#[ignore]
fn cut_pair() {
    let eps = tol().eps();
    let budgets = crate::clearance::Budgets { max_cell_pairs: 4096, ..GATE_BUDGETS };
    for whole3 in [false, true] {
        let p3 = if whole3 { (-1.3, 0.0) } else { (-2.4, 0.0) };
        let (b0, r0) = long((0.0, 1.5), p3, whole3, 0.0);
        let ties = crate::census::self_ties(&b0, &r0, false, band()).ties;
        for by in [0.0, 0.9, 1.1, 1.5, 1.9, 2.5, 3.0, 30.0, 1e4, 1e6] {
            let (b, r) = long((1.5 * by * eps, 1.5), p3, whole3, 0.0);
            let read = crate::census::self_ties(&b, &r, false, band());
            let fixture = crate::Geometric::fixture(&b);
            let mut facts = fixture.facts().clone();
            facts.keep_record_ties(&b, ties.clone(), band());
            let of = crate::Geometric::new(&b, Arc::new(facts));
            let solid = b.solids().next().unwrap().0;
            let flat: Vec<_> = b.faces_of_solid(solid).unwrap().into_iter().filter(|&f| {
                b.face(f).unwrap().boundary().all(|m| b.vertex_points().find(|(v, _)| *v == m.vertex()).unwrap().1.z == 0.0)
            }).collect();
            let mut line = String::new();
            for m in ["off", "", "noends"] {
                mt::set(m);
                mt::take();
                let got = short(&embedded(&of, flat.clone(), band(), budgets).verdict);
                let (asked, fired, ms) = mt::take();
                line += &format!(" [{m}] asked {asked} fired {fired} {ms:.2}ms {got}");
            }
            println!("pair whole3 {whole3} {by}e: faces {} unread {} sides {}{line}", flat.len(), read.unread.len(), read.sides.len());
        }
    }
}
