//! **NEVER MERGE as it stands**: a reviewer's probes of PR 10137, at its
//! head `d476e6996`. Worth keeping, once taken in:
//!
//! - `r5_…`: red on that head. An all-straight loop's walk
//!   (`containment::point_in_vertex_polygon`) reads its edges' chords where
//!   the face's door reads the lines they hold.
//! - `r8_…`: red on that head. The PR's own box row with its wide vertex
//!   first; it prints the same at `Sym<Interval>`, where the chord decides
//!   as well as the held line does.
//! - `r4_…`: red on that head. A tilt moves the projection of a point
//!   beside the axis to first order, which `one_line`'s contract denies.
//!
//! The others assert nothing and print counts (`--nocapture`): base against
//! head for crossings (`r1`), overlaps (`r2`) and points (`r3`), and how
//! many edges of a turned body read their chord (`r6`, `r7`).
#![allow(
    clippy::all,
    clippy::pedantic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    missing_docs,
    dead_code
)]

use super::*;
use geom_core::Interval;
use test_utils::fuzz::Rng;

type P = Point3<f64>;

fn unit(r: &mut Rng) -> UnitVec3<f64> {
    loop {
        let v = Vec3::new(r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(-1.0, 1.0));
        if v.norm() > 0.1 && v.norm() < 1.0 {
            return UnitVec3::squared(v);
        }
    }
}

fn turned(r: &mut Rng, a: UnitVec3<f64>, phi: f64) -> (UnitVec3<f64>, Vec3<f64>) {
    let w = loop {
        let w = a.get().cross(unit(r).get());
        if w.norm() > 0.1 {
            break UnitVec3::squared(w).get();
        }
    };
    (
        UnitVec3::squared(a.get() * phi.cos() + w * phi.sin()),
        a.get().cross(w),
    )
}

/// As the base reads it.
fn base(p: (P, P)) -> EdgeGeo<f64> {
    segment(p)
}

/// As the head reads it.
fn head(dir: UnitVec3<f64>, (p0, p1): (P, P)) -> EdgeGeo<f64> {
    let read = geom_brep::line_through(dir, (p0, p1));
    EdgeGeo {
        p1,
        miss: read.miss,
        ..span_along(p0, read.line.dir, read.length)
    }
}

/// The head's edge, each end charged only the miss it has: none at `p0`,
/// where the line starts, and its own at `p1`.
struct Own<'a>(&'a EdgeGeo<f64>);
impl Spans<f64> for Own<'_> {
    fn span(&self) -> Span<f64> {
        self.0.span()
    }
}
impl Closest<f64> for Own<'_> {
    fn closest(&self, eb: &EdgeGeo<f64>) -> LinesClosest<f64> {
        let ea = self.0;
        let (n, nn, s) = lines_frame(ea, eb);
        let ends = |e: &EdgeGeo<f64>| [(e.p0, 0.0), (e.p1, e.miss)];
        let mut gap = [0.0, f64::INFINITY];
        for (p, mp) in ends(ea) {
            for (q, mq) in ends(eb) {
                gap = both_enclose(gap, gap_from_ends(q - p, n, s, mp + mq));
            }
        }
        let hi = gap[1];
        let reaches = |x: &EdgeGeo<f64>, y: &EdgeGeo<f64>| {
            let w = reach_axis(x, y, nn);
            let from = |(p, mp): (P, f64), flip| {
                let [a, b] =
                    ends(y).map(|(q, mq)| reach_from_end(q - p, w, flip, hi, (s, mp + mq)));
                both_enclose(a, b)
            };
            let [a, b] = ends(x);
            [from(a, false), from(b, true)]
        };
        LinesClosest {
            gap,
            reach: [reaches(ea, eb), reaches(eb, ea)],
            point: ea.p0,
        }
    }
}

fn answer(a: &impl Closest<f64>, b: &EdgeGeo<f64>, band: Band) -> Option<bool> {
    let mut e = Vec::new();
    interiors_meet(a, b, band, &mut e)
}

/// (decided right, undecided, decided wrong)
#[derive(Default, Clone, Copy, Debug)]
struct Tally([usize; 3]);
impl Tally {
    fn add(&mut self, got: Option<bool>, want: bool) {
        self.0[match got {
            Some(g) if g == want => 0,
            None => 1,
            _ => 2,
        }] += 1;
    }
}

const EPS: [f64; 2] = [1e-9, 1e-12];

