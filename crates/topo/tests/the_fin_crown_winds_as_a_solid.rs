//! **The fin crown is a solid.** Three reads of a body of planar
//! faces, each independent of the at-rest gate:
//! - the census, tier 3′ with no contacts
//!   (`topo::validate_pseudomanifold`), which decides every pair of cells
//!   at the run's band;
//! - an exact crossing test: every edge of each face against every face
//!   it shares no vertex with, orientations taken in integers. It counts
//!   strict piercings only, so it is blind to an edge with an end on the
//!   other face, and to coplanar or grazing contact; the census covers
//!   those at the band;
//! - a generalised winding number (each face's loops as a fan of signed
//!   solid angles, Van Oosterom–Strackee) about points just off every
//!   face. A solid's boundary winds 0 or 1 about every point off it.
//!
//! The fin crown ([`posed_fin_crown`]) passes all three at every pose. The
//! crown on the single-apex bottom `(0, 0.2, −0.6)` is no solid: the fan's
//! face on the fin's long edge `c0 c1` leans across the slit and cuts
//! through the faces beyond it, and the boundary winds −1 near the slit's
//! mouth. The census refuses it, and so does the at-rest gate, whose
//! embedding question reads two of the crossing faces.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common;
use common::meeting::{
    Pose, apex_pyramid, corners, crown_body, fin, fin_crown_body, posed_crown_kept,
    posed_fin_crown, poses,
};
use geom_core::{Band, Tol};
use num_bigint::BigInt;
use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, embedded};
use topo::{
    Body, BooleanResult, ContactRecords, LoopBoundary, ValidationError, union,
    validate_pseudomanifold,
};

fn t() -> Tol {
    Tol::witness()
}

type P = [f64; 3];

