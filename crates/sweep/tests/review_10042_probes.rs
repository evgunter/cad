//! Review probes for PR 10042 (a straight edge lying in another solid's
//! curved face): the gate's side reading against a closed-form germ at
//! the line, over a grid of wedges and round pieces on a rod, a bore and
//! a plate; the producer, the carry and the confirm through the Boolean
//! door; and the findings, each red at the reviewed head `de0b50eecd`
//! (`finding_*`). `review_10042_mutants.patch` beside this file switches
//! each mutant of the new code on by `R1_MUT=<name>`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use crate::line_contact_support::{circle, rect, tol};

use geom_core::{Band, Point3};
use profile::test_support::bulge_loop;
use profile::{ProfileLoop, SketchPlane};
use sweep::test_support::{corners, extruded};
use topo::{Body, Built, Cell, EdgeKey, FaceKey, ValidationError, VertexKey};

fn over(loops: Vec<ProfileLoop<f64>>, z0: f64, h: f64) -> Body<f64> {
    let plane = SketchPlane::xy_at(Point3::new(0.0, 0.0, z0));
    extruded(plane, loops, h, tol())
}

struct Pose {
    body: Body<f64>,
    edge: EdgeKey,
    ends: [VertexKey; 2],
    face: FaceKey,
}

fn posed(host: &Body<f64>, piece: &Body<f64>, x: f64) -> Option<Pose> {
    let line = [0.2, 0.8].map(|z| Point3::new(x, 0.0, z));
    let mut body = host.clone();
    topo::graft_disjoint(&mut body, piece).unwrap();
    let at = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
    let on = |a, b| {
        [a, b]
            .into_iter()
            .zip(line)
            .all(|(v, p)| (at(v) - p).norm() < 1e-6)
    };
    let pieces: Vec<_> = body
        .edges()
        .filter_map(|(e, _)| Some((e, body.edge_vertices(e)?)))
        .filter(|&(_, (a, b))| on(a, b) || on(b, a))
        .collect();
    let [(edge, (a, b))] = pieces[..] else {
        return None;
    };
    let mid = line[0] + (line[1] - line[0]) * 0.5;
    let faces: Vec<FaceKey> = host
        .faces()
        .map(|(f, _)| f)
        .filter(|&f| {
            let held = topo::test_support::face_holds(host, f, mid, Band::linear(tol()).unwrap());
            matches!(held, Ok(Some(topo::FaceContainment::In)))
        })
        .collect();
    let [face] = faces[..] else {
        return None;
    };
    Some(Pose {
        body,
        edge,
        ends: [a, b],
        face,
    })
}