/// Crossings and T-contacts: `x` starts `d` before the lines' meeting,
/// `at` of the way along `y` (a random share, or exactly its middle).
/// Counts the pairs by (base, head) answer against the aim.
#[test]
fn r1_crossings_base_against_head() {
    let mut rng = test_utils::fuzz::start("r1");
    for eps in EPS {
        let band = Band::new(eps, 10.0 * eps).unwrap();
        for middle in [true, false] {
            for far in [1.0, 10.0, 100.0, 900.0] {
                for (what, k, want) in [
                    ("T", 0.0, false),
                    ("0.9eps", 0.9, false),
                    ("1.1Keps", 11.0, true),
                    ("3Keps", 30.0, true),
                    ("mid", -1.0, true),
                ] {
                    // right/undecided/wrong at the base, by the same at the head and with own ends
                    let (mut b, mut h, mut o) =
                        (Tally::default(), Tally::default(), Tally::default());
                    let (mut lost, mut lost_own, mut saved) = (0, 0, 0);
                    let mut angles = Vec::new();
                    for _ in 0..6000 {
                        let len = 1e-3 * f64::powf(1e3, rng.range(0.0, 1.0));
                        let ylen = 1e-3 * f64::powf(1e3, rng.range(0.0, 1.0));
                        let least = (30.0 * eps / len.min(ylen)).min(1.0);
                        let phi = (least * f64::powf(1.57 / least, rng.range(0.0, 1.0))).min(1.57);
                        let c = Point3::origin() + unit(&mut rng).get() * far;
                        let dy = unit(&mut rng);
                        let (dx, _) = turned(&mut rng, dy, phi);
                        let d = if k < 0.0 { 0.5 * len } else { k * eps };
                        let share = if middle { 0.5 } else { rng.range(0.3, 0.7) };
                        let x = (c - dx.get() * d, c + dx.get() * (len - d));
                        let y = (
                            c - dy.get() * (share * ylen),
                            c + dy.get() * ((1.0 - share) * ylen),
                        );
                        let (hx, hy) = (head(dx, x), head(dy, y));
                        let gb = answer(&base(x), &base(y), band);
                        let gh = answer(&hx, &hy, band);
                        let go = answer(&Own(&hx), &hy, band);
                        b.add(gb, want);
                        h.add(gh, want);
                        o.add(go, want);
                        if gb == Some(want) && gh != Some(want) {
                            lost += 1;
                            angles.push(phi);
                        }
                        if gb == Some(want) && go != Some(want) {
                            lost_own += 1;
                        }
                        if gb == Some(!want) && gh != Some(!want) {
                            saved += 1;
                        }
                    }
                    angles.sort_by(f64::total_cmp);
                    let top = angles.get(angles.len() * 9 / 10).copied().unwrap_or(0.0);
                    println!(
                        "R1 eps {eps:e} middle {middle} far {far} {what}: base {:?} head {:?} own {:?} lost {lost} own-lost {lost_own} saved {saved} p90 angle {top:.1e} max {:.1e}",
                        b.0,
                        h.0,
                        o.0,
                        angles.last().copied().unwrap_or(0.0)
                    );
                }
            }
        }
    }
}

/// Overlaps of two edges near one line: a lateral offset and an end gap.
#[test]
fn r2_overlaps_base_against_head() {
    let mut rng = test_utils::fuzz::start("r2");
    for eps in EPS {
        let band = Band::new(eps, 10.0 * eps).unwrap();
        for far in [0.0, 1.0, 100.0, 900.0] {
            for (lo, hi) in [(100.0 * eps, 1e4 * eps), (1e-3, 1e-1), (1.0, 100.0)] {
                for (side, on) in [(0.0, true), (0.9, true), (11.0, false), (1e9, false)] {
                    for (over, long) in [
                        (0.0, false),
                        (0.9, false),
                        (-0.9, false),
                        (11.0, true),
                        (30.0, true),
                    ] {
                        let want = on && long;
                        let (mut b, mut h) = (Tally::default(), Tally::default());
                        let (mut lost, mut gained) = (0, 0);
                        for _ in 0..800 {
                            let len = lo * f64::powf(hi / lo, rng.range(0.0, 1.0));
                            let ylen = lo * f64::powf(hi / lo, rng.range(0.0, 1.0));
                            let c = Point3::origin() + unit(&mut rng).get() * far;
                            let d = unit(&mut rng);
                            let (_, w) = turned(&mut rng, d, 0.1);
                            let x = (c, c + d.get() * len);
                            let s = c + d.get() * (len - over * eps) + w * (side * eps);
                            let mut y = (s, s + d.get() * ylen);
                            let mut dy = d;
                            if rng.range(0.0, 1.0) < 0.5 {
                                y = (y.1, y.0);
                                dy = -d;
                            }
                            let gb = answer(&base(x), &base(y), band);
                            let gh = answer(&head(d, x), &head(dy, y), band);
                            b.add(gb, want);
                            h.add(gh, want);
                            if gb == Some(want) && gh != Some(want) {
                                lost += 1;
                            }
                            if gh == Some(want) && gb != Some(want) {
                                gained += 1;
                            }
                        }
                        if lost + gained > 0 || h.0[2] > 0 {
                            println!(
                                "eps {eps:e} far {far} len {lo:e}..{hi:e} side {side} over {over}: base {:?} head {:?} lost {lost} gained {gained}",
                                b.0, h.0
                            );
                        }
                    }
                }
            }
        }
    }
}

