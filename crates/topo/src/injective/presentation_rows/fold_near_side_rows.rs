//! **What the fold-back past a curved next edge drops is off the face**
//! ([`graph_read`]'s, read by [`leaves_curve_as`]): where the vertex is on the
//! cell's edge and the next edge leaves by that edge at once, all of the cell
//! past the clip is face.
//!
//! **The pair.** The wall is `y = X·(1 + (u − ½)/δ)`, its chart `(u, v)` turned
//! by `lean` from `(X, Z)` about the vertex `(½, ½)`. It shares the edge `E`,
//! `X = 0` going up `Z`, with the plane `y = 0`, and meets that plane again
//! along the chart line `u = ½ − δ`. The wall's next edge `O` turns from `E` by
//! `turn` onto the wall's face, and is run on in its own line by a third edge.
//! The plane's face lies between `E` and a line below `−X`.
//!
//! **Every length is in ε**: a chart unit is `10⁵ ε` metres, so the bodies are
//! one body at every ε.

use super::*;

test_utils::gated_to![
    "crates/topo/src/injective.rs",
    "crates/topo/src/injective/presentation_rows/fold_near_side_rows.rs",
];

type P = (f64, f64);

/// ε in chart units.
const EPS: f64 = 1e-5;

/// A chart unit, in metres.
fn unit_len() -> f64 {
    band().zero() / EPS
}

fn knots(k: Vec<f64>, degree: usize) -> geom_core::spline::Knots<Interval> {
    let k = geom_core::spline::KnotVector::clamped(k, degree).expect("knots");
    geom_core::spline::Knots::from(k).fixture_at(Interval::from_f64)
}

/// A chain of Béziers of one degree in the wall's `(X, Z)`, each on from the
/// last's end: their control points, the shared ones once.
#[derive(Clone, Debug)]
struct Run {
    degree: usize,
    points: Vec<P>,
}

/// The chords through `points`.
fn chords(points: &[P]) -> Run {
    Run {
        degree: 1,
        points: points.to_vec(),
    }
}

/// The control points of the product of two Bézier functions of one degree.
fn product(a: &[f64], b: &[f64]) -> Vec<f64> {
    let d = a.len() - 1;
    let choose = |n: usize, k: usize| (0..k).fold(1, |c, i| c * (n - i) / (i + 1));
    let real = |i: usize| f64::from(u32::try_from(i).expect("few"));
    (0..=2 * d)
        .map(|k| {
            (k.saturating_sub(d)..=k.min(d))
                .map(|i| real(choose(d, i) * choose(d, k - i)) * a[i] * b[k - i])
                .sum::<f64>()
                / real(choose(2 * d, k))
        })
        .collect()
}

#[derive(Clone, Debug)]
struct Pose {
    /// The chart's turn, radians.
    lean: f64,
    /// Where the two surfaces meet again, chart units; none if infinite.
    delta: f64,
    /// `O`'s turn from `E`, radians, and its length, chart units.
    turn: f64,
    short: f64,
    /// The plane face's second edge, radians below `−X`.
    foot: f64,
    cell: ChartRect,
    /// The plane's cell, chart units.
    reach: f64,
}

impl Pose {
    /// The chart point at `(X, Z)`.
    fn chart(&self, (x, z): P) -> P {
        let (n, c) = self.lean.sin_cos();
        (0.5 + c * x - n * z, 0.5 + n * x + c * z)
    }

    /// The space point of the blossom at the `(X, Z)` points `p` and `q`: the
    /// wall's own point where the two are one.
    fn blossom(&self, p: P, q: P) -> Point3<Interval> {
        let u = |p: P| self.chart(p).0 - 0.5;
        let y = 0.5 * (p.0 * (1.0 + u(q) / self.delta) + q.0 * (1.0 + u(p) / self.delta));
        let s = unit_len();
        pt3(s * 0.5 * (p.0 + q.0), s * y, s * 0.5 * (p.1 + q.1))
    }

