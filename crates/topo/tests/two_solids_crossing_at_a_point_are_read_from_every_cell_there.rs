//! **Where an edge of one solid crosses an edge of another, the two are read
//! from every cell that each has at the point.**
//!
//! A block has a groove along z, and a tunnel through it whose ridge touches
//! the groove's floor line from below at the origin: one solid, that touches
//! itself there. A wedge stands in the groove with its edge along the floor
//! line, and so it crosses the ridge. The ridge's own two faces hold all but
//! the tunnel, the groove with it, and the wedge stands in the groove. Red,
//! `TouchInterference`, where the ridge is read alone.
//!
//! What is an overlap is found beside the kernel ([`depth`]).
#![allow(clippy::unwrap_used, clippy::panic)]

use crate::common::meeting::Pose;
use geom_core::{Band, Tol};
use topo::test_support::{FaceGeometry, describe_as_intersections, prism_ops};
use topo::{
    Assembled, AtRestBody, Body, BooleanOp, BooleanResult, Built, ContactRecords, SweepStrategy,
    ValidationError,
};

fn tol() -> Tol {
    Tol::witness()
}

type P = [f64; 3];

/// The points `x` with `n · x ≤ d`, `n` a unit.
type Half = (P, f64);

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

/// A convex prism: `section` in the plane of `u` and `v`, along `u × v` over
/// `span`.
#[derive(Clone, Debug)]
struct Bar {
    section: Vec<(f64, f64)>,
    span: (f64, f64),
    u: P,
    v: P,
    at: P,
}

impl Bar {
    /// Along z, its section in (x, y).
    fn up(section: &[(f64, f64)], span: (f64, f64)) -> Self {
        Self {
            section: section.to_vec(),
            span,
            u: [1.0, 0.0, 0.0],
            v: [0.0, 1.0, 0.0],
            at: [0.0; 3],
        }
    }

    /// Along `(1, rise, turn)`, its section in the direction across it that is
    /// nearest to y, and the third.
    fn through((rise, turn): (f64, f64), section: &[(f64, f64)], span: (f64, f64)) -> Self {
        let unit = |a: P| a.map(|x| x / dot(a, a).sqrt());
        let w = unit([1.0, rise, turn]);
        let v = unit(cross(w, [0.0, 1.0, 0.0]));
        Self {
            section: section.to_vec(),
            span,
            u: cross(v, w),
            v,
            at: [0.0; 3],
        }
    }

    fn moved(mut self, by: P) -> Self {
        self.at = by;
        self
    }

    fn point(&self, (a, b): (f64, f64), h: f64) -> P {
        let w = cross(self.u, self.v);
        [0, 1, 2].map(|i| self.at[i] + a * self.u[i] + b * self.v[i] + h * w[i])
    }

    fn body(&self, pose: &Pose) -> AtRestBody<f64> {
        let mut body = Body::<f64>::new();
        prism_ops(
            &mut body,
            &self.section,
            self.span,
            |a, b, h| pose.at(self.point((a, b), h)),
            FaceGeometry::Certified,
            tol(),
        );
        describe_as_intersections(&mut body, tol());
        topo::finish(Built::of(body), tol()).unwrap()
    }

    fn halves(&self) -> Vec<Half> {
        let w = cross(self.u, self.v);
        let mut out = vec![
            (w, dot(w, self.point((0.0, 0.0), self.span.1))),
            (w.map(|x| -x), -dot(w, self.point((0.0, 0.0), self.span.0))),
        ];
        for (k, &(a, b)) in self.section.iter().enumerate() {
            let (c, d) = self.section[(k + 1) % self.section.len()];
            let long = (d - b).hypot(c - a);
            let (x, y) = ((d - b) / long, (a - c) / long);
            let n = [0, 1, 2].map(|i| x * self.u[i] + y * self.v[i]);
            out.push((n, dot(n, self.point((a, b), 0.0))));
        }
        out
    }
}

/// The radius of the largest ball in all of `halves`, whose meeting is bounded;
/// below zero where they have no point in common. The ball touches four of them.
fn ball(halves: &[Half]) -> f64 {
    let mut best = -1.0_f64;
    let n = halves.len();
    for i in 0..n {
        for j in i + 1..n {
            for k in j + 1..n {
                for l in k + 1..n {
                    // Three differences of `n·x + r = d` leave x linear in r.
                    let four = [i, j, k, l].map(|q| halves[q]);
                    let row = |q: usize| {
                        let m = [0, 1, 2].map(|c| four[q].0[c] - four[0].0[c]);
                        (m, four[q].1 - four[0].1)
                    };
                    let [(a, da), (b, db), (c, dc)] = [row(1), row(2), row(3)];
                    let det = dot(a, cross(b, c));
                    if det.abs() < 1e-9 {
                        continue;
                    }
                    let (bc, ca, ab) = (cross(b, c), cross(c, a), cross(a, b));
                    let x = [0, 1, 2].map(|t| (da * bc[t] + db * ca[t] + dc * ab[t]) / det);
                    let r = four[0].1 - dot(four[0].0, x);
                    if r > best && halves.iter().all(|&(n, d)| dot(n, x) + r <= d + 1e-14) {
                        best = r;
                    }
                }
            }
        }
    }
    best
}