/// A point against an edge's interior.
#[test]
fn r3_points_base_against_head() {
    let mut rng = test_utils::fuzz::start("r3");
    for eps in EPS {
        let band = Band::new(eps, 10.0 * eps).unwrap();
        for far in [0.0, 1.0, 100.0, 900.0] {
            for (lo, hi) in [(100.0 * eps, 1e4 * eps), (1e-3, 1e-1), (1.0, 100.0)] {
                for (side, want) in [
                    (0.0, true),
                    (0.9, true),
                    (0.99, true),
                    (10.1, false),
                    (11.0, false),
                ] {
                    let (mut b, mut h) = (Tally::default(), Tally::default());
                    let (mut lost, mut gained) = (0, 0);
                    for _ in 0..4000 {
                        let len = lo * f64::powf(hi / lo, rng.range(0.0, 1.0));
                        let c = Point3::origin() + unit(&mut rng).get() * far;
                        let d = unit(&mut rng);
                        let (_, w) = turned(&mut rng, d, 0.1);
                        let x = (c, c + d.get() * len);
                        let q = c + d.get() * (len * rng.range(0.4, 0.6)) + w * (side * eps);
                        let read = |e: &EdgeGeo<f64>| {
                            on_edge_interior_reading(q, e, band, &mut Vec::new())
                                .map(|on| on.is_some())
                        };
                        let (gb, gh) = (read(&base(x)), read(&head(d, x)));
                        b.add(gb, want);
                        h.add(gh, want);
                        if gb == Some(want) && gh != Some(want) {
                            lost += 1;
                        }
                        if gh == Some(want) && gb != Some(want) {
                            gained += 1;
                        }
                    }
                    if lost + gained > 0 || h.0[2] > 0 {
                        println!(
                            "eps {eps:e} far {far} len {lo:e}..{hi:e} side {side}: base {:?} head {:?} lost {lost} gained {gained}",
                            b.0, h.0
                        );
                    }
                }
            }
        }
    }
}

/// How far a tilt inside `line_through`'s own bound moves a projection of
/// a point beside the axis, against `on_one_line`'s charge.
#[test]
fn r4_a_tilt_moves_a_point_beside_the_axis_to_first_order() {
    let mut rng = test_utils::fuzz::start("r4");
    let mut worst: f64 = 0.0;
    for _ in 0..20_000 {
        let c = Point3::origin() + unit(&mut rng).get() * 900.0;
        let d = unit(&mut rng);
        let (_, w) = turned(&mut rng, d, 0.1);
        let x = (c, c + d.get() * 1e-3);
        let y = (c + w * 1.0, c + w * 1.0 + d.get() * 1e-3);
        let (b, h) = (base(x), head(d, x));
        let read = |e: &EdgeGeo<f64>| on_one_line(e.dir.get(), x, y, 0.0);
        let (rb, rh) = (read(&b), read(&h));
        worst = worst.max((rb.b.0 - rh.b.0).abs() / rh.noise);
    }
    println!("moved {worst} times the charge");
    assert!(worst <= 1.0, "a projection moved {worst} times its charge");
}