    fn surface(&self) -> Surface<Interval> {
        let (n, c) = self.lean.sin_cos();
        let plane = |u: f64, v: f64| {
            let (a, b) = (u - 0.5, v - 0.5);
            (c * a + n * b, -n * a + c * b)
        };
        let ends = [(0.0, 0.0), (0.0, 1.0), (1.0, 1.0)];
        let mut net = Vec::new();
        for (u1, u2) in ends {
            for (v1, v2) in ends {
                // Symmetric in each pair apart: the mean of the two pairings.
                let (a, b) = (
                    self.blossom(plane(u1, v1), plane(u2, v2)),
                    self.blossom(plane(u1, v2), plane(u2, v1)),
                );
                net.push(a + (b - a) * at(0.5));
            }
        }
        let k = || knots(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2);
        let net = geom::NurbsSurface::new(k(), k(), net, vec![iv0(1.0); 9]).expect("a net");
        Surface::Nurbs(std::sync::Arc::new(net))
    }

    /// The point `t` along `O`'s line.
    fn along(&self, t: f64) -> P {
        (-t * self.turn.sin(), t * self.turn.cos())
    }

    /// Edge `n` on the wall along `run`: its space curve the wall's own over it.
    fn rim(&self, n: u64, ends: [u64; 2], plus: bool, run: &Run) -> Rim {
        let (d, pieces) = (run.degree, (run.points.len() - 1) / run.degree);
        let knots = |degree: usize| {
            let count = |i: usize| f64::from(u32::try_from(i).expect("few"));
            let inner =
                (1..pieces).flat_map(|i| core::iter::repeat_n(count(i) / count(pieces), degree));
            let k: Vec<f64> = core::iter::repeat_n(0.0, degree + 1)
                .chain(inner)
                .chain(core::iter::repeat_n(1.0, degree + 1))
                .collect();
            knots(k, degree)
        };
        // `y = X·(1 + (u − ½)/δ)` is of twice the image's degree: each piece's
        // control points are the products of its factors', and `X` and `Z` the
        // same with one.
        let mut space: Vec<Point3<Interval>> = Vec::new();
        for i in 0..pieces {
            let ctrl = &run.points[d * i..=d * (i + 1)];
            let of = |f: &dyn Fn(P) -> f64| ctrl.iter().map(|&p| f(p)).collect::<Vec<f64>>();
            let (x, one) = (of(&|p| p.0), of(&|_| 1.0));
            let y = product(&x, &of(&|p| 1.0 + (self.chart(p).0 - 0.5) / self.delta));
            let (x, z) = (product(&x, &one), product(&of(&|p| p.1), &one));
            let s = unit_len();
            let points = (0..=2 * d).map(|k| pt3(s * x[k], s * y[k], s * z[k]));
            space.extend(points.skip(usize::from(i > 0)));
        }
        let weights = |n| vec![iv0(1.0); n];
        let chart: Vec<_> = run.points.iter().map(|&p| p2(self.chart(p))).collect();
        let (c, n3) = (chart.len(), space.len());
        let image = geom::NurbsCurve2::new(knots(d), chart, weights(c)).expect("the image");
        let carrier = geom::NurbsCurve3::new(knots(2 * d), space, weights(n3)).expect("the curve");
        let image = geom_brep::Pcurve::General(std::sync::Arc::new(image));
        Rim {
            key: edge(n),
            arc: Some(RunEdge::new(
                Curve3::Nurbs(std::sync::Arc::new(carrier)),
                (iv0(0.0), iv0(1.0)),
            )),
            ends: ends.map(vertex),
            uses: vec![Use {
                plus,
                image: None,
                iso: None,
                curve: ChartCurve::of(image, (0.0, 1.0), false),
            }],
            ..Rim::bare()
        }
    }