fn sub(a: P, b: P) -> P {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: P, b: P) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: P, b: P) -> P {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// The signed solid angle of the triangle `a b c` seen from `p`.
fn solid_angle(p: P, a: P, b: P, c: P) -> f64 {
    let (a, b, c) = (sub(a, p), sub(b, p), sub(c, p));
    let (la, lb, lc) = (dot(a, a).sqrt(), dot(b, b).sqrt(), dot(c, c).sqrt());
    let den = la * lb * lc + dot(a, b) * lc + dot(a, c) * lb + dot(b, c) * la;
    2.0 * dot(a, cross(b, c)).atan2(den)
}

/// Each face as its loops' corners, each loop run so that the face's
/// region carries its outward normal (its plane's normal by its sense),
/// with that normal. The solid-angle winding has two more copies
/// (`m5_pr12_fix_pass.rs`, `tangent_cover_on_cylinder_pairs.rs`) and no
/// shared home yet.
fn faces(body: &Body<f64>) -> Vec<(Vec<Vec<P>>, P)> {
    body.faces()
        .map(|(fk, f)| {
            let geom::Surface::Plane { frame, .. } = body.face_surface(fk).unwrap() else {
                panic!("the crown's faces are planar");
            };
            let normal = frame.axis();
            let s = if f.sense.same_sense() { 1.0 } else { -1.0 };
            let n = [s * normal.x, s * normal.y, s * normal.z];
            let loops = body
                .face(fk)
                .expect("a live face")
                .loops()
                .map(|(lk, _, _)| lk)
                .enumerate()
                .map(|(k, l)| {
                    let LoopBoundary::Cycle { first } = body.get_loop(l).unwrap().boundary else {
                        panic!("a loop of a finished planar body is a cycle");
                    };
                    let mut pts = Vec::new();
                    let mut h = first;
                    loop {
                        let he = body.get_half_edge(h).unwrap();
                        let v = body.get_vertex(he.start).unwrap();
                        let q = body.get_point(v.point).unwrap();
                        pts.push([q.x, q.y, q.z]);
                        h = he.next;
                        if h == first {
                            break;
                        }
                    }
                    let area = (0..pts.len()).fold([0.0; 3], |a, i| {
                        let c = cross(pts[i], pts[(i + 1) % pts.len()]);
                        [a[0] + c[0], a[1] + c[1], a[2] + c[2]]
                    });
                    if (k == 0) != (dot(area, n) > 0.0) {
                        pts.reverse();
                    }
                    pts
                })
                .collect();
            (loops, n)
        })
        .collect()
}

/// The winding number of the faces about `p`.
fn winding(fs: &[(Vec<Vec<P>>, P)], p: P) -> f64 {
    let mut sum = 0.0;
    for (loops, _) in fs {
        for l in loops {
            for i in 1..l.len() - 1 {
                sum += solid_angle(p, l[0], l[i], l[i + 1]);
            }
        }
    }
    sum / (4.0 * core::f64::consts::PI)
}

/// The windings, rounded, about points just off each face on either
/// side: from each face's outer loop's centroid towards each corner, a
/// fifth to 99% of the way, set off along the normal by 5e-8 to 1e-6.
/// Each lies within 1e-3 of a whole number before it is rounded (f64
/// solid angles of a sliver face seen from 1e-7 off it lose about 1e-5),
/// so a boundary that leaks reads as one.
fn windings(body: &Body<f64>) -> std::collections::BTreeSet<i64> {
    let fs = faces(body);
    let mut seen = std::collections::BTreeSet::new();
    for (loops, n) in &fs {
        let l = &loops[0];
        let m = l.len() as f64;
        let c = [0, 1, 2].map(|j| l.iter().map(|q| q[j]).sum::<f64>() / m);
        for q in l {
            for w in [0.2, 0.5, 0.8, 0.95, 0.99] {
                let at = [0, 1, 2].map(|j| c[j] + w * (q[j] - c[j]));
                for d in [-1e-6, -2e-7, -5e-8, 5e-8, 2e-7, 1e-6] {
                    let p = [0, 1, 2].map(|j| at[j] + d * n[j]);
                    let w = winding(&fs, p);
                    assert!((w - w.round()).abs() < 1e-3, "a winding of {w} at {p:?}");
                    seen.insert(w.round() as i64);
                }
            }
        }
    }
    seen
}

/// The fin's crown builds only where its fold is out of band.
fn fin_builds() -> bool {
    let builds = Band::linear(t()).unwrap().zero() < 1e-8;
    if !builds {
        test_utils::vacuity::stood_down(
            "the fin crown's windings",
            "the fin's fold is in band at this ε and its crown does not build",
        );
    }
    builds
}

/// **Every union of the fin crown with the probe pyramids winds as a
/// solid**: probes 1, 2 and 4 of the vertex-read battery
/// (`a_vertex_read_again_classes_every_edge`), in both orders, at every
/// pose, wind 0 or 1 about every point sampled.
#[test]
fn every_union_of_the_fin_crown_with_its_probes_winds_as_a_solid() {
    if !fin_builds() {
        return;
    }
    let mut read = 0;
    for pose in poses() {
        let crown = posed_fin_crown(&pose, t());
        for (k, (bearing, rise)) in [(1, (130.0, 0.3)), (2, (130.0, -0.3)), (4, (250.0, -0.3))] {
            let probe = apex_pyramid(&corners(bearing, rise, 0.5), &pose, t());
            for (order, r) in [
                ("x ∪ y", union(&probe, &crown, t())),
                ("y ∪ x", union(&crown, &probe, t())),
            ] {
                let Ok(BooleanResult::Body(r)) = r else {
                    panic!("{}: probe {k}, {order} builds, read {r:?}", pose.label);
                };
                let seen = windings(&r.body);
                assert!(
                    seen.iter().all(|w| [0, 1].contains(w)),
                    "{}: probe {k}, {order} winds {seen:?}",
                    pose.label
                );
                read += 1;
            }
        }
    }
    assert_eq!(read, 30, "every union is read");
}

/// `x` exactly, as an integer in units of `2^-1100`: every finite `f64`
/// is one. (`boolean::sectors::cone_fuzz`'s `Rat::of` does the same, but
/// it is crate-private test code, out of this suite's reach.)
fn exact(x: f64) -> BigInt {
    if x == 0.0 {
        return BigInt::from(0);
    }
    let bits = x.to_bits();
    let exp = ((bits >> 52) & 0x7ff) as i64;
    let frac = bits & ((1 << 52) - 1);
    let (m, e) = if exp == 0 {
        (frac, -1074)
    } else {
        (frac | (1 << 52), exp - 1075)
    };
    let v = BigInt::from(m) << usize::try_from(e + 1100).unwrap();
    if x < 0.0 { -v } else { v }
}

type X = [BigInt; 3];

fn xs(p: P) -> X {
    p.map(exact)
}

/// The sign of the volume `(b − a) · ((c − a) × (d − a))`, exactly.
fn orient(a: &X, b: &X, c: &X, d: &X) -> i8 {
    let s = |u: &X, v: &X| -> X { [&u[0] - &v[0], &u[1] - &v[1], &u[2] - &v[2]] };
    let (u, v, w) = (s(b, a), s(c, a), s(d, a));
    let det = &u[0] * (&v[1] * &w[2] - &v[2] * &w[1]) - &u[1] * (&v[0] * &w[2] - &v[2] * &w[0])
        + &u[2] * (&v[0] * &w[1] - &v[1] * &w[0]);
    match det.sign() {
        num_bigint::Sign::Plus => 1,
        num_bigint::Sign::Minus => -1,
        num_bigint::Sign::NoSign => 0,
    }
}

/// Whether the segment `p q` passes through the triangle `t`'s interior,
/// crossing its plane strictly.
fn pierces(p: &X, q: &X, t: &[X; 3]) -> bool {
    let (s1, s2) = (
        orient(&t[0], &t[1], &t[2], p),
        orient(&t[0], &t[1], &t[2], q),
    );
    if s1 * s2 >= 0 {
        return false;
    }
    let o = [
        orient(p, q, &t[0], &t[1]),
        orient(p, q, &t[1], &t[2]),
        orient(p, q, &t[2], &t[0]),
    ];
    o.iter().all(|&x| x > 0) || o.iter().all(|&x| x < 0)
}

/// A body of triangles' faces, in the body's face order.
fn triangles(body: &Body<f64>) -> Vec<[P; 3]> {
    faces(body)
        .into_iter()
        .map(|(loops, _)| {
            let l = &loops[0];
            assert_eq!(l.len(), 3, "the crown's faces are triangles");
            [l[0], l[1], l[2]]
        })
        .collect()
}

/// Whether two triangles cross: an edge of one through the other's
/// interior, where the edge shares no end with it.
fn cross_through(a: &[P; 3], b: &[P; 3]) -> bool {
    let (ax, bx) = (a.map(xs), b.map(xs));
    let through = |t: &[P; 3], tx: &[X; 3], u: &[P; 3]| {
        (0..3).any(|k| {
            let (p, q) = (t[k], t[(k + 1) % 3]);
            !u.contains(&p) && !u.contains(&q) && pierces(&xs(p), &xs(q), tx)
        })
    };
    through(a, &bx, b) || through(b, &ax, a)
}

/// The pairs of faces of a body of triangles that cross
/// ([`cross_through`]).
fn crossings(body: &Body<f64>) -> usize {
    let tris = triangles(body);
    let mut crossing = 0;
    for (i, a) in tris.iter().enumerate() {
        for b in &tris[i + 1..] {
            if cross_through(a, b) {
                crossing += 1;
            }
        }
    }
    crossing
}

/// **The fin crown is a solid at every pose, by the census, the exact
/// crossing test and the windings; the crown on the bottom
/// `(0, 0.2, −0.6)` crosses itself and winds −1, and both the census and
/// the at-rest gate refuse it.** The gate runs no census: its embedding
/// question finds two of the crossing faces within a few ε of each other off
/// the vertex they share, beside where they cross.
#[test]
fn the_fin_crown_is_a_solid_where_the_old_crown_crossed_itself() {
    if !fin_builds() {
        return;
    }
    let census = |b: &Body<f64>| validate_pseudomanifold(b, &ContactRecords::default(), t());
    for pose in poses() {
        let crown = fin_crown_body(&pose, t());
        assert_eq!(
            census(&crown),
            Ok(()),
            "{}: the census passes the fin crown",
            pose.label
        );
        assert_eq!(
            crossings(&crown),
            0,
            "{}: the fin crown's faces cross",
            pose.label
        );
        let seen = windings(&crown);
        assert!(
            seen.iter().all(|w| [0, 1].contains(w)),
            "{}: the fin crown winds {seen:?}",
            pose.label
        );
        let old = crown_body(&fin(), [0.0, 0.2, -0.6], &pose, t());
        assert!(
            census(&old).is_err(),
            "{}: the census refuses the old crown",
            pose.label
        );
        assert!(
            crossings(&old) > 0,
            "{}: the old crown crosses itself",
            pose.label
        );
        assert!(
            windings(&old).contains(&-1),
            "{}: the old crown winds −1 somewhere",
            pose.label
        );
        let kept = posed_crown_kept(&fin(), [0.0, 0.2, -0.6], &pose, t());
        assert!(
            matches!(
                kept.as_ref().map_err(|e| e.as_slice()),
                Err([ValidationError::EmbeddingUncertified { .. }
                    | ValidationError::BoundaryMeetsItself { .. }])
            ),
            "{}: the at-rest gate refuses the old crown, whose faces cross: {kept:?}",
            pose.label
        );
    }
}

/// The at-rest gate's budgets for the embedding question.
fn gate_budgets() -> Budgets {
    Budgets {
        max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs: 65_536,
        max_decisions: topo::clearance::DEFAULT_MAX_DECISIONS,
    }
}

/// **The fin crown is embedded at the at-rest gate's budgets, at every
/// pose, in a few hundred splits.** Its top fan's face at the slit's
/// mouth corner `c0` and its bottom fan's face at the other mouth corner
/// `c2` share nothing, and the two corners stand about 7e-7 apart. A
/// cell holding either corner holds its plane beyond the face too, where
/// the two carriers cross, so no cell the depth budget reaches parts the
/// two cells; the faces' parts of them stand 5.5e-7 apart across the
/// bottom face's plane. Read on the faces' parts, each pose takes about
/// sixty splits; a walk that reached the parts only past the floor's
/// depth would take thousands.
#[test]
fn the_fin_crown_is_embedded_at_the_gates_budgets() {
    if !fin_builds() {
        return;
    }
    let band = Band::linear(t()).unwrap();
    for pose in poses() {
        let crown = posed_fin_crown(&pose, t());
        let body: &Body<f64> = &crown;
        let report = embedded(
            &crown.geometric(),
            body.faces().map(|(f, _)| f).collect(),
            band,
            gate_budgets(),
        );
        assert!(
            matches!(report.verdict, Embedding::Embedded),
            "{}: the fin crown is embedded within the gate's budgets: {report:?}",
            pose.label
        );
        assert!(
            report.receipt.splits <= 512,
            "{}: the fin crown's walk splits a few hundred cell pairs at most: {report:?}",
            pose.label
        );
    }
}

/// A crown poking through its own top: a fin ring over a bottom moved
/// `y` across the slit or `x` along it, off the apex beneath the slit,
/// or a pentagon ring over a bottom that stands `d` past the top face's
/// plane above a point of it (mid-face, near an edge, near a corner),
/// `d` negative short of it.
fn poked_crowns(ys: &[f64], xs: &[f64], depths: &[f64]) -> Vec<(String, Vec<P>, P)> {
    let pent: Vec<P> = (0..5)
        .map(|k| {
            let a = (72.0 * f64::from(k)).to_radians();
            [0.4 * a.cos(), 0.4 * a.sin(), -0.2 + 0.03 * f64::from(k % 2)]
        })
        .collect();
    let poke = |w0: f64, w1: f64, d: f64| -> P {
        let (c0, c1) = (pent[0], pent[1]);
        let n = cross(c0, c1);
        let l = dot(n, n).sqrt();
        [0, 1, 2].map(|j| w0 * c0[j] + w1 * c1[j] + d * n[j] / l)
    };
    let mut cases = Vec::new();
    for s in [1.0, -1.0] {
        for &y in ys {
            cases.push((
                format!("fin, bottom y = {}", s * y),
                fin(),
                [0.0, s * y, -0.6],
            ));
        }
        for &x in xs {
            cases.push((
                format!("fin, bottom x = {}", s * x),
                fin(),
                [s * x, 0.0, -0.6],
            ));
        }
    }
    for &d in depths {
        cases.push((
            format!("pentagon, mid-face, d = {d}"),
            pent.clone(),
            poke(0.35, 0.35, d),
        ));
        cases.push((
            format!("pentagon, near an edge, d = {d}"),
            pent.clone(),
            poke(1e-3, 0.5, d),
        ));
        cases.push((
            format!("pentagon, near a corner, d = {d}"),
            pent.clone(),
            poke(0.5, 0.4995, d),
        ));
    }
    cases
}

/// **No pair of faces the exact test reads crossing is read
/// `Embedded`**, each pair asked alone at the gate's budgets, and, with
/// `whole`, no body holding one is: the crowns of [`poked_crowns`] at
/// each pose. Pairs sharing an edge are not asked. Returns how many
/// crossing pairs it asked, and the crowns that did not build
/// (`crown_body` panics where an Euler operator refuses); `built` says
/// whether a crown that does not build fails the row.
fn no_crossing_pair_reads_embedded(
    cases: &[(String, Vec<P>, P)],
    poses: &[&Pose],
    built: bool,
    whole: bool,
) -> (usize, Vec<String>) {
    let band = Band::linear(t()).unwrap();
    let (mut asked, mut unbuilt, mut unsound) = (0, Vec::new(), Vec::new());
    for (what, ring, bottom) in cases {
        for &pose in poses {
            let at = format!("{what}, {}", pose.label);
            let body = if built {
                crown_body(ring, *bottom, pose, t())
            } else {
                match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    crown_body(ring, *bottom, pose, t())
                })) {
                    Ok(body) => body,
                    Err(_) => {
                        unbuilt.push(at);
                        continue;
                    }
                }
            };
            let g = match topo::geometric(&body, t()) {
                Ok(g) => g,
                Err(e) if !built => {
                    unbuilt.push(format!("{at}: {e:?}"));
                    continue;
                }
                Err(e) => panic!("{at}: the crown is read geometric: {e:?}"),
            };
            let keys: Vec<_> = body.faces().map(|(f, _)| f).collect();
            let tris = triangles(&body);
            let mut any = false;
            for i in 0..tris.len() {
                for j in i + 1..tris.len() {
                    let shared = tris[i].iter().filter(|p| tris[j].contains(p)).count();
                    if shared >= 2 || !cross_through(&tris[i], &tris[j]) {
                        continue;
                    }
                    any = true;
                    asked += 1;
                    let v = embedded(&g, vec![keys[i], keys[j]], band, gate_budgets()).verdict;
                    if matches!(v, Embedding::Embedded) {
                        unsound.push(format!("{at}: faces {i} and {j} cross, read Embedded"));
                    }
                }
            }
            if whole
                && any
                && matches!(
                    embedded(&g, keys, band, gate_budgets()).verdict,
                    Embedding::Embedded
                )
            {
                unsound.push(format!("{at}: the crown crosses itself, read Embedded"));
            }
        }
    }
    assert!(
        unsound.is_empty(),
        "crossing faces read Embedded: {unsound:#?}"
    );
    (asked, unbuilt)
}