/// A brick whose vertices on one side of `x` are a box 1e-4 wide, and the
/// point a share of the way along its `y = z = 0` edge.
fn loop_reads<T: geom_brep::ScalarLanes + crate::props::AtRestPolicy>(
    wide: impl Fn(f64) -> T,
    value: impl Fn(T) -> f64,
    far_side: bool,
    what: &str,
) -> (bool, bool) {
    use crate::containment::{LoopContainment, point_in_loop_projected};
    let tol = geom_core::Tol::witness();
    let band = Band::linear(tol).unwrap();
    let mut body =
        crate::test_support_fixtures::brick::<T>((0.0, 1.5), (0.0, 1.0), (0.0, 1.0), tol);
    let keys: Vec<_> = body.points.keys().collect();
    for k in keys {
        let x = value(body.points[k].x);
        if (x > 1.0) == far_side {
            body.points[k].x = wide(x);
        }
    }
    let c = T::from_f64;
    let q = Point3::new(c(0.7), c(0.0), c(0.0));
    for (key, _) in body.faces() {
        let face = body.face(key).unwrap();
        let geom::Surface::Plane { frame, .. } = face.surface().unwrap() else {
            continue;
        };
        let normal = frame.axis();
        for (lp, _) in face.area_loops().unwrap().cycles() {
            let read =
                crate::containment::carrier_loop(lp, crate::rows::ARC_LOOP_WALK.conic(), band)
                    .unwrap();
            if !read.verts.iter().all(|p| value(p.z) == 0.0) {
                continue;
            }
            let face_door = crate::contain::contfp(&body, key, normal, q, band);
            let walk = point_in_loop_projected(lp, normal, q, band);
            let short = |s: String| s.chars().take(230).collect::<String>();
            println!(
                "R5 {what} far side wide {far_side}: contfp {} | walk {}",
                short(format!("{face_door:?}")),
                short(format!("{walk:?}"))
            );
            return (
                matches!(face_door, Ok(FaceContainment::OnEdge(_))),
                walk == Ok(LoopContainment::OnBoundary),
            );
        }
    }
    panic!("no such face")
}

/// The point-in-loop walk over an all-straight loop, over a box: it reads
/// the edge as the face's door reads it.
#[test]
fn r5_an_all_straight_loop_reads_its_held_lines_over_a_box() {
    let mut parted = Vec::new();
    for far_side in [false, true] {
        let wide = |x: f64| Interval::from_bounds(x - 5e-5, x + 5e-5);
        let (door, walk) =
            loop_reads::<Interval>(wide, |t| 0.5 * (t.lo() + t.hi()), far_side, "Interval");
        if door != walk {
            parted.push(far_side);
        }
    }
    assert!(
        parted.is_empty(),
        "the face's door reads the point on the edge and the loop's walk does not: {parted:?}"
    );
}

/// The same at the scalar a leaf is certified at.
#[test]
fn r5s_the_same_at_a_leafs_scalar() {
    use geom_core::Sym;
    let mut parted = Vec::new();
    for far_side in [false, true] {
        let budget = geom_core::sym::SymBudget {
            max_terms: 256,
            max_degree: 16,
        };
        let (door, walk) = geom_core::sym::with_session(budget, || {
            let symbol = geom_core::sym::ParamSymbol::new(test_utils::symbol_id("w"));
            let t: Sym<Interval> =
                Sym::param_over(symbol, Interval::from_bounds(-5e-5, 5e-5), -5e-5, 5e-5);
            let wide = |x: f64| Sym::from_f64(x) + t;
            loop_reads::<Sym<Interval>>(wide, |t| 0.5 * (t.lo() + t.hi()), far_side, "Sym")
        })
        .0;
        if door != walk {
            parted.push(far_side);
        }
    }
    assert!(parted.is_empty(), "{parted:?}");
}

/// Picks on real bodies at `f64`: how many edges read their chord.
#[test]
fn r6_a_body_turned_far_out_and_back_reads_chords() {
    let tol = geom_core::Tol::witness();
    for out in [0.0, 1.0, 10.0, 100.0, 900.0] {
        let (mut chords, mut all) = (0, 0);
        let mut worst: f64 = 0.0;
        for i in 1..40 {
            let body = crate::test_support_fixtures::brick::<f64>(
                (0.0, 0.03),
                (0.0, 0.02),
                (0.0, 0.01),
                tol,
            );
            let t = |v: Vec3<f64>| geom_core::RigidMotion::translation(v).unwrap();
            let v = Vec3::new(0.6, 0.5, 0.3) * out;
            let turn = geom_core::RigidMotion::rotation(
                UnitVec3::squared(Vec3::new(1.0, 2.0, 0.5)),
                0.1 * i as f64,
            )
            .unwrap();
            let body = crate::transform_rigid(&body, &t(v)).unwrap();
            let body = crate::transform_rigid(&body, &turn).unwrap();
            let back = turn.transform_vec(v);
            let body = crate::transform_rigid(&body, &t(-back)).unwrap();
            for (key, _) in body.edges() {
                let e = edge_geo(&body, key).unwrap();
                let held = edge_line(&body, key).unwrap();
                all += 1;
                if !e.dir.get().equals_exactly(held.dir.get()) {
                    chords += 1;
                }
                let scale = (e.p0 - Point3::origin()).norm() + (e.p1 - Point3::origin()).norm();
                worst = worst.max(
                    (e.p1 - e.p0).cross(held.dir.get()).norm() / geom_core::rounding_charge(scale),
                );
            }
        }
        println!(
            "out {out}: {chords} of {all} read their chord, worst miss {worst:.3} of the bound"
        );
    }
}