fn gate(pose: &Pose) -> Vec<ValidationError> {
    let line = (Cell::Edge(pose.edge), Cell::Face(pose.face));
    let rests = pose
        .ends
        .iter()
        .map(|&v| (Cell::Vertex(v), Cell::Face(pose.face)));
    let records = topo::test_support::records(&pose.body, core::iter::once(line).chain(rests));
    match topo::finish(Built::of(pose.body.clone()).recording(records), tol()) {
        Ok(_) => Vec::new(),
        Err(refused) => refused.as_slice().to_vec(),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Said {
    Clear,
    Crossing,
    Other,
}

fn said(found: &[ValidationError]) -> Said {
    match found {
        [] => Said::Clear,
        [ValidationError::TouchInterference { .. }] => Said::Crossing,
        _ => Said::Other,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Host {
    Rod,
    Bore,
    Plate,
}

impl Host {
    fn body(self) -> Body<f64> {
        match self {
            Host::Rod => over(vec![circle((0.0, 0.0), 1.0, PI / 2.0)], 0.0, 1.0),
            Host::Bore => over(
                vec![
                    rect(-2.0, -2.0, 2.0, 2.0),
                    circle((0.0, 0.0), 1.0, PI / 2.0),
                ],
                0.0,
                1.0,
            ),
            Host::Plate => over(vec![rect(-2.0, -1.0, 2.0, 0.0)], 0.0, 1.0),
        }
    }
    /// The tip, and the angle of the host's outward normal there.
    fn tip(self) -> ((f64, f64), f64) {
        match self {
            Host::Rod => ((1.0, 0.0), 0.0),
            Host::Bore => ((1.0, 0.0), PI),
            Host::Plate => ((0.0, 0.0), PI / 2.0),
        }
    }
    /// Whether the host's material holds the germ of direction `phi`
    /// (radians) at the tip: `None` within `slack` of its tangent.
    fn holds(self, phi: f64, slack: f64) -> Option<bool> {
        let (_, n) = self.tip();
        let c = (phi - n).cos();
        if c.abs() < slack {
            // Tangent: a rod falls away, a bore closes in, a plate is on it.
            return match self {
                Host::Rod => Some(false),
                Host::Bore => Some(true),
                Host::Plate => None,
            }
            .filter(|_| c.abs() < 1e-14);
        }
        Some(c < 0.0)
    }
}

fn u(a: f64) -> (f64, f64) {
    (a.cos(), a.sin())
}

/// A dart with its tip at `tip`, its material from `t1` counter-clockwise
/// to `t2`.
fn dart(tip: (f64, f64), t1: f64, t2: f64) -> Body<f64> {
    let w = t2 - t1;
    let (a, b, c) = (u(t1), u(t2), u(t1 + w / 2.0));
    let section = [
        tip,
        (tip.0 + 0.3 * a.0, tip.1 + 0.3 * a.1),
        (tip.0 + 0.6 * c.0, tip.1 + 0.6 * c.1),
        (tip.0 + 0.3 * b.0, tip.1 + 0.3 * b.1),
    ];
    over(vec![bulge_loop(corners(&section))], 0.2, 0.6)
}

fn angles() -> Vec<(String, f64)> {
    let mut out: Vec<(String, f64)> = (0..12)
        .map(|k| (format!("{}", 30 * k), f64::from(30 * k).to_radians()))
        .collect();
    for base in [0.0_f64, 90.0, 180.0, 270.0] {
        for d in [1e-2_f64, 1e-4, 1e-6] {
            for s in [-1.0, 1.0] {
                out.push((format!("{base}{:+e}", s * d), base.to_radians() + s * d));
            }
        }
    }
    out
}

/// Every dart on every host: the gate's word against the germ's.
#[test]
fn darts_against_the_germ() {
    let mut wrong = Vec::new();
    let mut tally = std::collections::BTreeMap::new();
    for host in [Host::Rod, Host::Bore, Host::Plate] {
        let body = host.body();
        let (tip, _) = host.tip();
        for (n1, t1) in angles() {
            for (n2, t2) in angles() {
                let mut w = t2 - t1;
                if w <= 0.0 {
                    w += 2.0 * PI;
                }
                if !(0.08..=6.2).contains(&w) || (w - PI).abs() < 0.02 {
                    continue;
                }
                let t2 = t1 + w;
                // The germ: the wedge's two walls and a fan inside it.
                let slack = 3e-5;
                let walls = [host.holds(t1, slack), host.holds(t2, slack)];
                let inside = (1..200)
                    .map(|k| t1 + w * f64::from(k) / 200.0)
                    .any(|phi| host.holds(phi, 1e-3) == Some(true));
                let truth = if inside || walls.contains(&Some(true)) {
                    Some(true)
                } else if walls.contains(&None) {
                    None
                } else {
                    Some(false)
                };
                let Some(pose) = posed(&body, &dart(tip, t1, t2), tip.0) else {
                    eprintln!("{host:?} {n1}..{n2}: no pose");
                    continue;
                };
                let found = gate(&pose);
                let got = said(&found);
                *tally.entry((host, truth, got)).or_insert(0_usize) += 1;
                let bad = matches!(
                    (truth, got),
                    (Some(true), Said::Clear) | (Some(false), Said::Crossing)
                );
                if bad || (got == Said::Other && truth.is_some()) {
                    let line =
                        format!("{host:?} {n1}..{n2}: germ {truth:?}, gate {got:?} {found:?}");
                    if bad {
                        wrong.push(line);
                    } else {
                        eprintln!("OTHER {line}");
                    }
                }
            }
        }
    }
    eprintln!("{tally:#?}");
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// A round piece through the tip, its seam on the line: `alpha` the angle
/// of its outward normal at the tip, `rho` its radius; `hole` where the
/// piece is a block with that circle bored out of it (the normal then
/// points into the hole).
fn round(tip: (f64, f64), alpha: f64, rho: f64, hole: bool) -> Body<f64> {
    let n = u(alpha);
    if hole {
        let c = (tip.0 + rho * n.0, tip.1 + rho * n.1);
        over(
            vec![rect(-9.0, -9.0, 9.0, 9.0), circle(c, rho, alpha)],
            0.2,
            0.6,
        )
    } else {
        let c = (tip.0 - rho * n.0, tip.1 - rho * n.1);
        over(vec![circle(c, rho, alpha)], 0.2, 0.6)
    }
}

/// Round pieces: the gate's word against the closed form.
#[test]
fn rounds_against_the_closed_form() {
    let mut wrong = Vec::new();
    for host in [Host::Rod, Host::Bore, Host::Plate] {
        let body = host.body();
        let (tip, normal) = host.tip();
        for hole in [false, true] {
            for rho in [0.25, 0.5, 0.999, 1.0, 1.001, 1.5, 3.0] {
                for (name, off) in [
                    ("anti", PI),
                    ("with", 0.0),
                    ("anti+1e-3", PI + 1e-3),
                    ("anti-1e-5", PI - 1e-5),
                    ("with+1e-3", 1e-3),
                    ("square", PI / 2.0),
                    ("60", PI / 3.0),
                    ("150", 5.0 * PI / 6.0),
                ] {
                    // The piece's material normal at the tip against the host's.
                    let alpha = normal + off;
                    // A solid round's material is behind its normal; a hole's too.
                    let truth: Option<bool> = match (name, hole, host) {
                        // Material normals opposed: second order decides.
                        ("anti", false, Host::Rod | Host::Plate) => Some(false),
                        // A rod in a bore: clear up to the bore's radius.
                        ("anti", false, Host::Bore) => Some(rho > 1.0),
                        // A hole about a rod: clear from the rod's radius.
                        ("anti", true, Host::Rod) => Some(rho < 1.0),
                        ("anti", true, Host::Bore | Host::Plate) => Some(true),
                        ("anti+1e-3" | "anti-1e-5", ..) => None,
                        _ => Some(true),
                    };
                    let Some(pose) = posed(&body, &round(tip, alpha, rho, hole), tip.0) else {
                        eprintln!("{host:?} hole={hole} rho={rho} {name}: no pose");
                        continue;
                    };
                    let found = gate(&pose);
                    let got = said(&found);
                    let line = format!(
                        "{host:?} hole={hole} rho={rho} {name}: truth {truth:?}, gate {got:?} {found:?}"
                    );
                    match (truth, got) {
                        (Some(true), Said::Clear) | (Some(false), Said::Crossing) => {
                            wrong.push(line);
                        }
                        (Some(a), b) if (b == Said::Crossing) == a && b != Said::Other => {}
                        _ => eprintln!("NOTE {line}"),
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

// ---------------------------------------------------------------------
// Through the Boolean door.

use crate::mate2_common::boolean_body;
use sweep::test_support::{prism_on, sketch_from_axes};
use topo::{AtRestBody, BooleanResult, ContactKind};

fn ar(body: Body<f64>) -> AtRestBody<f64> {
    topo::test_support::finished("an operand", body, tol())
}

fn wedge_at(angle: f64, z0: f64, h: f64) -> AtRestBody<f64> {
    let n = u(angle);
    let tip = n;
    let base = |side: f64| {
        (
            tip.0 + 0.5 * n.0 - side * n.1,
            tip.1 + 0.5 * n.1 + side * n.0,
        )
    };
    let section = [tip, base(-0.2), base(0.2)];
    ar(over(vec![bulge_loop(corners(&section))], z0, h))
}

fn tunnel_at(angle: f64) -> AtRestBody<f64> {
    let n = u(angle);
    let tip = n;
    let base = |side: f64| {
        (
            tip.0 - 0.5 * n.0 - side * n.1,
            tip.1 - 0.5 * n.1 + side * n.0,
        )
    };
    let section = [tip, base(0.2), base(-0.2)];
    ar(over(vec![bulge_loop(corners(&section))], -0.5, 2.0))
}

/// One line per record kind, and for each edge-face record whether its
/// face holds the edge's middle and the edge's two ends.
fn report(
    what: &str,
    r: Result<BooleanResult<f64>, topo::BooleanError>,
) -> Option<AtRestBody<f64>> {
    let b = match r {
        Ok(BooleanResult::Body(b)) => b,
        Ok(BooleanResult::Empty) => {
            eprintln!("REPORT {what}: empty");
            return None;
        }
        Err(e) => {
            let s = format!("{e:?}");
            eprintln!("REPORT {what}: REFUSED {}", &s[..s.len().min(300)]);
            return None;
        }
    };
    let c = b.contacts();
    let band = Band::linear(tol()).unwrap();
    let body: &Body<f64> = &b.body;
    let mut efs = Vec::new();
    for (e, f) in c.edge_face() {
        let (a, z) = body.edge_vertices(e).unwrap();
        let at = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
        let (pa, pz) = (at(a), at(z));
        let mid = pa + (pz - pa) * 0.5;
        let held = topo::test_support::face_holds(body, f, mid, band);
        let kind = match body.face_surface(f) {
            Ok(geom::Surface::Cylinder { .. }) => "cyl",
            Ok(geom::Surface::Plane { .. }) => "plane",
            Ok(geom::Surface::Cone { .. }) => "cone",
            _ => "other",
        };
        efs.push(format!(
            "[{kind} ({:.3},{:.3},{:.3})-({:.3},{:.3},{:.3}) mid {:?}]",
            pa.x, pa.y, pa.z, pz.x, pz.y, pz.z, held
        ));
    }
    eprintln!(
        "REPORT {what}: solids {} bar {:?} vv {} vf {} ve {} ee {} ef {} ff {} {}",
        body.solids().count(),
        b.body.bar(),
        c.vertex_vertex().count(),
        c.vertex_face().count(),
        c.vertex_edge().count(),
        c.edge_edge().count(),
        c.edge_face().count(),
        c.face_face().count(),
        efs.join(" ")
    );
    Some(b.body)
}

fn rod() -> AtRestBody<f64> {
    ar(Host::Rod.body())
}

fn all_ops(what: &str, a: &AtRestBody<f64>, b: &AtRestBody<f64>) {
    report(&format!("{what} a∪b"), topo::union(a, b, tol()));
    report(&format!("{what} b∪a"), topo::union(b, a, tol()));
    report(&format!("{what} a∖b"), topo::subtract(a, b, tol()));
    report(&format!("{what} b∖a"), topo::subtract(b, a, tol()));
    report(&format!("{what} a∩b"), topo::intersect(a, b, tol()));
    report(&format!("{what} b∩a"), topo::intersect(b, a, tol()));
}

#[test]
fn producer_a1_wedge_in_the_wall() {
    all_ops("A1 short wedge", &rod(), &wedge_at(0.0, 0.2, 0.6));
    all_ops("A2 long wedge", &rod(), &wedge_at(0.0, -0.5, 2.0));
    all_ops("A2b flush wedge", &rod(), &wedge_at(0.0, 0.0, 1.0));
    all_ops("A2c half-out wedge", &rod(), &wedge_at(0.0, 0.5, 1.0));
}

#[test]
fn producer_a3_a_cover_over_a_bore() {
    let bore = ar(Host::Bore.body());
    let cover = ar(over(vec![rect(0.5, -1.9, 1.9, 1.9)], 1.0, 0.2));
    report("A3 bore∪cover", topo::union(&bore, &cover, tol()));
    report("A3 cover∪bore", topo::union(&cover, &bore, tol()));
    // A plug: a box inside the bore, two of its vertical edges chords'
    // ends... its edges at (0.6, ±0.8) lie on the wall as rulings.
    let plug = ar(over(vec![rect(-0.6, -0.8, 0.6, 0.8)], 0.2, 0.6));
    all_ops("A3b plug in bore", &bore, &plug);
}

#[test]
fn producer_a4_near_misses() {
    for gap in [1e-6, -1e-6, 1e-8, 3e-10] {
        let n = (1.0 + gap, 0.0);
        let section = [n, (n.0 + 0.5, -0.2), (n.0 + 0.5, 0.2)];
        let w = ar(over(vec![bulge_loop(corners(&section))], 0.2, 0.6));
        report(
            &format!("A4 gap {gap:e} rod∪w"),
            topo::union(&rod(), &w, tol()),
        );
        report(
            &format!("A4 gap {gap:e} w∪rod"),
            topo::union(&w, &rod(), tol()),
        );
    }
}

#[test]
fn producer_a5_along_the_seam() {
    all_ops(
        "A5 wedge on the seam",
        &rod(),
        &wedge_at(PI / 2.0, 0.2, 0.6),
    );
    all_ops(
        "A5b long wedge on the seam",
        &rod(),
        &wedge_at(PI / 2.0, -0.5, 2.0),
    );
}

#[test]
fn producer_a6_over_a_pocket() {
    let pocket = ar(over(vec![rect(0.8, -0.1, 1.2, 0.1)], 0.4, 0.2));
    let Some(pocketed) = report("A6 rod∖pocket", topo::subtract(&rod(), &pocket, tol())) else {
        return;
    };
    all_ops(
        "A6 wedge over the pocket",
        &pocketed,
        &wedge_at(0.0, 0.1, 0.8),
    );
    all_ops(
        "A6b long wedge over the pocket",
        &pocketed,
        &wedge_at(0.0, -0.5, 2.0),
    );
}

#[test]
fn carry_b1_divided_more_than_once() {
    for wedge in [0.6, 0.0, -1.0] {
        let Some(both) = report(
            &format!("B1 wedge {wedge}"),
            topo::union(&rod(), &wedge_at(wedge, -0.5, 2.0), tol()),
        ) else {
            continue;
        };
        for order in [
            [-0.6, 0.3, 1.2],
            [1.2, 0.3, -0.6],
            [0.3, -0.6, 1.2],
            [0.3, 1.2, -0.6],
        ] {
            let mut cur = both.clone();
            for (i, t) in order.iter().enumerate() {
                let what = format!("B1 wedge {wedge} cuts {:?}", &order[..=i]);
                match report(&what, topo::subtract(&cur, &tunnel_at(*t), tol())) {
                    Some(next) => cur = next,
                    None => break,
                }
            }
        }
    }
}

#[test]
fn carry_b2_the_parting_crosses_the_line() {
    let plate = ar(Host::Plate.body());
    let wedge = {
        let section = [(1.0, 0.0), (1.2, 0.5), (0.8, 0.5)];
        ar(over(vec![bulge_loop(corners(&section))], -0.5, 2.0))
    };
    let Some(both) = report("B2 plate∪wedge", topo::union(&plate, &wedge, tol())) else {
        return;
    };
    // A tunnel along x, its ridge on the plate's face at z = 0.5.
    let plane = sketch_from_axes(
        Point3::new(-2.5, 0.0, 0.0),
        geom_core::Vec3::unit_y(),
        geom_core::Vec3::unit_z(),
        tol(),
    );
    let cross = ar(prism_on(
        plane,
        corners(&[(0.0, 0.5), (-0.5, 0.7), (-0.5, 0.3)]),
        5.0,
        tol(),
    ));
    report(
        "B2 (plate∪wedge)∖cross",
        topo::subtract(&both, &cross, tol()),
    );
    // The same with the tunnel cut first.
    if let Some(cut) = report("B2 plate∖cross", topo::subtract(&plate, &cross, tol())) {
        report("B2 (plate∖cross)∪wedge", topo::union(&cut, &wedge, tol()));
        report("B2 wedge∪(plate∖cross)", topo::union(&wedge, &cut, tol()));
    }
    // A tunnel short of the line and one ending on it.
    for (name, x1) in [("short of", 0.5), ("ending on", 1.0), ("just past", 1.1)] {
        let cross = ar(prism_on(
            plane,
            corners(&[(0.0, 0.5), (-0.5, 0.7), (-0.5, 0.3)]),
            2.5 + x1,
            tol(),
        ));
        report(
            &format!("B2 tunnel {name} the line"),
            topo::subtract(&both, &cross, tol()),
        );
    }
}

/// A true record mutated: what the gate says.
#[test]
fn confirm_d_a_true_record_mutated() {
    let Some(both) = report(
        "D rod∪wedge",
        topo::union(&rod(), &wedge_at(0.0, 0.2, 0.6), tol()),
    ) else {
        return;
    };
    let body: Body<f64> = (*both).clone();
    let rows: Vec<[Cell; 2]> = both
        .records()
        .rows()
        .iter()
        .map(|r| r.record.cells())
        .collect();
    eprintln!("D rows: {rows:?}");
    let gate = |what: &str, pairs: Vec<[Cell; 2]>| {
        let records = topo::test_support::records(&body, pairs.into_iter().map(|[a, b]| (a, b)));
        match topo::finish(Built::of(body.clone()).recording(records), tol()) {
            Ok(b) => eprintln!("D {what}: finished at {:?}", b.bar()),
            Err(refused) => {
                let s = format!("{:?}", refused.as_slice());
                eprintln!("D {what}: {}", &s[..s.len().min(400)]);
            }
        }
    };
    gate("as recorded", rows.clone());
    gate("no records", Vec::new());
    for skip in 0..rows.len() {
        let mut less = rows.clone();
        let gone = less.remove(skip);
        gate(&format!("without {gone:?}"), less);
    }
    let Some(&[Cell::Edge(edge), Cell::Face(face)]) = rows
        .iter()
        .find(|r| matches!(r, [Cell::Edge(_), Cell::Face(_)]))
    else {
        eprintln!("D: no edge-face row");
        return;
    };
    // The line named in every other face, and every other edge in its face.
    for (f, _) in body.faces().filter(|&(f, _)| f != face) {
        let mut other = rows.clone();
        other.retain(|r| r != &[Cell::Edge(edge), Cell::Face(face)]);
        other.push([Cell::Edge(edge), Cell::Face(f)]);
        if topo::Contact::new(&body, Cell::Edge(edge), Cell::Face(f)).is_ok() {
            gate(&format!("the line in face {f:?}"), other);
        }
    }
    for (e, _) in body.edges().filter(|&(e, _)| e != edge) {
        if topo::Contact::new(&body, Cell::Edge(e), Cell::Face(face)).is_err() {
            continue;
        }
        let mut other = rows.clone();
        other.push([Cell::Edge(e), Cell::Face(face)]);
        gate(&format!("edge {e:?} added in the face"), other);
    }
    let _ = ContactKind::EdgeFace(edge, face);
}

/// The line contact inside one solid: a bridge joins the wedge to the rod.
#[test]
fn confirm_d2_within_one_solid() {
    let Some(both) = report(
        "D2 rod∪wedge",
        topo::union(&rod(), &wedge_at(0.0, 0.2, 0.6), tol()),
    ) else {
        return;
    };
    let bridge = ar(over(vec![rect(0.5, 0.15, 1.45, 0.4)], 0.3, 0.4));
    report("D2 (rod∪wedge)∪bridge", topo::union(&both, &bridge, tol()));
    report("D2 bridge∪(rod∪wedge)", topo::union(&bridge, &both, tol()));
}

// ---------------------------------------------------------------------
// Findings, each red at the reviewed head.

/// A flat wall of the edge leans a hundredth of a radian off a bore's
/// wall into the cavity and is back through the bore 0.02 from the line,
/// 0.3 long: the piece stands in the host's material along the very wall
/// the side reading read. The gate finishes the body at tier 3'.
#[test]
fn finding_a_wall_back_through_the_face_within_its_run_reads_clear() {
    let host = Host::Bore;
    let (tip, _) = host.tip();
    let (t1, t2) = (PI / 2.0 + 1e-2, PI);
    // The wall's far end, in the host's material.
    let far = (tip.0 + 0.3 * t1.cos(), tip.1 + 0.3 * t1.sin());
    assert!(far.0.hypot(far.1) > 1.04, "the wall ends inside the block");
    let pose = posed(&host.body(), &dart(tip, t1, t2), tip.0).unwrap();
    let found = gate(&pose);
    assert!(
        !found.is_empty(),
        "the gate finished a piece whose wall runs 0.28 through the host's material"
    );
}

/// The planar twin, for the comparison: a round wall leaning a
/// thousandth off a plate and back through it is not read clear (the
/// chord reading reads the arc's far point).
#[test]
fn the_planar_twin_is_not_read_clear() {
    let host = Host::Plate;
    let (tip, normal) = host.tip();
    let pose = posed(
        &host.body(),
        &round(tip, normal + PI + 1e-3, 0.5, false),
        tip.0,
    )
    .unwrap();
    let found = gate(&pose);
    eprintln!("planar twin: {found:?}");
    assert!(!found.is_empty());
}

fn gate_rows(what: &str, body: &Body<f64>, pairs: &[[Cell; 2]]) -> bool {
    let records = topo::test_support::records(body, pairs.iter().map(|&[a, b]| (a, b)));
    match topo::finish(Built::of(body.clone()).recording(records), tol()) {
        Ok(b) => {
            eprintln!("GATE {what}: finished at {:?}", b.bar());
            true
        }
        Err(refused) => {
            let s = format!("{:?}", refused.as_slice());
            eprintln!("GATE {what}: {}", &s[..s.len().min(400)]);
            false
        }
    }
}

/// A wedge's edge runs over a pocket in a rod's wall: two runs inside
/// the face, each ending inside the edge on an arc of the pocket's ring.
/// With the record of one of the two crossings taken away, the run it
/// ended has an end no record bounds; the confirm takes the other
/// crossing's record for it.
#[test]
fn finding_a_run_end_inside_the_edge_is_backed_by_any_crossing() {
    let pocket = ar(over(vec![rect(0.8, -0.1, 1.2, 0.1)], 0.4, 0.2));
    let pocketed = report("pocketed", topo::subtract(&rod(), &pocket, tol())).unwrap();
    let both = report(
        "pocketed∪wedge",
        topo::union(&pocketed, &wedge_at(0.0, 0.1, 0.8), tol()),
    )
    .unwrap();
    let body: Body<f64> = (*both).clone();
    let rows: Vec<[Cell; 2]> = both
        .records()
        .rows()
        .iter()
        .map(|r| r.record.cells())
        .collect();
    assert!(gate_rows("as recorded", &body, &rows));
    let crossings: Vec<usize> = (0..rows.len())
        .filter(|&i| matches!(rows[i], [Cell::Edge(_), Cell::Edge(_)]))
        .collect();
    assert_eq!(crossings.len(), 2, "{rows:?}");
    let without = |gone: &[usize]| -> Vec<[Cell; 2]> {
        (0..rows.len())
            .filter(|i| !gone.contains(i))
            .map(|i| rows[i])
            .collect()
    };
    assert!(
        !gate_rows("neither crossing", &body, &without(&crossings)),
        "both inner ends unbounded"
    );
    for &gone in &crossings {
        assert!(
            !gate_rows(
                &format!("without {:?}", rows[gone]),
                &body,
                &without(&[gone])
            ),
            "one inner end unbounded, and the gate finished"
        );
    }
}

/// The line along a pocket's ruling for part of its length, and touching
/// a pocket's corner without crossing its ring.
#[test]
fn runs_c_along_and_touching_a_ring() {
    let pocket = ar(over(vec![rect(0.8, -0.1, 1.2, 0.1)], 0.4, 0.2));
    let pocketed = report("C pocketed", topo::subtract(&rod(), &pocket, tol())).unwrap();
    let side = (0.1_f64).asin();
    for (name, z0, h) in [
        ("short", 0.1, 0.8),
        ("long", -0.5, 2.0),
        ("ending on it", 0.1, 0.4),
    ] {
        let w = wedge_at(side, z0, h);
        report(
            &format!("C along the ring, {name}, p∪w"),
            topo::union(&pocketed, &w, tol()),
        );
        report(
            &format!("C along the ring, {name}, w∪p"),
            topo::union(&w, &pocketed, tol()),
        );
    }
    let plane = sketch_from_axes(
        Point3::new(0.8, 0.0, 0.0),
        geom_core::Vec3::unit_y(),
        geom_core::Vec3::unit_z(),
        tol(),
    );
    let notch = ar(prism_on(
        plane,
        corners(&[(0.0, 0.5), (0.2, 0.4), (0.2, 0.6)]),
        0.4,
        tol(),
    ));
    if let Some(notched) = report("C notched", topo::subtract(&rod(), &notch, tol())) {
        for (name, z0, h) in [
            ("short", 0.1, 0.8),
            ("long", -0.5, 2.0),
            ("ending on it", 0.1, 0.4),
        ] {
            let w = wedge_at(0.0, z0, h);
            report(
                &format!("C touching the ring, {name}, n∪w"),
                topo::union(&notched, &w, tol()),
            );
            report(
                &format!("C touching the ring, {name}, w∪n"),
                topo::union(&w, &notched, tol()),
            );
        }
    }
}

/// A wedge's edge tilted in the rod's tangent plane, both its ends on the
/// rod's wall and its middle a sagitta inside it: a chord, not a ruling.
#[test]
fn producer_a7_a_chord_whose_ends_alone_are_on_the_wall() {
    for sagitta in [0.0_f64, 3e-10, 3e-9, 3e-8, 1e-6, 1e-3] {
        // Half the chord's run round the wall.
        let half = (2.0 * sagitta).sqrt();
        let x0 = (1.0 - half * half).sqrt();
        let (p0, p1) = (Point3::new(x0, -half, 0.2), Point3::new(x0, half, 0.8));
        let d = (p1 - p0).normalize();
        let ux = geom_core::Vec3::unit_x();
        let plane = sketch_from_axes(p0, ux, d.cross(ux), tol());
        let w = ar(prism_on(
            plane,
            corners(&[(0.0, 0.0), (0.5, -0.2), (0.5, 0.2)]),
            (p1 - p0).norm(),
            tol(),
        ));
        report(
            &format!("A7 sagitta {sagitta:e} rod∪w"),
            topo::union(&rod(), &w, tol()),
        );
        report(
            &format!("A7 sagitta {sagitta:e} w∪rod"),
            topo::union(&w, &rod(), tol()),
        );
    }
}

/// What the bend term is for, which no test of the PR pins: a flat wall
/// leaning 3e-5 off a bore's wall into the cavity parts from it by at
/// most 4.5e-10 before it is back through it. Its lean is decided at its
/// run; only the bend keeps the side in band. Green at the head, and red
/// with `back` set to zero in `census::wall_beside`.
#[test]
fn the_bend_keeps_a_grazing_lean_in_band() {
    let host = Host::Bore;
    let (tip, _) = host.tip();
    let pose = posed(&host.body(), &dart(tip, PI / 2.0 + 3e-5, PI), tip.0).unwrap();
    let found = gate(&pose);
    assert_eq!(said(&found), Said::Other, "{found:?}");
}

// ---------------------------------------------------------------------
// The fix pass (`5df5fc5517`): the wall's second meeting.

fn bore_ar() -> AtRestBody<f64> {
    ar(Host::Bore.body())
}

/// A piece in the unit bore, its edge at `(1, 0)`: one wall to the point
/// at `angle` round the bore and `reach` of its radius, the other to a
/// point inside the cavity.
fn chorded(angle: f64, reach: f64, z0: f64, h: f64) -> Body<f64> {
    let b = (reach * angle.cos(), reach * angle.sin());
    let c = (0.5 * (angle + 0.6).cos(), 0.5 * (angle + 0.6).sin());
    over(vec![bulge_loop(corners(&[(1.0, 0.0), b, c]))], z0, h)
}

/// What the gate says of `piece` in `host`, its edge at `(1, 0)`.
fn word(host: &Body<f64>, piece: &Body<f64>) -> String {
    let Some(pose) = posed(host, piece, 1.0) else {
        return "no pose".into();
    };
    let found = gate(&pose);
    let s = format!("{:?} {found:?}", said(&found));
    s[..s.len().min(230)].to_string()
}

/// A wall ending short of, on and past the bore, in either half of it.
#[test]
fn back_v1_a_wall_ending_at_the_bore() {
    let host = Host::Bore.body();
    let mut wrong = Vec::new();
    for angle in [1.0_f64, 2.0, 3.0, 0.02, 0.3] {
        for gap in [-1e-2, -1e-6, -3e-8, -3e-9, 0.0, 3e-9, 3e-8, 1e-6, 1e-3, 0.1] {
            let got = word(&host, &chorded(angle, 1.0 + gap, 0.2, 0.6));
            eprintln!("V1 angle {angle} gap {gap:e}: {got}");
            if gap <= 0.0 && got.starts_with("Crossing") {
                wrong.push(format!("angle {angle} gap {gap:e}: {got}"));
            }
            if gap >= 1e-6 && got.starts_with("Clear") {
                wrong.push(format!("MISSED angle {angle} gap {gap:e}: {got}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The bore opened by a keyway where the wall comes back: the cylinder's
/// face is not there, and the piece stands in the keyway clear.
#[test]
fn back_v2_a_keyway_at_the_second_meeting() {
    let keyway = |z0: f64, h: f64| ar(over(vec![rect(-1.6, -0.5, -0.8, 0.5)], z0, h));
    let angle = 170.0_f64.to_radians();
    for (name, key, piece, valid) in [
        (
            "keyway all along",
            keyway(-0.5, 2.0),
            chorded(angle, 1.2, 0.2, 0.6),
            true,
        ),
        (
            "window, piece inside it",
            keyway(0.1, 0.8),
            chorded(angle, 1.2, 0.2, 0.6),
            true,
        ),
        (
            "window, piece longer",
            keyway(0.4, 0.2),
            chorded(angle, 1.2, 0.2, 0.6),
            false,
        ),
        (
            "window beside the piece",
            keyway(0.85, 0.1),
            chorded(angle, 1.2, 0.2, 0.6),
            false,
        ),
    ] {
        let Some(host) = report(
            &format!("V2 {name} host"),
            topo::subtract(&bore_ar(), &key, tol()),
        ) else {
            continue;
        };
        let got = word(&host, &piece);
        eprintln!("V2 {name}: valid {valid}: {got}");
        assert!(
            !(valid && got.starts_with("Crossing")),
            "{name}: a valid body called a crossing: {got}"
        );
        assert!(
            !(!valid && got.starts_with("Clear")),
            "{name}: missed: {got}"
        );
    }
}

/// Long darts on the bore: every wall into the cavity is back through the
/// bore within its length, so no wedge on the cavity's side is clear.
#[test]
fn back_v3_long_darts_in_the_bore() {
    let host = Host::Bore.body();
    let mut wrong = Vec::new();
    for (n1, t1) in angles() {
        for (n2, t2) in angles() {
            let mut w = t2 - t1;
            if w <= 0.0 {
                w += 2.0 * PI;
            }
            if !(0.08..=3.0).contains(&w) {
                continue;
            }
            let t2 = t1 + w;
            let (a, b, c) = (u(t1), u(t2), u(t1 + w / 2.0));
            let section = [
                (1.0, 0.0),
                (1.0 + 2.5 * a.0, 2.5 * a.1),
                (1.0 + 3.0 * c.0, 3.0 * c.1),
                (1.0 + 2.5 * b.0, 2.5 * b.1),
            ];
            let piece = over(vec![bulge_loop(corners(&section))], 0.2, 0.6);
            let got = word(&host, &piece);
            if got.starts_with("Clear") {
                wrong.push(format!("{n1}..{n2}: {got}"));
            }
        }
    }
    eprintln!("V3 clear: {}", wrong.len());
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// A plug in a bore, joined to the block by a bar: the plug's edges lie in
/// a face of their own solid, and each of its sides ends on that face.
#[test]
fn back_v5_a_plug_in_its_own_bore() {
    let plug = ar(over(vec![rect(-0.6, -0.8, 0.6, 0.8)], 0.2, 0.6));
    let Some(both) = report("V5 bore∪plug", topo::union(&bore_ar(), &plug, tol())) else {
        panic!("the plug in the bore builds");
    };
    let bar = ar(over(vec![rect(-0.3, 0.5, 0.3, 1.5)], 0.4, 0.2));
    let one = report("V5 (bore∪plug)∪bar", topo::union(&both, &bar, tol()));
    let two = report("V5 bar∪(bore∪plug)", topo::union(&bar, &both, tol()));
    assert!(one.is_some() && two.is_some());
    // A plug of five sides, no two of its corners mirror images.
    let five = [0.0_f64, 1.1, 2.3, 3.9, 5.2].map(|a| (a.cos(), a.sin()));
    let plug = ar(over(vec![bulge_loop(corners(&five))], 0.2, 0.6));
    let both = report("V5 bore∪five", topo::union(&bore_ar(), &plug, tol()));
    let other = report("V5 five∪bore", topo::union(&plug, &bore_ar(), tol()));
    assert!(both.is_some() && other.is_some());
}

/// What the gate says of `piece` in `host`, its edge at `(x, 0)`.
fn word_at(host: &Body<f64>, piece: &Body<f64>, x: f64) -> String {
    let Some(pose) = posed(host, piece, x) else {
        return "no pose".into();
    };
    let found = gate(&pose);
    let s = format!("{:?} {found:?}", said(&found));
    s[..s.len().min(200)].to_string()
}

/// A round wall, bulging either way, from the edge to the bore, short of
/// it, on it and past it; and the flat wall again at two other scales.
#[test]
fn back_v1r_round_walls_and_scales() {
    use geom_core::Point2;
    let mut wrong = Vec::new();
    let mut judge = |what: String, gap: f64, got: String| {
        eprintln!("V1r {what} gap {gap:e}: {got}");
        if gap <= 0.0 && got.starts_with("Crossing") {
            wrong.push(format!("{what} gap {gap:e}: {got}"));
        }
        if gap >= 1e-6 && got.starts_with("Clear") {
            wrong.push(format!("MISSED {what} gap {gap:e}: {got}"));
        }
    };
    let gaps: [f64; 8] = [-1e-2, -1e-6, -3e-8, 0.0, 3e-8, 1e-6, 1e-3, 0.05];
    for scale in [1.0_f64, 0.01, 100.0] {
        let s = scale;
        let host = over(
            vec![
                rect(-2.0 * s, -2.0 * s, 2.0 * s, 2.0 * s),
                circle((0.0, 0.0), s, PI / 2.0),
            ],
            0.0,
            1.0,
        );
        for angle in [1.0_f64, 2.0, 3.0] {
            for bulge in [0.0, 0.2, -0.2] {
                if s != 1.0 && bulge != 0.0 {
                    continue;
                }
                for gap in gaps {
                    let reach = s + gap * if gap.abs() >= 1e-2 { s } else { 1.0 };
                    let b = Point2::new(reach * angle.cos(), reach * angle.sin());
                    let c =
                        Point2::new(0.6 * s * (angle + 1.5).cos(), 0.6 * s * (angle + 1.5).sin());
                    let section = vec![(Point2::new(s, 0.0), bulge), (b, 0.0), (c, 0.0)];
                    let piece = over(vec![bulge_loop(section)], 0.2, 0.6);
                    judge(
                        format!("scale {s} angle {angle} bulge {bulge}"),
                        gap,
                        word_at(&host, &piece, s),
                    );
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