/// **How deep `tool` stands in the block less its `cuts`**: the largest ball in
/// one convex piece of what they share. A piece is on the far side of one face
/// of every cut.
fn depth(block: &Bar, cuts: &[Bar], tool: &Bar) -> f64 {
    let mut pieces = vec![[block.halves(), tool.halves()].concat()];
    for cut in cuts {
        pieces = pieces
            .iter()
            .flat_map(|piece| {
                cut.halves().into_iter().map(|(n, d)| {
                    let mut piece = piece.clone();
                    piece.push((n.map(|x| -x), -d));
                    piece
                })
            })
            .collect();
    }
    pieces.iter().map(|p| ball(p)).fold(-1.0, f64::max)
}

fn less(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> AtRestBody<f64> {
    match topo::boolean_op_with(BooleanOp::Subtract, a, b, SweepStrategy::Realized, tol()) {
        Ok(BooleanResult::Body(out)) => out.body,
        other => panic!("a body: {other:?}"),
    }
}

fn block() -> Bar {
    let ring = [(-2.0, -3.0), (2.0, -3.0), (2.0, 1.0), (-2.0, 1.0)];
    Bar::up(&ring, (-2.0, 2.0))
}

fn groove() -> Bar {
    Bar::up(&[(0.0, 0.0), (1.5, 3.0), (-1.5, 3.0)], (-4.0, 4.0))
}

/// A tunnel under the groove whose ridge goes through the origin.
fn tunnel(way: (f64, f64)) -> Bar {
    Bar::through(way, &[(0.0, 0.0), (-1.0, 0.5), (-1.0, -0.5)], (-6.0, 6.0))
}

/// The wedge that stands in the groove, 0.8 high and `half` as wide to a side.
fn stood(half: f64) -> Bar {
    Bar::up(&[(0.0, 0.0), (half, 0.8), (-half, 0.8)], (-1.0, 1.0))
}

fn poses() -> [Pose; 2] {
    let turned = Pose::turn("turned", [0.3, -0.7, 0.5], 1.1, [0.4, -0.2, 0.7]);
    [Pose::rest(), turned]
}

/// The block less `cuts`, one solid.
fn cut(cuts: &[Bar], pose: &Pose) -> AtRestBody<f64> {
    let whole = block().body(pose);
    let cut = (cuts.iter()).fold(whole, |body, cut| less(&body, &cut.body(pose)));
    assert_eq!(cut.solids().count(), 1, "one solid");
    cut
}

fn together(of: &[&AtRestBody<f64>]) -> Vec<ValidationError> {
    let mut both = Assembled::<f64>::new();
    for body in of {
        both.graft_finished(body, None, tol()).unwrap();
    }
    topo::finish_assembled(both, tol()).unwrap().findings
}

/// The findings of `a` and `b` in one body, in both orders.
fn both_orders(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> [Vec<ValidationError>; 2] {
    [together(&[a, b]), together(&[b, a])]
}

fn clean(what: &str, a: &AtRestBody<f64>, b: &AtRestBody<f64>) {
    for found in both_orders(a, b) {
        assert!(found.is_empty(), "{what}: {found:?}");
    }
}

/// The ways of the tunnels of each block whose floor line they touch.
fn tunnelled() -> Vec<(&'static str, Vec<Bar>)> {
    // Its ridge starts at the origin, so that the block has a corner there.
    let mut half = tunnel((0.0, 0.0));
    half.span.0 = 0.0;
    vec![
        ("one across", vec![tunnel((0.0, 0.0))]),
        ("one at an angle", vec![tunnel((0.0, 0.7))]),
        ("one that climbs", vec![tunnel((0.6, 0.0))]),
        ("one that climbs at an angle", vec![tunnel((0.4, 0.5))]),
        ("one that ends there", vec![half]),
        ("two", vec![tunnel((0.0, 0.8)), tunnel((0.0, -0.8))]),
    ]
}

/// **A wedge in the groove rests on the floor line, whatever touches that line
/// from below**: a narrow wedge, and one that fills the groove. Neither shares a
/// point of its inside with the block.
#[test]
fn a_wedge_in_a_groove_over_a_tunnel_rests() {
    for pose in poses() {
        for (what, tunnels) in tunnelled() {
            let cuts = [vec![groove()], tunnels].concat();
            let a = cut(&cuts, &pose);
            // Out of the groove, as a pair with every corner on the other's
            // faces is not placed at all.
            let filling = Bar::up(&[(0.0, 0.0), (1.2, 2.4), (-1.2, 2.4)], (-1.0, 1.0));
            for (wide, wedge) in [("narrow", stood(0.2)), ("filling", filling)] {
                let deep = depth(&block(), &cuts, &wedge);
                assert!(deep < 1e-13, "{what}, {wide}: {deep}");
                clean(
                    &format!("{}, {what}, {wide}", pose.label),
                    &a,
                    &wedge.body(&pose),
                );
            }
        }
    }
}

/// **A bar in the tunnel rests under the floor line**, its ridge along the
/// tunnel's: here the floor line's two faces are the ones that hold the bar.
/// The wedge and the bar rest on each other too.
#[test]
fn a_bar_in_the_tunnel_rests_under_the_groove() {
    for pose in poses() {
        for way in [(0.0, 0.0), (0.0, 0.7), (0.6, 0.0)] {
            let cuts = [groove(), tunnel(way)];
            let a = cut(&cuts, &pose);
            let bar = Bar::through(way, &[(0.0, 0.0), (-0.8, 0.2), (-0.8, -0.2)], (-6.0, 6.0));
            assert!(depth(&block(), &cuts, &bar) < 1e-13, "{way:?}");
            let bar = bar.body(&pose);
            clean(&format!("{}, {way:?}", pose.label), &a, &bar);
            let found = together(&[&a, &stood(0.2).body(&pose), &bar]);
            assert!(found.is_empty(), "{}, {way:?}: {found:?}", pose.label);
        }
    }
}

/// **The census calls no overlap here clean**: the wedge and the bar pushed into
/// the block's walls, turned into them and grown past them, by two bands to a
/// tenth, against [`depth`]. A pair is clean only where what it shares is no
/// deeper than the zero band.
///
/// This holds the whole census and not the reading of the crossing: such a tool
/// goes through a wall elsewhere too, and is refused for that whatever the
/// crossing says. [`the_crossing_agrees_with_what_the_solids_share_there`] holds
/// the reading.
#[test]
fn no_pair_that_shares_more_than_the_band_is_clean() {
    let band = Band::linear(tol()).unwrap();
    let (zero, eps) = (band.zero(), tol().eps());
    let steps = [
        2.0 * eps,
        12.0 * eps,
        50.0 * eps,
        400.0 * eps,
        eps.sqrt(),
        4.0 * eps.sqrt(),
        0.1,
    ];
    let (mut overlapping, mut decided) = (0, 0);
    for (what, tunnels) in tunnelled() {
        let cuts = [vec![groove()], tunnels].concat();
        let pose = &poses()[1];
        let a = cut(&cuts, pose);
        for by in steps {
            let mut turned = stood(0.2);
            let long = 1.0_f64.hypot(by);
            turned.u = [1.0 / long, 0.0, -by / long];
            let mut leaning = stood(0.2);
            leaning.v = [0.0, 1.0 / long, by / long];
            let tools = [
                ("down", stood(0.2).moved([0.0, -by, 0.0])),
                ("aside", stood(0.2).moved([by, 0.0, 0.0])),
                ("up", stood(0.2).moved([0.0, by, 0.0])),
                ("grown", stood(0.4 + by)),
                ("turned", turned),
                ("leaning", leaning),
                ("across", tunnel((0.0, by)).moved([0.0, by, 0.0])),
            ];
            for (how, tool) in tools {
                let deep = depth(&block(), &cuts, &tool);
                for found in both_orders(&a, &tool.body(pose)) {
                    let say = format!("{what}, {how} by {by}, {deep} deep: {found:?}");
                    assert!(!(found.is_empty() && deep > zero), "{say}");
                    if deep > 1e-3 {
                        overlapping += 1;
                        assert!(!found.is_empty(), "{say}");
                    }
                    decided += usize::from(found.is_empty());
                }
            }
        }
    }
    assert!(overlapping > 60 && decided > 40, "{overlapping} {decided}");
}

/// **The two are read alike with no touch on record**: what is found is the
/// records owed, and that the solids are not placed until the block's own touch
/// has its record. Nothing says that they interfere.
#[test]
fn with_no_touch_on_record_the_two_do_not_interfere() {
    let pose = Pose::rest();
    let a = cut(&[groove(), tunnel((0.0, 0.0))], &pose);
    let mut both: Body<f64> = (*a).clone();
    topo::graft_disjoint_all_keyed(&mut both, &stood(0.2).body(&pose)).unwrap();
    let found =
        topo::validate_pseudomanifold(&both, &ContactRecords::default(), tol()).unwrap_err();
    assert!(
        (found.iter()).all(|e| matches!(
            e,
            ValidationError::UnrecordedContact { .. } | ValidationError::CensusUndecidable { .. }
        )),
        "{found:?}"
    );
}

/// The edges of `body` that hold `p` between their ends.
fn edges_through(body: &Body<f64>, p: P, pose: &Pose) -> Vec<topo::EdgeKey> {
    let p = pose.at(p);
    let holds = |e: &topo::EdgeKey| {
        let (a, b) = body.edge_vertices(*e).unwrap();
        let [a, b] = [a, b].map(|v| topo::readback::vertex_point(body, v).unwrap() - p);
        a.norm() > 1e-6 && b.norm() > 1e-6 && a.cross(b).norm() < 1e-12 && a.dot(b) < 0.0
    };
    body.edges().map(|(e, _)| e).filter(holds).collect()
}

/// **The crossing itself is a rest exactly where the two solids share nothing
/// beside the point.** Tools an edge of which goes through the origin, with a
/// wedge about it on a 15 degree grid, against [`depth`]: every narrow wedge
/// about the floor line and about a tunnel's ridge, where a tool can rest, and
/// others about edges drawn at any angle. Each is small enough that only the
/// walls through the origin reach it. The grid has walls and edges that lie in one
/// plane.
#[test]
fn the_crossing_agrees_with_what_the_solids_share_there() {
    let band = Band::linear(tol()).unwrap();
    let pose = &poses()[1];
    let (mut rests, mut elsewhere, mut crossings, mut open) = (0, 0, 0, 0);
    let mut seed = 0x9e37_79b9_7f4a_7c15_u64;
    let mut next = |n: u64| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed % n) as f64
    };
    for (what, tunnels) in tunnelled() {
        let cuts = [vec![groove()], tunnels].concat();
        let a = cut(&cuts, pose);
        let ring = |from: f64, wide: f64| {
            let ray = |deg: f64| {
                let (s, c) = f64::to_radians(deg).sin_cos();
                (0.1 * c, 0.1 * s)
            };
            [(0.0, 0.0), ray(from), ray(from + wide)]
        };
        let small = (-0.1, 0.1);
        let mut tools = vec![];
        for turn in 0..24 {
            for wide in 1..6 {
                let ring = ring(15.0 * f64::from(turn), 15.0 * f64::from(wide));
                tools.push(Bar::up(&ring, small));
                let along = &cuts[1];
                tools.push(Bar {
                    section: ring.to_vec(),
                    span: small,
                    ..along.clone()
                });
            }
        }
        for _ in 0..150 {
            let way = ((next(7) - 3.0) * 0.2, (next(9) - 4.0) * 0.35);
            let ring = ring(15.0 * next(24), 15.0 * (1.0 + next(11)));
            tools.push(Bar::through(way, &ring, small));
        }
        for tool in tools {
            let deep = depth(&block(), &cuts, &tool);
            let b = tool.body(pose);
            for first in [true, false] {
                let mut both: Body<f64> = if first { (*a).clone() } else { (*b).clone() };
                topo::graft_disjoint_all_keyed(&mut both, if first { &b } else { &a }).unwrap();
                let through = edges_through(&both, [0.0; 3], pose);
                let solid = |e: topo::EdgeKey| {
                    let he = both.get_edge(e).unwrap().he_plus;
                    both.solid_of_face(both.face_of_half_edge(he).unwrap())
                };
                let line = |e: topo::EdgeKey| {
                    let (a, b) = both.edge_vertices(e).unwrap();
                    let [a, b] = [a, b].map(|v| topo::readback::vertex_point(&both, v).unwrap());
                    (b - a).normalize()
                };
                for (i, &x) in through.iter().enumerate() {
                    for &y in &through[i + 1..] {
                        if solid(x) == solid(y) || line(x).cross(line(y)).norm() < 1e-9 {
                            continue;
                        }
                        let read = topo::test_support::crossed_edges_rest(&both, (x, y), band);
                        let say = format!("{what}, {tool:?}: {deep}, {read:?}");
                        assert!(!(1e-12..1e-6).contains(&deep), "between the two: {say}");
                        match read {
                            Some(true) if deep < 1e-12 => rests += 1,
                            // The two edges alone rest, and leave the solids'
                            // other cells to other touches.
                            Some(true) => {
                                assert!(!together(&[&a, &b]).is_empty(), "{say}");
                                elsewhere += 1;
                            }
                            Some(false) => {
                                assert!(deep > 1e-6, "{say}");
                                crossings += 1;
                            }
                            None => open += 1,
                        }
                        if deep < 1e-12 {
                            assert_eq!(read, Some(true), "{say}");
                        }
                    }
                }
            }
        }
    }
    assert!(
        rests > 50 && crossings > 200 && open == 0,
        "{rests} rests, {elsewhere} with an overlap elsewhere, {crossings} crossings, {open} open"
    );
}