/// One rigid motion, a turn about a pivot `out` metres off, of a brick
/// whose centimetre edges end near the origin: how many read their chord.
#[test]
fn r7_one_turn_about_a_far_pivot_reads_chords() {
    let tol = geom_core::Tol::witness();
    for out in [0.1, 1.0, 10.0, 100.0] {
        let (mut chords, mut all) = (0, 0);
        for i in 1..40 {
            let turn = geom_core::RigidMotion::rotation(
                UnitVec3::squared(Vec3::new(1.0, 2.0, 0.5)),
                0.1 * i as f64,
            )
            .unwrap();
            let v = Vec3::new(0.6, 0.5, 0.3) * out;
            let o = v - turn.transform_vec(v);
            let body = crate::test_support_fixtures::brick::<f64>(
                (0.0, 0.03),
                (0.0, 0.02),
                (0.0, 0.01),
                tol,
            );
            // stands the brick so that the turn about `v` brings it to the origin
            let from = turn.inverse().unwrap().transform_vec(-o);
            let body =
                crate::transform_rigid(&body, &geom_core::RigidMotion::translation(from).unwrap())
                    .unwrap();
            let about = geom_core::RigidMotion::translation(o)
                .unwrap()
                .compose(turn)
                .unwrap();
            let body = crate::transform_rigid(&body, &about).unwrap();
            for (key, _) in body.edges() {
                all += 1;
                let (e, held) = (
                    edge_geo(&body, key).unwrap(),
                    edge_line(&body, key).unwrap(),
                );
                chords += usize::from(!e.dir.get().equals_exactly(held.dir.get()));
            }
        }
        println!("R7 pivot {out}: {chords} of {all} read their chord");
    }
}

/// The PR's box row (`a_straight_edge_over_a_box_holds_the_points_on_its_line`)
/// with its wide vertex first, and at the scalar a leaf is certified at.
#[test]
fn r8_the_box_row_with_its_ends_swapped_and_at_a_leafs_scalar() {
    use crate::containment::{EdgeContact, LoopEdge};
    use geom_core::Sym;
    fn reads<T: geom_brep::ScalarLanes>(wide: T) -> [[bool; 2]; 2] {
        let band = Band::linear(geom_core::Tol::witness()).unwrap();
        let c = T::from_f64;
        let at = |x| Point3::new(x, c(0.0), c(0.0));
        let line = geom::Line {
            origin: at(c(0.0)),
            dir: UnitVec3::exact_x(),
        };
        let ends = [(at(c(0.0)), at(wide)), (at(wide), at(c(0.0)))];
        [Some(line), None].map(|held| {
            ends.map(|e| {
                matches!(
                    LoopEdge::Chord(held).contact(e, at(c(0.7)), crate::rows::ARC_LOOP_WALK, band),
                    Ok(EdgeContact::On(_))
                )
            })
        })
    }
    let (lo, hi) = (1.5 - 5e-5, 1.5 + 5e-5);
    let plain = reads(Interval::from_bounds(lo, hi));
    let budget = geom_core::sym::SymBudget {
        max_terms: 256,
        max_degree: 16,
    };
    let leaf = geom_core::sym::with_session(budget, || {
        let symbol = geom_core::sym::ParamSymbol::new(test_utils::symbol_id("w"));
        let t: Sym<Interval> = Sym::param_over(symbol, Interval::from_bounds(lo, hi), lo, hi);
        reads(t)
    })
    .0;
    println!("R8 [held, chord] x [wide second, wide first]: Interval {plain:?} Sym {leaf:?}");
    assert_eq!(
        plain[0],
        [true, true],
        "the held line decides whichever end is wide"
    );
}