    /// The wall's boundary, its next edge along `next` from its stored start at the
    /// vertex, or back to it where `end` is [`End::Finish`], and run on in its own
    /// line by a third edge.
    fn wall(&self, next: &Run, end: End) -> Boundary {
        let e = [(0.0, 0.0), (0.0, 0.4)];
        let [.., p, q] = next.points.as_slice() else {
            panic!("a next edge: {next:?}")
        };
        let (d, r) = ((q.0 - p.0, q.1 - p.1), 0.1 / (q.0 - p.0).hypot(q.1 - p.1));
        let third = [*q, (q.0 + r * d.0, q.1 + r * d.1)];
        let mut back = next.clone();
        back.points.reverse();
        let next = match end {
            End::Start => self.rim(11, [1, 11], false, next),
            End::Finish => self.rim(11, [11, 1], true, &back),
        };
        boundary(
            vec![
                self.rim(10, [1, 10], true, &chords(&e)),
                next,
                self.rim(12, [11, 12], false, &chords(&third)),
            ],
            vec![
                (1, self.blossom(e[0], e[0])),
                (10, self.blossom(e[1], e[1])),
                (11, self.blossom(third[0], third[0])),
                (12, self.blossom(third[1], third[1])),
            ],
            (0.0, 1.0),
        )
    }

    /// How the wall's cell is presented, its next edge along `next`.
    fn reading(&self, next: &Run, end: End) -> Reading {
        let b = self.wall(next, end);
        with_piece(&self.surface(), &b, 1, self.cell, |x| {
            let Ok(p) = present_chart(x, &[0], &[vertex(1)], band()) else {
                return Reading::Refused;
            };
            let Presentation::Of(q) = &p else {
                return Reading::Otherwise;
            };
            let Zero::Curve(side, c) = &q.zero else {
                return Reading::Otherwise;
            };
            let (at_v, (lo, hi)) = (0.5, side.axis().other().of((q.x, q.y)));
            let clipped = (lo - at_v).abs().min((hi - at_v).abs()) <= 1.1 * EPS;
            if matches!(q.map, Map::Chart) && c.past.is_none() && c.run.is_none() && clipped {
                Reading::FoldedBack(side.axis().other())
            } else {
                Reading::Otherwise
            }
        })
    }

    /// How deep the two faces cross clear of `E`, in ε, by points of the
    /// chart line they meet again on: the least of how far the point is from
    /// `E`, from `O`'s line, from the plane face's second edge, and from the two
    /// cells' sides.
    fn crossing(&self) -> f64 {
        let n = self.lean.sin();
        let at_line = |t: f64| {
            // `u = ½ − δ`, `v = ½ + t`.
            let c = self.lean.cos();
            (-c * self.delta + n * t, n * self.delta + c * t)
        };
        let (d, f) = (self.along(1.0), (-self.foot.cos(), self.foot.sin()));
        (0..200)
            .map(|i| {
                let t = self.reach * f64::from(i) / 200.0;
                let (x, z) = at_line(t);
                let (u, v) = self.chart((x, z));
                let (cu, cv) = self.cell;
                [
                    -x,
                    x * d.1 - z * d.0,
                    x * f.1 - z * f.0,
                    u - cu.0,
                    cu.1 - u,
                    v - cv.0,
                    cv.1 - v,
                    self.reach + x,
                    self.reach - z.abs(),
                ]
                .into_iter()
                .fold(f64::INFINITY, f64::min)
            })
            .fold(f64::NEG_INFINITY, f64::max)
            / EPS
    }

    /// The pair certified, each way round, the wall's next edge stored from the
    /// vertex or to it, and whether the wall's cell holds the corner's two edges
    /// alone.
    fn asked(&self) -> ([[bool; 2]; 2], bool) {
        self.asked_from((0.0, 0.0))
    }

    /// [`Pose::asked`], the wall's next edge stored from `slip` off the vertex in
    /// the chart to its own far end.
    fn asked_from(&self, slip: P) -> ([[bool; 2]; 2], bool) {
        let (n, c) = self.lean.sin_cos();
        let start = (c * slip.0 + n * slip.1, c * slip.1 - n * slip.0);
        self.asked_of(&chords(&[start, self.along(self.short)]))
    }