/// **A crown whose faces cross is never read `Embedded`**, each pair
/// asked alone: a pentagon ring poked a micron through its top
/// mid-face. The faces that cross share nothing, so each crossing pair
/// runs the distance path, where a plane face's cell is read as its part
/// of it: a part read too small would part them.
#[test]
fn a_poked_crowns_crossing_faces_are_never_read_embedded() {
    if !fin_builds() {
        return;
    }
    let cases: Vec<_> = poked_crowns(&[], &[], &[1e-6])
        .into_iter()
        .filter(|(what, ..)| what.contains("mid-face"))
        .collect();
    assert_eq!(cases.len(), 1, "the pentagon crown poked mid-face");
    let (asked, _) = no_crossing_pair_reads_embedded(&cases, &[&Pose::rest()], true, false);
    assert!(
        asked >= cases.len(),
        "every crown crosses itself: {asked} pairs asked"
    );
}

/// **[`a_poked_crowns_crossing_faces_are_never_read_embedded`] over
/// bottoms from a micron to twenty centimetres off the slit, and pokes
/// from 3e-9 to a millimetre past the top or short of it, at rest and
/// turned in general, each body asked whole too.** A crown a pose's
/// rounding does not build is set aside, and is named if every one is.
#[test]
fn every_poked_crowns_crossing_faces_are_never_read_embedded() {
    if !fin_builds() {
        return;
    }
    let off = [
        0.2, 0.1, 0.03, 0.01, 3e-3, 1e-3, 3e-4, 1e-4, 3e-5, 1e-5, 3e-6, 1e-6, 0.0,
    ];
    let cases = poked_crowns(
        &off,
        &off,
        &[
            -1e-3, -1e-5, -1e-6, -3e-7, -1e-7, -3e-8, -1e-8, -3e-9, 3e-9, 1e-8, 3e-8, 1e-7, 3e-7,
            1e-6, 1e-5, 1e-3,
        ],
    );
    let all = poses();
    let (asked, unbuilt) =
        no_crossing_pair_reads_embedded(&cases, &[&all[0], &all[2]], false, true);
    assert!(
        asked > 0 && unbuilt.len() < cases.len(),
        "crossing pairs are asked: {asked}; crowns not built: {unbuilt:#?}"
    );
}