    /// [`Pose::asked`], the wall's next edge along `next`.
    fn asked_of(&self, next: &Run) -> ([[bool; 2]; 2], bool) {
        let [a, b] = [End::Start, End::Finish].map(|end| self.asked_at(next, end));
        ([a.0, b.0], a.1 == 2 && b.1 == 2)
    }

    fn asked_at(&self, next: &Run, end: End) -> ([bool; 2], usize) {
        let wall = self.surface();
        let ours = self.wall(next, end);
        let e = [(0.0, 0.0), (0.0, 0.4)];
        let s = unit_len();
        let o = pt3(0.0, 0.0, 0.0);
        let plane = Surface::Plane {
            frame: geom::Frame::new(o, Vec3::unit_y(), Vec3::unit_z()),
        };
        let mut shared = self.rim(10, [1, 10], false, &chords(&e));
        shared.uses[0].curve = None;
        let (n, c) = self.foot.sin_cos();
        let foot = Curve3::line(
            o,
            geom_core::UnitVec3::along(Vec3::new(iv0(-c), iv0(0.0), iv0(n))),
        );
        let foot = Rim {
            key: edge(21),
            arc: Some(RunEdge::new(foot, (iv0(0.0), iv0(0.4 * s)))),
            ends: [vertex(1), vertex(21)],
            uses: vec![Use {
                plus: true,
                image: None,
                iso: None,
                curve: None,
            }],
            ..Rim::bare()
        };
        let theirs = boundary(
            vec![shared, foot],
            vec![
                (1, o),
                (10, self.blossom(e[1], e[1])),
                (21, pt3(-0.4 * s * c, 0.0, 0.4 * s * n)),
            ],
            (-s, s),
        );
        let near = Near {
            edges: vec![(0, 0)],
            vertices: vec![vertex(1)],
        };
        let far = self.reach * s;
        with_piece(&wall, &ours, 1, self.cell, |x| {
            with_piece(&plane, &theirs, 2, ((-far, far), (-far, far)), |y| {
                let holds =
                    |a, b| matches!(certify_pair(a, b, &near, band()), Outcome::Certified { .. });
                ([holds(x, y), holds(y, x)], x.local.edges.len())
            })
        })
    }
}

/// How a wall's cell is presented ([`Pose::reading`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Reading {
    /// Not at all.
    Refused,
    /// `E` up to the vertex its zero, read past nothing, in the chart's own
    /// columns along this axis, which stop at the vertex's within ε:
    /// [`graph_read`]'s fold-back.
    FoldedBack(Axis),
    /// Some other way: the columns along the next edge ([`along_the_next_edge`]).
    Otherwise,
}

fn boundary(edges: Vec<Rim>, points: Vec<(u64, Point3<Interval>)>, extent: P) -> Boundary {
    Boundary {
        closes: false,
        unmet: None,
        loops: [None; 2],
        corners: Vec::new(),
        sense: geom_brep::FaceSense::ALONG,
        edges,
        vertices: points.into_iter().map(|(n, p)| (vertex(n), p)).collect(),
        extent: Some([extent; 2]),
        walk: None,
        facts: None,
        posed: false,
    }
    .with_tier_3_read()
}

/// `f` of the piece of face `n` in `cell`, with what the cell is local to.
fn with_piece<T>(
    surface: &Surface<Interval>,
    b: &Boundary,
    n: u64,
    cell: ChartRect,
    f: impl FnOnce(&Piece<'_>) -> T,
) -> T {
    let ball = chart_ball(surface, cell.0, cell.1);
    let local = Local::of(b, ball, band());
    f(&Piece {
        toward: None,
        face: face(n),
        surface,
        whole: false,
        boundary: b,
        u: cell.0,
        v: cell.1,
        local: &local,
        ball,
    })
}

/// `E` leaves the vertex `lean` degrees off the chart's `v`, and `O`, `long` ε,
/// runs `short_of` degrees short of `E` continued, down out of a cell that starts
/// at the vertex and is `wide` times as far across as `O` goes, 8 ε at the least.
/// The surfaces meet again `across` of the cell.
fn down_the_near_side(
    lean: f64,
    short_of: f64,
    long: f64,
    wide: f64,
    across: f64,
    foot: f64,
) -> Pose {
    let turn = (180.0 - short_of).to_radians();
    let lean = lean.to_radians();
    let onward = (lean + turn).sin() * long * EPS;
    let h = wide * onward.max(8.0 * EPS);
    Pose {
        lean,
        delta: across * h,
        turn,
        short: long * EPS,
        foot,
        cell: ((0.5 - h, 0.5), (0.5, 0.5 + 0.8 * h)),
        reach: 2.0 * h,
    }
}

/// **One pose of [`a_crossing_past_the_clip_is_not_certified`]**, for every run.
///
/// Red if the fold-back asks nothing of the near side.
#[test]
fn a_crossing_past_the_clip_is_not_certified_in_one_pose() {
    let pose = down_the_near_side(-13.0, 1.0, 60.0, 2.5, 0.6, -0.3);
    let deep = pose.crossing();
    assert!(deep > 3.0, "the pose crosses {deep:.1} ε deep");
    assert_eq!(pose.asked(), ([[false; 2]; 2], true));
}

/// **A cell whose vertex is on the side the next edge leaves by is not
/// folded back over a crossing.** `O` is 40 to 180 ε long and leaves the cell
/// down its near side at once, no more than ε of it onward, so the clip is at
/// the vertex and drops the whole cell, all of it face. The plane meets the wall
/// there again, more than 1.5 ε clear of `E`, of the faces' other edges and of
/// the cells.
///
/// Red if the fold-back asks nothing of the near side: 42 of the 92 pairs whose
/// cell holds `E` and `O` alone are then certified, crossing up to 23 ε deep. A
/// cell that holds the third edge too is read by no corner, so those poses ask
/// nothing. Red too, with the next edge stored to the vertex, if its climb is
/// read along its own parameter and not away from the vertex.
#[test]
fn a_crossing_past_the_clip_is_not_certified() {
    let (mut met, mut corners) = (0, 0);
    for lean in [-6.0_f64, -13.0, -27.0] {
        for short_of in [1.0_f64, 12.0] {
            for long in [40.0, 75.0, 110.0, 180.0] {
                for wide in [1.5, 2.5] {
                    for (across, foot) in [(0.3, 0.1), (0.3, -0.3), (0.6, 0.1), (0.6, -0.3)] {
                        let pose = down_the_near_side(lean, short_of, long, wide, across, foot);
                        if pose.crossing() < 1.5 {
                            continue;
                        }
                        met += 1;
                        let (certified, alone) = pose.asked();
                        corners += usize::from(alone);
                        assert_eq!(
                            certified,
                            [[false; 2]; 2],
                            "crossing {:.1} ε deep: {pose:?}",
                            pose.crossing()
                        );
                    }
                }
            }
        }
    }
    assert!(
        corners >= 30,
        "{corners} cells of {met} hold the corner alone"
    );
}

/// **A corner all but straight, its next edge long, is not folded back over a
/// crossing either.** Both edges run within a drift of ε of the chart's `v`, so
/// `O`, which may be a thousand ε long and more, still goes no farther onward
/// than the clip allows.
///
/// A watch, and no pin of the near side: with that not asked none is certified
/// either.
#[test]
fn a_crossing_past_the_clip_of_an_all_but_straight_corner_is_not_certified() {
    let mut rng = test_utils::fuzz::pinned_sweep("straight_corner_past_the_clip", 0x5eed_f01d);
    let log = |rng: &mut test_utils::fuzz::Rng, lo: f64, hi: f64| rng.range(lo.ln(), hi.ln()).exp();
    let (mut met, mut corners) = (0, 0);
    while met < 40 {
        let short = log(&mut rng, 100.0 * EPS, 0.19);
        let drift = log(&mut rng, 0.05, 2.0) * 64.0 * EPS / short;
        let lean = drift.min(1.0) * (1.0 + rng.unit()) - core::f64::consts::FRAC_PI_2;
        let turn = core::f64::consts::PI - drift.min(1.0) * log(&mut rng, 1e-3, 1.0);
        let h = log(&mut rng, 20.0 * EPS, (0.3 * short).max(21.0 * EPS));
        let pose = Pose {
            lean,
            delta: rng.range(0.05, 0.6) * h,
            turn,
            short,
            foot: -0.5,
            cell: ((0.5 - h, 0.5), (0.5, 0.5 + 0.5 * h)),
            reach: 2.0 * h,
        };
        if pose.crossing() < 1.5 {
            continue;
        }
        met += 1;
        let (certified, alone) = pose.asked();
        corners += usize::from(alone);
        assert_eq!(
            certified,
            [[false; 2]; 2],
            "crossing {:.1} ε deep: {pose:?}",
            pose.crossing()
        );
    }
    assert!(
        corners >= 20,
        "{corners} cells of {met} hold the corner alone"
    );
}

/// **A next edge stored from a point off the vertex is not folded back over a
/// crossing either**: the poses of [`a_crossing_past_the_clip_is_not_certified`],
/// `O` stored from up to 0.95 ε off the vertex, in eight directions of the
/// chart. Stored from below the cell's near side it meets the cell nowhere, or in
/// no piece that is decided, though all of the cell is face.
///
/// Red if the walk along `O` holds with no piece of it decided
/// ([`walk_from_vertex`]), and red if the near side is not asked.
#[test]
fn a_next_edge_stored_off_the_vertex_is_not_folded_back_over_a_crossing() {
    let (mut met, mut corners) = (0, 0);
    for lean in [-13.0_f64, -27.0] {
        for short_of in [1.0_f64, 12.0] {
            for long in [40.0, 75.0] {
                let pose = down_the_near_side(lean, short_of, long, 2.5, 0.6, -0.3);
                if pose.crossing() < 1.5 {
                    continue;
                }
                for off in [1e-11, 0.3 * EPS, 0.6 * EPS, 0.95 * EPS] {
                    for turn in 0..8 {
                        let (n, c) = (f64::from(turn) * core::f64::consts::FRAC_PI_4).sin_cos();
                        let slip = (off * c, off * n);
                        met += 1;
                        let (certified, alone) = pose.asked_from(slip);
                        corners += usize::from(alone);
                        assert_eq!(certified, [[false; 2]; 2], "from {slip:?}: {pose:?}");
                    }
                }
            }
        }
    }
    assert!(
        corners >= 20,
        "{corners} cells of {met} hold the corner alone"
    );
}

/// **A next edge that rises from the near side and then curls out by it is not
/// folded back over a crossing.** `O` rises 1.2 ε from the vertex, up the cell, and
/// then bends down out of it, less steep than `E` continued, so it stays on the
/// curve's face side and within ε of the vertex's column. All of the cell past it
/// is face.
///
/// Red if the pieces after the first are not asked where they are.
#[test]
fn a_next_edge_that_rises_and_curls_out_is_not_folded_back_over_a_crossing() {
    let pose = down_the_near_side(-6.0, 1.0, 60.0, 2.5, 0.6, -0.3);
    let deep = pose.crossing();
    assert!(deep > 3.0, "the pose crosses {deep:.1} ε deep");
    // In the chart, off the vertex.
    let (n, c) = pose.lean.sin_cos();
    let next = Run {
        degree: 2,
        points: [(0.0, 0.0), (0.0, 9.8), (-4.8, -60.0)]
            .map(|(a, b)| (EPS * (c * a + n * b), EPS * (-n * a + c * b)))
            .to_vec(),
    };
    assert_eq!(pose.asked_of(&next), ([[false; 2]; 2], true));
}

/// **The vertex on the near side bars no fold-back where the next edge goes up
/// from it.** The corner is square to the chart, `O` along the far way, in a
/// cell that starts at the vertex's row and runs past its column. The wall and
/// the plane meet at `E` alone.
///
/// Red if the near side is asked its distance at the vertex, or if the
/// fold-back asks what no edge meets.
#[test]
fn a_next_edge_up_from_the_near_side_is_folded_back() {
    let h = 1e3 * EPS;
    let pose = Pose {
        lean: 0.0,
        delta: 1e3 * h,
        turn: core::f64::consts::FRAC_PI_2,
        short: 0.3,
        foot: -0.3,
        cell: ((0.5 - h, 0.5), (0.5 - 0.3 * h, 0.5 + h)),
        reach: 2.0 * h,
    };
    assert_eq!(pose.asked(), ([[true; 2]; 2], true));
    let next = chords(&[(0.0, 0.0), pose.along(pose.short)]);
    for end in [End::Start, End::Finish] {
        let got = pose.reading(&next, end);
        assert_eq!(got, Reading::FoldedBack(Axis::V), "{end:?}");
    }
}

/// **A next edge that rises from the vertex and then levels off is folded back
/// where it is past the band off the near side by then**, in metres, and not where
/// it is within it. `E` leaves the vertex a degree off the chart's `v`, and `O` goes
/// straight up from it, bends over and falls, less steep than `E` continued, out of
/// a cell that ends a third of an ε past the vertex. A chart unit is `10⁵ ε`, so the
/// band is not its number there; a distance is decided past it from ten times ε.
///
/// Red if only a rising edge is off the near side, if its distance is read off
/// the far side, or in chart units for metres.
#[test]
fn a_next_edge_that_levels_off_is_folded_back_past_the_band() {
    let cell = ((0.5 - 0.3 * EPS, 0.5 + 10.0 * EPS), (0.5, 0.5 + 10.0 * EPS));
    for (up, folded) in [(15.0 * EPS, true), (5.0 * EPS, false)] {
        let over = [(0.0, 0.0), (0.0, 5.0 * up), (-3.75 * EPS, -15.0 * up)];
        for end in [End::Start, End::Finish] {
            let got = flat(-1.0_f64.to_radians(), (2, &over), cell, end);
            let is = got == Reading::FoldedBack(Axis::U);
            assert_eq!(is, folded, "{got:?}, {up} up, {end:?}");
        }
    }
}

/// **A next edge that leaves the cell at once is read from its own start, off the
/// vertex as it is stored.** `E` runs along the foot of the cell and `O` straight
/// up beside it, stored from up to 0.9 ε off, so no point of it is in the
/// cell: the corner is folded back at the vertex's column all the same.
///
/// Red if the cell is not widened to the next edge's start.
#[test]
fn a_next_edge_that_leaves_the_cell_is_read_from_its_start() {
    let h = 1e-2;
    let cell = ((0.5, 0.5 + h), (0.5, 0.5 + h));
    for off in [1e-11, 0.4 * EPS, 0.9 * EPS] {
        let next = [(-off, 0.0), (-off, 3.0 * h)];
        for end in [End::Start, End::Finish] {
            let got = flat(-core::f64::consts::FRAC_PI_2, (1, &next), cell, end);
            assert_eq!(got, Reading::FoldedBack(Axis::U), "from {off} off, {end:?}");
        }
    }
}

/// **The gap at the vertex and the next edge's stray past it are one distance**,
/// held within ε. `O` starts a part of an ε past the vertex the way the clip is,
/// bows as far again past that and comes back, up the cell: at 0.3 ε and 0.3 more
/// the corner is folded back, and at 0.56 ε and 0.56 more it is not, though each
/// part is within ε.
///
/// Red if the two are each held to ε alone.
#[test]
fn a_next_edges_gap_and_its_stray_are_one_distance() {
    let h = 1e-2;
    let cell = ((0.5 - 0.3 * h, 0.5 + h), (0.5, 0.5 + h));
    for (part, folded) in [(0.3 * EPS, true), (0.56 * EPS, false)] {
        // Half way along it is `2·part` past the vertex.
        let bow = [(-part, 0.0), (-3.0 * part, 1.5 * h), (-part, 3.0 * h)];
        for end in [End::Start, End::Finish] {
            let got = flat(-core::f64::consts::FRAC_PI_2, (2, &bow), cell, end);
            let is = got == Reading::FoldedBack(Axis::U);
            assert_eq!(is, folded, "{part} twice, {end:?}: {got:?}");
        }
    }
}

/// How the cell of a flat wall is presented, `E` leaving the vertex `lean` off
/// the chart's `v`, `O` the chain `chain` of Béziers of `degree` in the chart from
/// the vertex.
fn flat(lean: f64, (degree, chain): (usize, &[P]), cell: ChartRect, end: End) -> Reading {
    let pose = Pose {
        lean,
        delta: f64::INFINITY,
        turn: 0.0,
        short: 0.0,
        foot: 0.0,
        cell,
        reach: 0.0,
    };
    let (n, c) = lean.sin_cos();
    let points = chain
        .iter()
        .map(|&(a, b)| (c * a + n * b, -n * a + c * b))
        .collect();
    pose.reading(&Run { degree, points }, end)
}

/// **A next edge that leaves by the near side, or runs under the shared edge,
/// is not folded back, wherever else it meets the cell.** The wall is flat, `E`
/// leaves the vertex 15° off the chart's `v`, and `O` is a chain of chords:
///
/// - out by the near side, round the cell and in and out over its far side,
///   where its last point in the cell is well off the near side;
/// - round the vertex within ε of its column and back under `E`.
///
/// In both the cell past the clip is face. The walk along `O` refuses each
/// before the near side is asked ([`walk_from_vertex`]): it comes back into the
/// cell, or falls toward the curve's far side.
#[test]
fn a_next_edge_that_comes_round_is_not_folded_back() {
    let h = 1e-2;
    let round: [P; 8] = [
        (0.0, 0.0),
        (-1.7 * EPS, -4.7 * EPS),
        (-2.0 * h, -2.0 * h),
        (-2.0 * h, 2.0 * h),
        (0.05 * h, 2.0 * h),
        (0.1 * h, 0.9 * h),
        (0.2 * h, 2.0 * h),
        (0.2 * h, 5.0 * h),
    ];
    let under: [P; 4] = [
        (0.0, 0.0),
        (-0.5 * EPS, -2.0 * EPS),
        (2.0 * h, 2.0 * h),
        (5.0 * h, 2.0 * h),
    ];
    for (what, chain, low) in [("round", &round[..], 0.0), ("under", &under[..], -0.3 * h)] {
        let cell = ((0.5 - h, 0.5 + 0.5 * h), (0.5 + low, 0.5 + h));
        let shown = flat(-15.0_f64.to_radians(), (1, chain), cell, End::Start);
        assert_eq!(shown, Reading::Refused, "{what}");
    }
}

/// **A corner whose next edge is long is not certified over a crossing in its
/// cell**, the vertex on the cell's side or within it, whichever reading of the
/// corner is asked: its run, the curve up to the vertex or the fold-back.
///
/// A watch, and no pin of one reading: 3,282 such pairs were asked at three ε
/// on 2026-12-29, and none was certified. These are 96 of the kind.
#[test]
fn a_crossing_beside_a_long_next_edge_is_not_certified() {
    let mut met = 0;
    for lean in [-15.0_f64, -45.0] {
        for h in [1e3 * EPS, 30.0 * EPS] {
            for (past, below) in [(0.0, 0.0), (0.1, 0.0), (0.1, -0.3)] {
                for across in [0.1, 0.6] {
                    for turn in [60.0_f64, 100.0, 120.0, 160.0] {
                        let pose = Pose {
                            lean: lean.to_radians(),
                            delta: across * h,
                            turn: turn.to_radians(),
                            short: 0.2,
                            foot: -0.5,
                            cell: ((0.5 - h, 0.5 + past * h), (0.5 + below * h, 0.5 + 0.5 * h)),
                            reach: 2.0 * h,
                        };
                        if pose.crossing() < 3.0 {
                            continue;
                        }
                        met += 1;
                        assert_eq!(pose.asked(), ([[false; 2]; 2], true), "{pose:?}");
                    }
                }
            }
        }
    }
    assert!(met >= 60, "{met} poses cross");
}
