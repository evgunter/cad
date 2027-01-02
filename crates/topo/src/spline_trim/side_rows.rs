//! **The side of a spline face's loops, read at a point**
//! ([`super::Sheet::side`], under [`super::super::chart_side`]): what the
//! chains wind, how far clear the point has to stand, and which loops read
//! no side and why.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::{Curve3, NurbsCurve3, NurbsSurface};
use geom_brep::FaceSense;
use geom_core::spline::KnotVector;
use geom_core::work::{Cap, Counted};
use geom_core::{Band, Decide, Interval, Point3, Real, Sign, Tol, Vec3};

use super::super::{Channel, ChartSideUnread, CurvedSideWhy, Node, Piece, Rect, chart_side};
use super::{Edge, Loop, Net, Row, Sheet, SideUnread};
use crate::pcurves::SplineTrimGap;
use crate::{Body, FaceKey, ValidationError};

type P = [f64; 2];

fn eps() -> f64 {
    Tol::witness().get().eps
}

fn witness() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

fn band(zero: f64) -> Band {
    Band::new(zero, zero * 1.05).unwrap()
}

fn node([u, v]: P, w: f64) -> Node<f64> {
    [u * w, v * w, w]
}

fn seg(a: P, b: P) -> Piece<f64> {
    Piece::segment(node(a, 1.0), node(b, 1.0))
}

/// The piece through `net`, each node a point and its weight.
fn curve(net: &[(P, f64)]) -> Piece<f64> {
    Piece {
        net: net.iter().map(|&(p, w)| node(p, w)).collect(),
    }
}

fn polygon(points: &[P]) -> Vec<Piece<f64>> {
    (0..points.len())
        .map(|i| seg(points[i], points[(i + 1) % points.len()]))
        .collect()
}

fn back(chain: &[Piece<f64>]) -> Vec<Piece<f64>> {
    chain.iter().rev().cloned().map(Piece::reversed).collect()
}

/// `chain` with its channels swapped, which mirrors it.
fn transposed(chain: &[Piece<f64>]) -> Vec<Piece<f64>> {
    let swap = |p: &Piece<f64>| Piece {
        net: p.net.iter().map(|&[x, y, w]| [y, x, w]).collect(),
    };
    chain.iter().map(swap).collect()
}

/// The circle about `c`, counterclockwise, as four rational quarters.
fn disc([x, y]: P, r: f64) -> Vec<Piece<f64>> {
    let w = core::f64::consts::FRAC_1_SQRT_2;
    let ring = [
        [1.0, 0.0],
        [1.0, 1.0],
        [0.0, 1.0],
        [-1.0, 1.0],
        [-1.0, 0.0],
        [-1.0, -1.0],
        [0.0, -1.0],
        [1.0, -1.0],
        [1.0, 0.0],
    ]
    .map(|[a, b]| [x + r * a, y + r * b]);
    (0..4)
        .map(|q| {
            let [a, m, b] = [ring[2 * q], ring[2 * q + 1], ring[2 * q + 2]];
            curve(&[(a, 1.0), (m, w), (b, 1.0)])
        })
        .collect()
}

fn knots(breaks: &[f64], p: usize) -> KnotVector {
    let last = breaks.len() - 1;
    let of = |(i, &k): (usize, &f64)| {
        std::iter::repeat_n(k, if i == 0 || i == last { p + 1 } else { p })
    };
    KnotVector::clamped(breaks.iter().enumerate().flat_map(of).collect(), p).unwrap()
}

/// `grid[i][j]` the control point at `u` index `i` and `v` index `j`, over
/// the breaks and at the degree of each channel.
fn surface(u: (&[f64], usize), v: (&[f64], usize), grid: &[Vec<[f64; 3]>]) -> NurbsSurface<f64> {
    let control: Vec<_> = grid
        .iter()
        .flatten()
        .map(|&[x, y, z]| Point3::new(x, y, z))
        .collect();
    let weights = vec![1.0; control.len()];
    NurbsSurface::new(knots(u.0, u.1), knots(v.0, v.1), control, weights).unwrap()
}

/// The plane as its own chart, `lo` to `hi` either way.
fn plane(lo: f64, hi: f64) -> NurbsSurface<f64> {
    let grid = [lo, hi].map(|x| vec![[x, lo, 0.0], [x, hi, 0.0]]);
    surface((&[lo, hi], 1), (&[lo, hi], 1), &grid)
}

/// A loop's pieces, and the edges that its rows are.
type Stated<S> = (Vec<Piece<S>>, Vec<Row<S>>);

/// Loops on a chart, stated in the chart's own coordinates.
struct On<'a> {
    chart: &'a NurbsSurface<f64>,
    periods: [Option<f64>; 2],
    wound: Option<Channel>,
    cuts: Cap,
}

impl<'a> On<'a> {
    fn open(chart: &'a NurbsSurface<f64>) -> Self {
        On {
            chart,
            periods: [None, None],
            wound: None,
            cuts: super::PIECES,
        }
    }

    /// The side at the scalar that `lift` goes to, the chains held about
    /// `start`.
    fn read<S: Decide<Value = S>>(
        &self,
        start: P,
        loops: &[Stated<f64>],
        band: Band,
        lift: impl Fn(f64) -> S + Copy,
    ) -> Result<Sign, SideUnread> {
        self.read_at(start, loops, band, lift).map(|(side, _)| side)
    }

    /// [`Self::read`], and the chart point it is read at.
    fn read_at<S: Decide<Value = S>>(
        &self,
        start: P,
        loops: &[Stated<f64>],
        band: Band,
        lift: impl Fn(f64) -> S + Copy,
    ) -> Result<(Sign, P), SideUnread> {
        let stated = geom_core::lift::Stated(lift);
        let chart: NurbsSurface<S> = self.chart.fixture_at(lift);
        let point = |p: Point3<f64>| p.map(lift);
        let loops: Vec<Stated<S>> = loops
            .iter()
            .map(|(pieces, rows)| {
                let piece = |p: &Piece<f64>| Piece {
                    net: p.net.iter().map(|h| h.map(lift)).collect(),
                };
                let row = |r: &Row<f64>| Row {
                    pieces: r.pieces.clone(),
                    edge: Edge {
                        carrier: r.edge.carrier.fixture_at(stated),
                        span: (lift(r.edge.span.0), lift(r.edge.span.1)),
                        ends: r.edge.ends.map(point),
                    },
                    forward: r.forward,
                };
                (
                    pieces.iter().map(piece).collect(),
                    rows.iter().map(row).collect(),
                )
            })
            .collect();
        let loops: Vec<_> = loops
            .iter()
            .map(|(pieces, rows)| Loop { pieces, rows })
            .collect();
        let domain = Rect {
            u: self.chart.knot_values_u().domain(),
            v: self.chart.knot_values_v().domain(),
        };
        Sheet::of(
            Net::of(&chart),
            (domain, start.map(lift)),
            self.periods.map(|p| p.map(lift)),
            &loops,
            self.wound,
            band,
        )?
        .side_within(band, self.cuts)
        .map(|(side, place)| (side, place.at))
    }

    /// The side of loops that their chains alone state, which both scalars
    /// agree on, and which the loops run the other way have turned over.
    fn side(&self, loops: &[Vec<Piece<f64>>], band: Band) -> Result<Sign, SideUnread> {
        let stated =
            |ls: &[Vec<Piece<f64>>]| -> Vec<_> { ls.iter().map(|l| (l.clone(), vec![])).collect() };
        let turned: Vec<_> = loops.iter().map(|l| back(l)).collect();
        let read = self.read([0.0; 2], &stated(loops), band, |x| x);
        let flip = |r: Result<Sign, SideUnread>| r.map(|s| s.flip());
        let same =
            |a: Result<Sign, SideUnread>, b: Result<Sign, SideUnread>, what: &str| match (a, b) {
                (Err(SideUnread::NotFound(_)), Err(SideUnread::NotFound(_))) => {}
                _ => assert_eq!(a, b, "{what}"),
            };
        let other = self.read([0.0; 2], &stated(&turned), band, |x| x);
        same(read, flip(other), "run the other way");
        let held = self.read([0.0; 2], &stated(loops), band, Interval::from_f64);
        same(read, held, "at an enclosure");
        read
    }
}

#[track_caller]
fn not_found(read: Result<Sign, SideUnread>) {
    assert!(matches!(read, Err(SideUnread::NotFound(_))), "{read:?}");
}

const SQUARE: [P; 4] = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];

/// `n` parabolic arches over `[0, 2]`, run left to right.
fn arches(n: usize) -> Vec<Piece<f64>> {
    let step = 2.0 / n as f64;
    let arch = |i: usize| {
        let (a, b) = (i as f64 * step, (i + 1) as f64 * step);
        curve(&[
            ([a, 0.0], 1.0),
            ([0.5 * (a + b), 0.1 * step], 1.0),
            ([b, 0.0], 1.0),
        ])
    };
    (0..n).map(arch).collect()
}

/// **A chain's side is which way it runs round what it bounds**,
/// counterclockwise positive: polygons, curved pieces that outweigh their
/// chords, rational pieces, and a face with a hole.
///
/// *Breaks if* the convention is turned round, or a curved piece is counted
/// as its chord.
#[test]
fn a_chain_reads_the_way_it_runs_round_what_it_bounds() {
    let sheet = plane(-6.0, 6.0);
    let on = On::open(&sheet);
    // The chords run counterclockwise, and the one curved side sweeps more
    // the other way.
    let mut lune = vec![curve(&[
        ([0.0, 0.0], 1.0),
        ([0.5, 4.0], 1.0),
        ([1.0, 0.0], 1.0),
    ])];
    lune.extend([
        seg([1.0, 0.0], [1.0, -0.1]),
        seg([1.0, -0.1], [0.0, -0.1]),
        seg([0.0, -0.1], [0.0, 0.0]),
    ]);
    let arch = vec![
        curve(&[
            ([0.0, 0.0], 1.0),
            ([1.0, 3.0], 1.0),
            ([2.0, 3.0], 1.0),
            ([3.0, 0.0], 1.0),
        ]),
        seg([3.0, 0.0], [0.0, 0.0]),
    ];
    let bulge = vec![
        curve(&[([0.0, 0.0], 1.0), ([2.0, 0.5], 1.0), ([0.0, 1.0], 1.0)]),
        seg([0.0, 1.0], [0.1, 0.5]),
        seg([0.1, 0.5], [0.0, 0.0]),
    ];
    for (name, loops, want) in [
        ("square", vec![polygon(&SQUARE)], Sign::Positive),
        ("disc", vec![disc([0.25, -0.5], 1.0)], Sign::Positive),
        ("lune", vec![lune], Sign::Negative),
        ("arch", vec![arch], Sign::Negative),
        ("bulge", vec![bulge], Sign::Positive),
        (
            "annulus",
            vec![disc([0.0; 2], 2.0), back(&disc([0.0; 2], 1.9))],
            Sign::Positive,
        ),
    ] {
        assert_eq!(on.side(&loops, witness()), Ok(want), "{name}");
    }
}

/// **A loop of thousands of edges is read**, though not every edge is
/// looked from.
///
/// *Breaks if* the convention is turned round.
#[test]
fn a_loop_of_many_edges_is_read() {
    let sheet = plane(-6.0, 6.0);
    let on = On::open(&sheet);
    let mut arched = arches(1100);
    arched.extend([
        seg([2.0, 0.0], [2.0, 2.0]),
        seg([2.0, 2.0], [0.0, 2.0]),
        seg([0.0, 2.0], [0.0, 0.0]),
    ]);
    let round: Vec<P> = (0..5000)
        .map(|i| {
            let t = core::f64::consts::TAU * f64::from(i) / 5000.0;
            [t.cos(), t.sin()]
        })
        .collect();
    for (name, chain) in [("arches", arched), ("round", polygon(&round))] {
        assert_eq!(on.side(&[chain], witness()), Ok(Sign::Positive), "{name}");
    }
}

/// **Loops that wind round one clear point as they do not round another
/// cross**, and no side is read off them: a figure of eight, a square and a
/// disc that stand half outside each other as outline and hole, and a loop
/// run round twice.
///
/// *Breaks if* the first clear point's winding is taken as the side, or a
/// hole's chain is left out of it.
#[test]
fn loops_that_cross_read_no_side() {
    let sheet = plane(-6.0, 6.0);
    let on = On::open(&sheet);
    let eight = polygon(&[[0.0, 0.0], [2.0, 2.0], [2.0, 0.0], [0.0, 1.0]]);
    let twice = [polygon(&SQUARE), polygon(&SQUARE)].concat();
    let pentagram: Vec<P> = (0..5)
        .map(|i| {
            let t = core::f64::consts::TAU * f64::from(i) * 0.4;
            [t.cos(), t.sin()]
        })
        .collect();
    let h = 3.2_f64.sqrt() / 2.0;
    let square = polygon(&[[-h, -h], [h, -h], [h, h], [-h, h]]);
    for (name, loops) in [
        ("eight", vec![eight]),
        ("twice", vec![twice]),
        ("pentagram", vec![polygon(&pentagram)]),
        ("square less disc", vec![square, back(&disc([0.0; 2], 1.0))]),
    ] {
        assert_eq!(
            on.side(&loops, witness()),
            Err(SideUnread::NoOneRegion),
            "{name}"
        );
    }
}

/// A figure of eight of `n` straight pieces, started a share `from` of the
/// way round it.
fn eight(n: usize, from: f64) -> Vec<P> {
    (0..n)
        .map(|i| {
            let t = core::f64::consts::TAU * (i as f64 / n as f64 + from);
            [t.sin(), t.sin() * t.cos()]
        })
        .collect()
}

/// `cuts` of a face's edges, and no more.
fn at_most(cuts: usize) -> Cap {
    Cap::new(
        &Counted {
            name: "curved_side_pieces",
            unit: "cuts of a face's edges",
        },
        cuts,
    )
}

/// **A cap decides whether there is an answer, never which**: a figure of
/// eight in one edge bounds no one region, and at every cap it reads that, or
/// that the cap was reached. At some caps its first lobe can be shown clear
/// and its second cannot, and that is no side.
///
/// *Breaks if* a point that winds otherwise and could not be tried is
/// passed over, or a reached cap is said as anything else.
#[test]
fn a_reached_cap_reads_no_side() {
    let sheet = plane(-6.0, 6.0);
    let mut p = eight(60, 0.3 / 20.0);
    p.push(p[0]);
    let mut pieces = Vec::new();
    let rows = vec![polyline(&p, &mut pieces)];
    let loops = [(pieces, rows)];
    let ran_out = |cuts: usize| {
        let on = On {
            cuts: at_most(cuts),
            ..On::open(&sheet)
        };
        match on.read([0.0; 2], &loops, witness(), |x| x) {
            Err(SideUnread::RanOut(out)) => {
                assert_eq!(out.spent(), cuts);
                true
            }
            read => {
                assert_eq!(read, Err(SideUnread::NoOneRegion), "{cuts}");
                false
            }
        }
    };
    let met: Vec<bool> = (0..100).map(ran_out).collect();
    let enough = met
        .iter()
        .position(|met| !met)
        .expect("a cap that is enough");
    assert!(enough > 1, "the one edge is cut for either lobe: {enough}");
    assert!(met[enough..].iter().all(|met| !met));
}

/// **The cap bounds the cutting and not the face**: a disc of 400 edges, of
/// which only a few beside the point have to be cut, reads its side under a
/// cap of 40 cuts.
///
/// *Breaks if* what an edge starts as is charged: then a sound face of more
/// edges than the cap is refused for its size.
#[test]
fn a_face_of_more_edges_than_the_cap_is_read() {
    let sheet = plane(-6.0, 6.0);
    let on = On {
        cuts: at_most(40),
        ..On::open(&sheet)
    };
    let round: Vec<P> = (0..400)
        .map(|i| {
            let t = core::f64::consts::TAU * f64::from(i) / 400.0;
            [t.cos(), t.sin()]
        })
        .collect();
    assert_eq!(on.side(&[polygon(&round)], witness()), Ok(Sign::Positive));
}

/// One edge whose carrier is the polyline through `p`, a point a knot, on
/// the plane's own chart.
fn polyline(p: &[P], pieces: &mut Vec<Piece<f64>>) -> Row<f64> {
    let n = p.len() - 1;
    let first = pieces.len();
    pieces.extend(p.windows(2).map(|w| seg(w[0], w[1])));
    let breaks: Vec<f64> = (0..=n).map(|i| i as f64 / n as f64).collect();
    let net: Vec<_> = p.iter().map(|q| Point3::new(q[0], q[1], 0.0)).collect();
    let ends = [net[0], net[n]];
    let carrier = NurbsCurve3::new(knots(&breaks, 1), net, vec![1.0; n + 1]).unwrap();
    let carrier = Curve3::Nurbs(std::sync::Arc::new(carrier));
    Row {
        pieces: first..pieces.len(),
        ..one_edge(carrier, (0.0, 1.0), ends)
    }
}

/// **A loop of one closed edge that crosses itself bounds no one region**,
/// wherever the edge starts.
///
/// *Breaks if* a loop is looked beside at the middle of its edge alone.
#[test]
fn one_edge_that_crosses_itself_reads_no_side() {
    let sheet = plane(-6.0, 6.0);
    for from in 0..20 {
        let mut p = eight(60, (f64::from(from) + 0.3) / 20.0);
        p.push(p[0]);
        let mut pieces = Vec::new();
        let rows = vec![polyline(&p, &mut pieces)];
        let read = On::open(&sheet).read([0.0; 2], &[(pieces, rows)], witness(), |x| x);
        assert_eq!(read, Err(SideUnread::NoOneRegion), "{from}");
    }
}

/// **What bounds nothing reads no side**: out and back, collinear, a curve
/// and its reverse, a strip a thousandth of ε wide, and a triangle that the
/// rounding of its rational corners is wider than, whichever way it runs. A
/// box carries that rounding. At `f64` nothing does, and that triangle may
/// read either way: what refuses its body is the session box, at the finish
/// (the module docs, "What `f64` rounds").
#[test]
fn a_chain_that_bounds_nothing_reads_no_side() {
    let sheet = plane(-6.0, 6.0);
    let on = On::open(&sheet);
    let (a, b) = ([0.0, 0.0], [1.0, 0.5]);
    let arc = curve(&[([0.0, 0.0], 1.0), ([1.0, 1.0], 0.75), ([2.0, 0.0], 1.0)]);
    let w = eps() * 1e-3;
    for chain in [
        vec![seg(a, b), seg(b, a)],
        polygon(&[[0.0, 0.0], [1.0, 1.0], [2.0, 2.0]]),
        vec![arc.clone(), arc.reversed()],
        polygon(&[[0.0, 0.0], [1.0, 0.0], [1.0, w], [0.0, w]]),
    ] {
        not_found(on.side(&[chain], witness()));
    }
    // Consecutive Fibonacci numbers: an area of 1/15106 over sides of 10⁷.
    let (f45, f44, f43) = (1_134_903_170.0_f64, 701_408_733.0_f64, 433_494_437.0_f64);
    let (o, p, q) = ([0.0, 0.0, 1.0], [f45, f44, 83.0], [f44, f43, 91.0]);
    let sheet = plane(0.0, 2e7);
    let on = On::open(&sheet);
    let there = vec![
        Piece::segment(o, p),
        Piece::segment(p, q),
        Piece::segment(q, o),
    ];
    for chain in [
        there.clone(),
        back(&there),
        transposed(&there),
        back(&transposed(&there)),
    ] {
        let loops = [(chain, vec![])];
        let read = on.read([0.0; 2], &loops, witness(), Interval::from_f64);
        // Its pieces may run out, their coordinates coarser than ε.
        assert!(
            matches!(read, Err(SideUnread::NotFound(_) | SideUnread::RanOut(_))),
            "{read:?}"
        );
    }
}

/// **A weight not shown positive reads no side**, inside a piece or at an
/// end: the control box holds the piece only where every weight is
/// positive.
#[test]
fn a_weight_not_shown_positive_is_unread() {
    let sheet = plane(-6.0, 6.0);
    let on = On::open(&sheet);
    for w in [0.0, -1.0] {
        let inside = curve(&[([0.0, 0.0], 1.0), ([0.5, 4.0], w), ([1.0, 0.0], 1.0)]);
        let chain = vec![inside, seg([1.0, 0.0], [0.0, 0.0])];
        assert_eq!(on.side(&[chain], witness()), Err(SideUnread::NoBox), "{w}");
    }
    let mut chain = polygon(&SQUARE);
    chain[0].net[1][2] = 0.0;
    assert_eq!(on.side(&[chain], witness()), Err(SideUnread::NoBox));
    assert_eq!(
        CurvedSideWhy::from(SideUnread::NoBox),
        CurvedSideWhy::Chain(SplineTrimGap::NoBox)
    );
}

/// **A loop past the end of a channel that the chart is open in** has no
/// sheet to be measured on there, and reads no side.
#[test]
fn a_loop_past_an_open_channels_end_reads_no_side() {
    let sheet = plane(0.0, 1.0);
    let chain = polygon(&[[-0.5, 0.5], [1.0, 0.0], [1.0, 1.0]]);
    not_found(On::open(&sheet).side(&[chain], witness()));
}

// ---- Faces of bodies ----

/// The dome over the unit square (a bump of `0.4` at its middle) in
/// `cells` quadratic cells each way, its knots over `u` and `v`, each end
/// knot the stated number.
fn dome(cells: u32, u: P, v: P) -> NurbsSurface<f64> {
    let n = 2 * cells + 1;
    let at = |i: u32| f64::from(i) / f64::from(n - 1);
    let grid: Vec<Vec<_>> = (0..n)
        .map(|i| {
            let x = at(i);
            let row = |j| {
                let y = at(j);
                [x, y, 1.0 + 6.4 * x * (1.0 - x) * y * (1.0 - y)]
            };
            (0..n).map(row).collect()
        })
        .collect();
    let breaks = |[from, to]: P| -> Vec<f64> {
        let mut k: Vec<_> = (0..=cells)
            .map(|i| from + (to - from) * f64::from(i) / f64::from(cells))
            .collect();
        k[cells as usize] = to;
        k
    };
    surface((&breaks(u), 2), (&breaks(v), 2), &grid)
}

/// Whether tier 3 names `face`'s sense as inverted once its bit is flipped,
/// and not before.
fn its_flip_is_named(body: &Body<f64>, face: FaceKey) -> bool {
    let tol = Tol::witness();
    let named = |b: &Body<f64>| {
        let errors = crate::validate_geometric(b, tol).err();
        errors
            .into_iter()
            .flatten()
            .any(|e| matches!(e, ValidationError::CurvedSenseInverted { face: f } if f == face))
    };
    !named(body) && named(&body.flipped_face_sense_for_tests(face, tol).unwrap())
}

/// Two-decimal domains in `[−10, 10]`, seeded.
fn two_decimal_domains(count: usize) -> Vec<P> {
    let mut rng = test_utils::fuzz::start("spline-side-domains");
    let mut out = Vec::new();
    while out.len() < count {
        let (a, b) = (rng.below(2001), rng.below(2001));
        if a != b {
            let at = |k: usize| (k as f64 - 1000.0) / 100.0;
            out.push([at(a.min(b)), at(a.max(b))]);
        }
    }
    out
}

/// **A body's face reads its side whatever its chart's knots**, and its
/// flipped bit is named: the domed cube's top in one to twelve cells, on
/// domains off zero, ending near it, far from it on one side, and seeded.
///
/// The loop is held about the domain's start, where the far side's held
/// coordinate is a rounding off the domain's end.
///
/// *Breaks if* the convention is turned round.
#[test]
fn a_bodys_face_reads_its_side_whatever_its_charts_knots() {
    let unit = [0.0, 1.0];
    let mut charts: Vec<_> = [1, 8, 9, 12].map(|n| (n, unit, unit)).to_vec();
    for d in [
        [0.1, 0.7],
        [0.3, 1.3],
        [1.52, 9.3],
        [-2.45, -0.63],
        [-1.83, 1.32],
        [-0.63, 0.0],
        [0.37, 10_000.13],
        [-100_000.3, 0.73],
    ] {
        charts.extend([(1, d, unit), (1, unit, d), (1, d, d)]);
    }
    charts.push((1, [-0.32, 7.28], [-1.83, 0.999_999_999_999_999_8]));
    let seeded = two_decimal_domains(test_utils::fuzz::scaled(40) * 2);
    charts.extend(
        seeded
            .chunks(2)
            .enumerate()
            .map(|(i, d)| (if i % 2 == 0 { 1 } else { 2 }, d[0], d[1])),
    );
    let missed: Vec<_> = charts
        .into_iter()
        .filter(|&(cells, u, v)| {
            let (body, top) = crate::test_support_fixtures::cube_topped_by(dome(cells, u, v));
            chart_side(&body, top, witness()) != Ok(Sign::Positive)
                || !its_flip_is_named(&body, top)
        })
        .collect();
    assert_eq!(missed, [], "{}", test_utils::fuzz::replay());
}

/// **A chart unit is not a metre**: the domed cube's top is half a metre
/// deep whatever its chart's unit, so it is read at an ε of `0.4` and not
/// at `0.52`.
///
/// *Breaks if* a distance is taken in the chart.
#[test]
fn a_face_is_held_against_the_band_in_metres() {
    for span in [4.0, 1.0, 0.25] {
        let (body, top) =
            crate::test_support_fixtures::cube_topped_by(dome(1, [0.0, span], [0.0, 1.0]));
        assert_eq!(
            chart_side(&body, top, band(0.4)),
            Ok(Sign::Positive),
            "{span}"
        );
        let past = chart_side(&body, top, band(0.52));
        assert!(
            matches!(
                past,
                Err(ChartSideUnread::Refused(CurvedSideWhy::NotFound(_)))
            ),
            "{span}: {past:?}"
        );
    }
}

/// **A loop held about its chart's start reads its side on a domain short
/// and far from zero**, that no fixture mints a body on.
#[test]
fn a_held_loop_reads_its_side_on_short_far_domains() {
    for u in [
        [1e6, 1e6 + 1e-3],
        [-1e6 - 1e-3, -1e6],
        [3.3e7, 3.3e7 + 0.01],
    ] {
        for v in [u, [-9_100.0, 0.07], [0.0, 1.0]] {
            let sheet = dome(1, u, v);
            let (a, b) = (u[1] - u[0], v[1] - v[0]);
            let chain = polygon(&[[0.0, 0.0], [a, 0.0], [a, b], [0.0, b]]);
            for (chain, want) in [
                (chain.clone(), Sign::Positive),
                (back(&chain), Sign::Negative),
            ] {
                let read =
                    On::open(&sheet).read([u[0], v[0]], &[(chain, vec![])], witness(), |x| x);
                assert_eq!(read, Ok(want), "{u:?} x {v:?}");
            }
        }
    }
}

/// **A straight far side written as a rational piece reads**, though its
/// middle node out of homogeneous form ends an ulp past the domain.
#[test]
fn a_rational_piece_along_the_far_side_reads_its_side() {
    let mut rng = test_utils::fuzz::start("spline-side-rational-far-sides");
    for d in two_decimal_domains(test_utils::fuzz::scaled(60)) {
        let sheet = dome(1, d, d);
        let (a, w) = (d[1] - d[0], rng.range(0.3, 3.0));
        let mut chain = polygon(&[[0.0, 0.0], [a, 0.0], [a, a], [0.0, a]]);
        chain[1] = curve(&[([a, 0.0], 1.0), ([a, a / 2.0], w), ([a, a], 1.0)]);
        let read = On::open(&sheet).read([d[0]; 2], &[(chain, vec![])], witness(), |x| x);
        assert_eq!(
            read,
            Ok(Sign::Positive),
            "{d:?}, weight {w}, {}",
            test_utils::fuzz::replay()
        );
    }
}

// ---- Collapsed sides, creases and folds ----

/// A cone or tent: `v = 0` the apex, `v = 1` the rim, in degree `p` along it.
fn to_an_apex(apex: [f64; 3], rim: &[[f64; 3]], p: usize) -> NurbsSurface<f64> {
    let cells = (rim.len() - 1) / p;
    let breaks: Vec<f64> = (0..=cells).map(|i| i as f64 / cells as f64).collect();
    let grid: Vec<_> = rim.iter().map(|&r| vec![apex, r]).collect();
    surface((&breaks, p), (&[0.0, 1.0], 1), &grid)
}

/// **A wall with a collapsed side reads its side**, over its whole chart:
/// a triangle patch, a lune with two collapsed sides, a cone over a rim
/// that turns sharply, a tent whose crease runs into its apex, and a patch
/// whose element vanishes at one corner.
///
/// *Breaks if* the convention is turned round.
#[test]
fn a_wall_with_a_collapsed_side_reads_its_side() {
    let unit: (&[f64], usize) = (&[0.0, 1.0], 2);
    let o = [0.0; 3];
    let triangle = [
        vec![o; 3],
        vec![[0.5, -0.25, 0.3], [0.5, 0.0, 0.5], [0.5, 0.25, 0.3]],
        vec![[1.0, -0.5, 0.0], [1.0, 0.0, 0.2], [1.0, 0.5, 0.0]],
    ];
    let lune = [
        vec![o; 3],
        vec![[0.5, -0.6, 0.0], [0.5, 0.0, 0.7], [0.5, 0.6, 0.0]],
        vec![[1.0, 0.0, 0.0]; 3],
    ];
    let corner = [
        vec![o, [0.3, 0.0, 0.0], [0.6, 1.0, 0.0]],
        vec![[0.5, 0.0, 0.0], [0.8, 0.5, 0.0], [1.0, 1.0, 0.0]],
        vec![[1.0, 0.0, 0.0], [1.3, 0.5, 0.0], [1.5, 1.0, 0.0]],
    ];
    let sharp = [[1.0, 0.0, 0.0], [0.0, 20.0, 0.0], [-1.0, 0.0, 0.0]];
    let tent = [[0.5, -0.2, 0.0], [1.0, 0.0, 0.0], [0.5, 0.2, 0.0]];
    for (name, sheet) in [
        ("triangle", surface(unit, unit, &triangle)),
        ("lune", surface(unit, unit, &lune)),
        ("corner", surface(unit, unit, &corner)),
        ("sharp rim", to_an_apex([0.0, 0.0, 10.0], &sharp, 2)),
        ("tent", to_an_apex([0.0, 0.0, 1.0], &tent, 1)),
    ] {
        let read = On::open(&sheet).side(&[polygon(&SQUARE)], witness());
        assert_eq!(read, Ok(Sign::Positive), "{name}");
    }
}

/// **A loop across a fold reads the way it runs in the chart**, whichever
/// side of the fold its point is on: the chart is right-handed about its
/// own normal on both. That a face folds is not a question of its side
/// ([`a_folded_face_reads_its_loop_and_is_refused_as_meeting_itself`]).
#[test]
fn a_loop_across_a_fold_reads_the_way_it_runs_in_the_chart() {
    let bow = [
        vec![[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
        vec![[1.0, 1.0, 0.0], [1.0, 0.0, 0.0]],
    ];
    let turned = [0.0, 0.25, 0.5, 0.95, 0.9].map(|x| vec![[x, 0.0, 0.0], [x, 1.0, 0.0]]);
    for sheet in [
        surface((&[0.0, 1.0], 1), (&[0.0, 1.0], 1), &bow),
        surface((&[0.0, 0.5, 1.0], 2), (&[0.0, 1.0], 1), &turned),
    ] {
        let read = On::open(&sheet).side(&[polygon(&SQUARE)], witness());
        assert_eq!(read, Ok(Sign::Positive));
    }
}

/// The unit square at height one on a bicubic net, straight along its
/// sides, whose inside is folded back over itself in `x` and bulges by
/// `up`.
fn folded(up: f64) -> NurbsSurface<f64> {
    let at = |i: u32| f64::from(i) / 3.0;
    let grid: Vec<Vec<_>> = (0..4)
        .map(|i| {
            let row = |j| match (i, j) {
                (1, 1 | 2) => [2.0, at(j), 1.0 + up],
                (2, 1 | 2) => [-1.0, at(j), 1.0 + up],
                _ => [at(i), at(j), 1.0],
            };
            (0..4).map(row).collect()
        })
        .collect();
    surface((&[0.0, 1.0], 3), (&[0.0, 1.0], 3), &grid)
}

/// **A body's face whose chart folds over itself reads the way its loop
/// runs, and it is the injectivity verdict that refuses it**
/// ([`crate::clearance::embedded`], which walks a spline face's cells
/// against each other), flat or bulging. Tier 3 asks no such question
/// (`work/embedgate/the-at-rest-gate-certifies-embedding.md`).
#[test]
fn a_folded_face_reads_its_loop_and_is_refused_as_meeting_itself() {
    use crate::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, embedded};
    for up in [0.0, 0.5] {
        let sheet = folded(up);
        let turn = |u: f64| {
            let j = sheet.ders(u, 0.5);
            j.du.cross(j.dv).z
        };
        assert!(turn(0.02) * turn(0.5) < 0.0, "the chart folds");
        let (body, top) = crate::test_support_fixtures::cube_topped_by(sheet);
        assert_eq!(chart_side(&body, top, witness()), Ok(Sign::Positive));
        let body = crate::geometric(&body, Tol::witness()).unwrap();
        let budgets = Budgets {
            max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: 1 << 16,
        };
        let verdict = embedded(&body, vec![top], witness(), budgets).verdict;
        assert!(
            matches!(verdict, Embedding::Crosses(_)),
            "{up}: {verdict:?}"
        );
    }
}

/// A body of two faces on a twisted chart, either side of a loop that
/// crosses itself.
fn crossing_walk() -> Body<f64> {
    let twisted = surface(
        (&[0.0, 2.0], 1),
        (&[0.0, 2.0], 1),
        &[
            vec![[0.0, 0.0, 1.0], [0.0, 2.0, 1.0]],
            vec![[2.0, 0.0, 1.0], [2.0, 2.0, 1.6]],
        ],
    );
    let walk = [
        (0.7, 0.6),
        (0.7, 1.1),
        (1.2, 1.1),
        (1.2, 0.8),
        (0.5, 0.8),
        (0.5, 0.6),
    ];
    crate::spline_region::rows::sheet(&twisted, &walk).0
}

/// **A body's face whose one loop crosses itself reads no side**, the face
/// either side of it (`work/restfront/no-check-reads-whether-a-spline-faces-loop-crosses-itself.md`):
/// the walk of that row's block.
#[test]
fn a_bodys_loop_that_crosses_itself_reads_no_side() {
    let body = crossing_walk();
    for face in body.faces().map(|(f, _)| f).collect::<Vec<_>>() {
        assert_eq!(
            chart_side(&body, face, witness()),
            Err(ChartSideUnread::Refused(CurvedSideWhy::NoOneRegion))
        );
    }
}

// ---- Closed channels ----

fn ring(sides: usize) -> Vec<P> {
    (0..=sides)
        .map(|i| {
            let a = core::f64::consts::TAU * (i % sides) as f64 / sides as f64;
            [a.cos(), a.sin()]
        })
        .collect()
}

/// A decagonal pyramid of height one (or a prism) closed along `u` from
/// `u0` with period `p`, its `v = 0` side the apex.
fn round_the_axis(u0: f64, p: f64, pyramid: bool) -> NurbsSurface<f64> {
    let breaks: Vec<_> = (0..=10).map(|i| u0 + p * f64::from(i) / 10.0).collect();
    let foot = if pyramid { 0.0 } else { 1.0 };
    let grid: Vec<_> = ring(10)
        .iter()
        .map(|&[x, y]| vec![[foot * x, foot * y, 1.0], [x, y, 0.0]])
        .collect();
    surface((&breaks, 1), (&[0.0, 1.0], 1), &grid)
}

/// The sheet with its channels swapped.
fn swapped(s: &NurbsSurface<f64>) -> NurbsSurface<f64> {
    let (n, m) = s.control_counts();
    let control = (0..m)
        .flat_map(|j| (0..n).map(move |i| (i, j)))
        .map(|(i, j)| s.control()[i * m + j])
        .collect();
    let of =
        |k: &geom_core::spline::Knots<f64>, p| KnotVector::clamped(k.values().to_vec(), p).unwrap();
    NurbsSurface::new(
        of(s.knot_values_v(), 1),
        of(s.knot_values_u(), 1),
        control,
        vec![1.0; n * m],
    )
    .unwrap()
}

/// **A loop past a closed channel's seam reads its side**, on the prism
/// over `u` in `[0.5, 1.3]`.
///
/// *Breaks if* a place past the seam is off the chart.
#[test]
fn a_loop_past_a_closed_channels_seam_reads_its_side() {
    let sheet = round_the_axis(0.0, 1.0, false);
    let on = On {
        periods: [Some(1.0), None],
        ..On::open(&sheet)
    };
    let chain = polygon(&[[0.5, 0.0], [1.3, 0.0], [1.3, 1.0], [0.5, 1.0]]);
    assert_eq!(
        on.side(core::slice::from_ref(&chain), band(0.4)),
        Ok(Sign::Positive)
    );
    not_found(on.side(&[chain], band(0.6)));
}

/// **Two loops that wind a closed channel read the band between them**,
/// wherever each starts on the period, beside an apex, dipping to it, and
/// along either channel; a loop that closes in the band is a hole of it.
///
/// *Breaks if* the ray runs along the channel that is wound, a copy of the
/// point a period on is not counted, or the signs of the two channels are
/// not told apart.
#[test]
fn loops_that_wind_a_closed_channel_read_the_band_between_them() {
    for (u0, p) in [(0.0, 1.0), (3.0, 2.5), (-7.1, 0.37), (1.0e6, 1.0)] {
        let at = |t: f64, v: f64| [u0 + p * t, v];
        let hole = polygon(&[at(0.42, 0.5), at(0.42, 0.7), at(0.58, 0.7), at(0.58, 0.5)]);
        let floor = |v: f64| vec![seg(at(0.3, v), at(1.3, v))];
        let roof = |v: f64, from: f64| vec![seg(at(from, v), at(from - 1.0, v))];
        let dips = vec![
            curve(&[
                (at(0.0, 0.15), 1.0),
                (at(0.25, -0.11), 1.0),
                (at(0.5, 0.15), 1.0),
            ]),
            seg(at(0.5, 0.15), at(0.7, 0.0)),
            seg(at(0.7, 0.0), at(1.0, 0.15)),
        ];
        let sheet = round_the_axis(u0, p, true);
        let other = swapped(&sheet);
        for (k, loops) in [
            vec![floor(0.0), roof(1.0, 1.0)],
            vec![floor(0.0), roof(0.6, 2.0)],
            vec![floor(0.0), roof(0.05, 0.7)],
            vec![dips, roof(0.9, 0.7)],
            vec![floor(0.1), roof(0.9, 0.7), hole],
        ]
        .into_iter()
        .enumerate()
        {
            let on = On {
                chart: &sheet,
                periods: [Some(p), None],
                wound: Some(Channel::U),
                cuts: super::PIECES,
            };
            assert_eq!(
                on.side(&loops, witness()),
                Ok(Sign::Positive),
                "{k} on {u0}, {p}"
            );
            let on = On {
                chart: &other,
                periods: [None, Some(p)],
                wound: Some(Channel::V),
                cuts: super::PIECES,
            };
            let mirrored: Vec<_> = loops.iter().map(|l| transposed(l)).collect();
            assert_eq!(
                on.side(&mirrored, witness()),
                Ok(Sign::Negative),
                "{k} on {u0}, {p}"
            );
        }
    }
}

/// **A band that winds a closed channel is read from just over 2ε wide**,
/// as a strip is.
///
/// *Breaks if* wound loops are held clear of the point by less than ε.
#[test]
fn a_wound_band_over_two_eps_wide_is_read() {
    let sheet = round_the_axis(0.0, 1.0, false);
    let on = On {
        chart: &sheet,
        periods: [Some(1.0), None],
        wound: Some(Channel::U),
        cuts: super::PIECES,
    };
    let around = |w: f64| {
        vec![
            vec![seg([0.3, 0.5], [1.3, 0.5])],
            vec![seg([1.0, 0.5 + w], [0.0, 0.5 + w])],
        ]
    };
    assert_eq!(on.side(&around(2.5 * eps()), witness()), Ok(Sign::Positive));
    not_found(on.side(&around(1.5 * eps()), witness()));
}

/// **A chart of no area reads no side**: one that is a point, and one that
/// is a line.
#[test]
fn a_chart_of_no_area_reads_no_side() {
    for x in [0.0, 1.0] {
        let grid = [vec![[0.0; 3]; 2], vec![[x, 0.0, 0.0]; 2]];
        let flat = surface((&[0.0, 1.0], 1), (&[0.0, 1.0], 1), &grid);
        not_found(On::open(&flat).side(&[polygon(&SQUARE)], witness()));
    }
}

/// **Which loops are read together**, as a table of windings: loops that
/// all close are read round a point; loops winding one channel by windings
/// that sum to zero are read across it, on a chart open that way; on one
/// closed that way as well they encode no side; and windings that do not
/// sum to zero, or that wind both channels, bound nothing.
#[test]
fn the_windings_that_are_read() {
    use Channel::{U, V};
    let d = |u, v| crate::joint::Deck { u, v, twin: false };
    let open = [false, false];
    let none = Err(ChartSideUnread::of_chain(SplineTrimGap::NoClosedLift));
    let either = Err(ChartSideUnread::Unencoded);
    for (decks, closed, want) in [
        (vec![d(0, 0), d(0, 0)], [true, true], Ok(None)),
        (vec![d(1, 0), d(-1, 0)], open, Ok(Some(U))),
        (vec![d(1, 0), d(0, 0), d(-1, 0)], [true, false], Ok(Some(U))),
        (vec![d(0, -1), d(0, 1)], [false, true], Ok(Some(V))),
        (vec![d(1, 0), d(-1, 0)], [true, true], either),
        (vec![d(0, 1), d(0, -1)], [true, true], either),
        (vec![d(1, 0)], open, none),
        (vec![d(1, 0)], [true, true], none),
        (vec![d(1, 0), d(1, 0)], open, none),
        (vec![d(1, 1), d(-1, -1)], open, none),
        (vec![d(1, 0), d(-1, 0), d(0, 1), d(0, -1)], open, none),
        (vec![d(0, 1), d(0, 1)], [false, true], none),
        (vec![d(1, 0), d(-1, 0), d(0, 1)], [true, true], none),
    ] {
        assert_eq!(
            super::super::strip_channel(&decks, closed),
            want,
            "{decks:?} on a chart closed {closed:?}"
        );
    }
}

/// **A body's face across a closed chart's seam reads its side through
/// [`chart_side`]**, where the period and the start are the chart's own.
#[test]
fn a_bodys_face_across_a_closed_charts_seam_reads_its_side() {
    let sheet = round_the_axis(0.0, 1.0, false);
    // A corner at every knot: each side stays where the chart is affine.
    let along: Vec<f64> = (5..=13).map(|i| f64::from(i) / 10.0).collect();
    let mut uv: Vec<_> = along.iter().map(|&u| (u, 0.2)).collect();
    uv.extend(along.iter().rev().map(|&u| (u, 0.8)));
    let (body, face) = crate::spline_region::rows::sheet(&sheet, &uv);
    // `sheet` hands out the face on the polygon's right.
    assert_eq!(chart_side(&body, face, witness()), Ok(Sign::Negative));
}

// ---- Thin faces ----

/// `(x(u), v, k·x²)`: `x` with a metric that varies `1/a` fold along the
/// sheet, which curves with radius `1/2k` at `x = 0`.
struct Bent {
    a: f64,
    k: f64,
    sheet: NurbsSurface<f64>,
}

impl Bent {
    /// Flat, or curved, over `[0, size]` by `[0, size]`.
    fn new(a: f64, k: f64, size: f64) -> Self {
        // `x = s·(a·u + (1 − a)·u²)`, and `z = k·x²`, a quartic in `u`.
        let (p, q) = (size * a, size * (1.0 - a));
        let power = [
            [0.0, p, q, 0.0, 0.0],
            [0.0, 0.0, k * p * p, 2.0 * k * p * q, k * q * q],
        ];
        let choose = [
            [1.0, 0.0, 0.0, 0.0, 0.0],
            [1.0, 0.25, 0.0, 0.0, 0.0],
            [1.0, 0.5, 1.0 / 6.0, 0.0, 0.0],
            [1.0, 0.75, 0.5, 0.25, 0.0],
            [1.0, 1.0, 1.0, 1.0, 1.0],
        ];
        let net = |i: usize, c: usize| (0..5).map(|j| choose[i][j] * power[c][j]).sum::<f64>();
        let grid: Vec<_> = (0..5)
            .map(|i| [0.0, size].map(|y| [net(i, 0), y, net(i, 1)]).to_vec())
            .collect();
        Bent {
            a,
            k,
            sheet: surface((&[0.0, 1.0], 4), (&[0.0, size], 1), &grid),
        }
    }

    fn size(&self) -> f64 {
        self.sheet.knot_values_v().domain().1
    }

    /// The `u` that stands at `x`.
    fn at(&self, x: f64) -> f64 {
        let (a, x) = (self.a, x / self.size());
        2.0 * x / (a + (a * a + 4.0 * (1.0 - a) * x).sqrt())
    }

    /// The foot on the sheet of `p`, a point near it: its `x` and `y`.
    fn foot(&self, p: Point3<f64>) -> P {
        let (k, mut x) = (self.k, p.x);
        for _ in 0..20 {
            let up = k * x * x - p.z;
            let slope = 2.0 * k * x;
            x -= (x - p.x + up * slope) / (1.0 + slope * slope + 2.0 * k * up);
        }
        [x, p.y]
    }

    /// The face whose corners stand over the points `p`, each edge over the
    /// segment between two, `off` its height off the sheet.
    ///
    /// An edge and its image are both run at an even rate in `u`, in which the
    /// sheet's `x` is a quadratic. So the image is one too, and not a fit of
    /// one: it stands under the edge at every parameter, to a rounding, as
    /// [`super`]'s docs ask of an image that the winding is counted on.
    fn face(&self, p: &[P], off: f64) -> (Vec<Piece<f64>>, Vec<Row<f64>>) {
        let (mut pieces, mut rows) = (Vec::new(), Vec::new());
        let (k, bend) = (self.k, 1.0 - self.a);
        for i in 0..p.len() {
            let (a, b) = (p[i], p[(i + 1) % p.len()]);
            let (ua, ub) = (self.at(a[0]), self.at(b[0]));
            // How far along the segment the middle control point stands.
            let share = 0.5 * (self.a + 2.0 * bend * ua) / (self.a + bend * (ua + ub));
            let [x, y] = [0, 1].map(|c| [a[c], a[c] + share * (b[c] - a[c]), b[c]]);
            let image = curve(&[
                ([ua, y[0]], 1.0),
                ([0.5 * (ua + ub), y[1]], 1.0),
                ([ub, y[2]], 1.0),
            ]);
            let (l, r) = image.halves();
            let quarters = [l.halves(), r.halves()].map(|(a, b)| [a, b]).concat();
            // The carrier's quartic, `k·x²` its height. The sheet's normal
            // turns with `x`; `off` stands along it at the segment's middle.
            let raised = |[p, q, r]: [f64; 3]| {
                let middle = (p + 4.0 * q + r) / 6.0;
                [p, 0.5 * (p + q), middle, 0.5 * (q + r), r]
            };
            let z = [
                x[0] * x[0],
                x[0] * x[1],
                (x[0] * x[2] + 2.0 * x[1] * x[1]) / 3.0,
                x[1] * x[2],
                x[2] * x[2],
            ];
            let slope = k * (a[0] + b[0]);
            let l = (1.0 + slope * slope).sqrt();
            let (x, y) = (raised(x), raised(y));
            let net: Vec<_> = (0..5)
                .map(|j| Point3::new(x[j] - off * slope / l, y[j], k * z[j] + off / l))
                .collect();
            let ends = [net[0], net[4]];
            let up = Vec3::new(-slope / l, 0.0, 1.0 / l) * off;
            // Some tens of roundings of a coordinate: no fit is made.
            let rounded = 64.0 * f64::EPSILON * self.size();
            let carrier = NurbsCurve3::new(knots(&[0.0, 1.0], 4), net, vec![1.0; 5]).unwrap();
            for (j, t) in (0..4).flat_map(|j| [0.0, 0.3, 0.8].map(|t| (j, t))) {
                let ([u, v], _) = super::bezier(&quarters[j].net, t);
                let under = self.sheet.ders(u, v).point;
                let over = carrier.eval((j as f64 + t) / 4.0);
                let apart = (over - under - up).norm();
                assert!(apart <= rounded, "{apart} off its image, over {rounded}");
            }
            let first = pieces.len();
            pieces.extend(quarters);
            rows.push(Row {
                pieces: first..pieces.len(),
                edge: Edge {
                    carrier: Curve3::Nurbs(std::sync::Arc::new(carrier)),
                    span: (0.0, 1.0),
                    ends,
                },
                forward: true,
            });
        }
        (pieces, rows)
    }

    /// The side the face reads at both scalars, run either way.
    fn read(&self, p: &[P], off: f64) -> Result<Sign, SideUnread> {
        let on = On::open(&self.sheet);
        let read = on.read([0.0; 2], &[self.face(p, off)], witness(), |x| x);
        let turned: Vec<P> = p.iter().rev().copied().collect();
        let other = on.read([0.0; 2], &[self.face(&turned, off)], witness(), |x| x);
        let held = on.read(
            [0.0; 2],
            &[self.face(p, off)],
            witness(),
            Interval::from_f64,
        );
        assert_eq!(read.ok(), other.ok().map(Sign::flip), "run the other way");
        assert_eq!(read.ok(), held.ok(), "at an enclosure");
        read
    }
}

/// `local` turned by `angle` and set down at `at`.
fn placed(local: &[P], at: P, angle: f64) -> Vec<P> {
    let (s, c) = angle.sin_cos();
    local
        .iter()
        .map(|q| [at[0] + c * q[0] - s * q[1], at[1] + s * q[0] + c * q[1]])
        .collect()
}

fn strip(long: f64, w: f64) -> Vec<P> {
    vec![[0.0, 0.0], [long, 0.0], [long, w], [0.0, w]]
}

/// Strips of 1.5, 2.5, 5 and 9ε wide and a wedge that is wide at one end
/// alone, slanted and not, on the sheet of metric `a`.
fn strips_on_a_metric_of(a: f64) {
    let e = eps();
    let long = 0.2;
    let sheet = Bent::new(a, 0.0, 1.0);
    for (at, angle) in [([0.05, 0.1], 0.0), ([0.6, 0.3], 0.7), ([0.3, 0.1], 1.5)] {
        for w in [2.5, 5.0, 9.0] {
            let face = placed(&strip(long, w * e), at, angle);
            let read = sheet.read(&face, 0.0);
            assert_eq!(read, Ok(Sign::Positive), "{w} at {at:?}, {angle}");
        }
        let narrow = placed(&strip(long, 1.5 * e), at, angle);
        not_found(sheet.read(&narrow, 0.0));
        let wedge = placed(&[[0.0, 0.0], [long, 0.0], [long, 9.0 * e]], at, angle);
        assert_eq!(sheet.read(&wedge, 0.0), Ok(Sign::Positive), "wedge");
    }
}

/// **A strip is read from just over 2ε wide**: 2.5, 5 and 9ε are and 1.5ε
/// is not, at both scalars and either way round; and so is a wedge that is
/// wide at one end alone.
///
/// *Breaks if* the clearance is held against more than ε, or less.
#[test]
fn a_strip_over_two_eps_wide_is_read() {
    strips_on_a_metric_of(1.0);
}

/// [`a_strip_over_two_eps_wide_is_read`], on a sheet whose metric varies a
/// hundredfold along the strip.
///
/// *Breaks if* a distance is taken in the chart.
#[test]
fn a_strip_over_two_eps_wide_is_read_on_any_metric() {
    strips_on_a_metric_of(0.01);
}

/// **An edge that stands off the sheet is measured along it**: a fit's
/// strip 2.5ε wide, every edge ε off the sheet to one side, reads, and one
/// 1.5ε wide does not, though its edges stand `1.25ε` from the point
/// between them.
///
/// *Breaks if* a point is taken as clear by its plain distance.
#[test]
fn an_edge_off_the_sheet_is_measured_along_it() {
    let e = eps();
    let sheet = Bent::new(1.0, 0.0, 1.0);
    for off in [e, -e] {
        let face = placed(&strip(0.2, 2.5 * e), [0.3, 0.3], 0.4);
        assert_eq!(sheet.read(&face, off), Ok(Sign::Positive));
        let face = placed(&strip(0.2, 1.5 * e), [0.3, 0.3], 0.4);
        not_found(sheet.read(&face, off));
    }
}

/// **A sheet that curves in space is read as a flat one is**, down to a
/// radius of some tens of ε, along the way it curves and across it.
#[test]
fn a_sheet_that_curves_is_read() {
    let e = eps();
    for radius in [40.0 * e, 1000.0 * e, 0.1] {
        // A quarter of a radius across, so the sheet leans by a quarter.
        let size = radius.min(1.0);
        let sheet = Bent::new(1.0, 0.5 / radius, size);
        for long in [true, false] {
            let (l, w) = (0.5 * size, 2.6 * e);
            let face = if long { strip(l, w) } else { strip(w, l) };
            let face = placed(&face, [0.2 * size, 0.2 * size], 0.0);
            for off in [0.0, 0.9 * e, -0.9 * e] {
                let read = sheet.read(&face, off);
                assert_eq!(
                    read,
                    Ok(Sign::Positive),
                    "radius {radius}, {long}, off {off}"
                );
            }
        }
    }
}

/// **A strip on a strongly curved rational sheet is read** from where its
/// widest place lets a point stand clear, 3ε across and not 1.5ε: a bicubic
/// patch whose weights run from `0.05` to `8`.
///
/// *Breaks if* a distance is taken in the chart.
#[test]
fn a_strip_on_a_curved_rational_sheet_is_read() {
    let e = eps();
    let at = |k: i32| f64::from(k) / 3.0;
    let control = (0..16)
        .map(|k| {
            let (x, y) = (at(k / 4), at(k % 4));
            Point3::new(x, y, 3.0 * ((3.0 * x).sin() * (4.0 * y).cos()))
        })
        .collect();
    let weights = (0..16)
        .map(|k| [1.0, 0.05, 8.0, 0.4][(k * 7) % 4])
        .collect();
    let unit = || knots(&[0.0, 1.0], 3);
    let sheet = NurbsSurface::new(unit(), unit(), control, weights).unwrap();
    // How far a step in `u` takes a point square to the strip.
    let (from, to) = (0.2, 0.8);
    let across = (0..=400)
        .map(|i| {
            let j = sheet.ders(0.3, from + (to - from) * f64::from(i) / 400.0);
            j.du.cross(j.dv).norm() / j.dv.norm()
        })
        .fold(0.0, f64::max);
    for (w, reads) in [(3.0, true), (1.5, false)] {
        let u = 0.3 + w * e / across;
        let chain = polygon(&[[0.3, from], [u, from], [u, to], [0.3, to]]);
        let read = On::open(&sheet).side(&[chain], witness());
        if reads {
            assert_eq!(read, Ok(Sign::Positive), "{w}");
        } else {
            not_found(read);
        }
    }
}

/// How far `q` stands from the segment `a b`.
fn from_segment(q: P, a: P, b: P) -> f64 {
    let d = [b[0] - a[0], b[1] - a[1]];
    let t = ((q[0] - a[0]) * d[0] + (q[1] - a[1]) * d[1]) / (d[0] * d[0] + d[1] * d[1]);
    let t = t.clamp(0.0, 1.0);
    (q[0] - a[0] - t * d[0]).hypot(q[1] - a[1] - t * d[1])
}

/// The widest disc inside `p`, looked for from 200 places of each edge.
fn deepest(p: &[P]) -> f64 {
    let n = p.len();
    let edge = |i: usize| (p[i], p[(i + 1) % n]);
    let mut best = 0.0_f64;
    for i in 0..n {
        let (a, b) = edge(i);
        let d = [b[0] - a[0], b[1] - a[1]];
        let l = d[0].hypot(d[1]);
        for k in 1..200 {
            let t = f64::from(k) / 200.0;
            let at = |r: f64| {
                [
                    a[0] + t * d[0] - r * d[1] / l,
                    a[1] + t * d[1] + r * d[0] / l,
                ]
            };
            let (mut lo, mut hi) = (0.0, 2.0);
            for _ in 0..60 {
                let r = 0.5 * (lo + hi);
                let clear = |j: usize| j == i || from_segment(at(r), edge(j).0, edge(j).1) >= r;
                if (0..n).all(clear) { lo = r } else { hi = r }
            }
            best = best.max(lo);
        }
    }
    best
}

/// A seeded thin face, counterclockwise: strips, wedges, bends, pockets off
/// a corridor, diamonds, stepped runs and stars, on a sheet `size` across.
fn thin_shape(rng: &mut test_utils::fuzz::Rng, family: usize, size: f64) -> Vec<P> {
    let e = eps();
    let long = 0.25 * size * 10_f64.powf(rng.range(-3.0, 0.0));
    let w = [1.5, 2.2, 2.5, 3.0, 5.0, 9.0, 12.0, 40.0][rng.below(8)] * e;
    // No wider than it is long, so that no family crosses itself.
    let w = w.min(long / 3.0);
    let local: Vec<P> = match family {
        0 => strip(long, w),
        1 => vec![[0.0, 0.0], [long, 0.0], [long, w]],
        2 => vec![
            [0.0, 0.0],
            [long, 0.0],
            [long, long],
            [long - w, long],
            [long - w, w],
            [0.0, w],
        ],
        3 => {
            let (p, at, c) = (w * 0.9, long * 0.4, 1.5 * e);
            if p <= c || c > long / 3.0 {
                strip(long, c)
            } else {
                vec![
                    [0.0, 0.0],
                    [long, 0.0],
                    [long, c],
                    [at + p, c],
                    [at + p, p],
                    [at, p],
                    [at, c],
                    [0.0, c],
                ]
            }
        }
        4 => vec![
            [0.0, 0.0],
            [long * 0.5, -w * 0.5],
            [long, 0.0],
            [long * 0.5, w * 0.5],
        ],
        5 => {
            let at = |i: u32| long * f64::from(i) / 6.0;
            let mut run: Vec<P> = (0..=6).map(|i| [at(i), 3.0 * e * rng.unit()]).collect();
            let top = (0..=6).rev();
            run.extend(top.map(|i| [at(i), 3.0 * e + w * (0.3 + rng.unit())]));
            run
        }
        _ => star(5, long * 0.4, w * 0.65)
            .iter()
            .map(|p| [p[0] + long * 0.4, p[1]])
            .collect(),
    };
    let angle = if rng.unit() < 0.3 {
        0.0
    } else {
        rng.range(0.0, 1.5)
    };
    let at = [size * rng.range(0.05, 0.65), size * rng.range(0.1, 0.7)];
    placed(&local, at, angle)
}

/// A star of `n` points about the origin.
fn star(n: u32, out: f64, waist: f64) -> Vec<P> {
    let turn = core::f64::consts::TAU / f64::from(n);
    (0..n)
        .flat_map(|i| {
            let t = f64::from(i) * turn;
            let h = t + 0.5 * turn;
            [
                [out * t.cos(), out * t.sin()],
                [waist * h.cos(), waist * h.sin()],
            ]
        })
        .collect()
}

/// **Every thin face that a point stands clear in is read, and none the
/// other way**: seeded shapes with a disc over ε in them, on an even metric
/// and on one that varies fiftyfold.
#[test]
fn seeded_thin_faces_are_read() {
    let e = eps();
    let mut rng = test_utils::fuzz::start("spline-side-thin-faces");
    let sheets = [1.0, 0.02].map(|a| Bent::new(a, 0.0, 1.0));
    let (mut read, mut missed) = (0, Vec::new());
    for case in 0..test_utils::fuzz::scaled(56) {
        let p = thin_shape(&mut rng, case % 7, 1.0);
        if p.iter().flatten().any(|&x| !(x > 0.0 && x < 1.0)) {
            continue;
        }
        let on = &sheets[case / 7 % 2];
        let depth = deepest(&p) / e;
        let got = On::open(&on.sheet).read([0.0; 2], &[on.face(&p, 0.0)], witness(), |x| x);
        match got {
            Ok(side) => {
                assert_eq!(
                    side,
                    Sign::Positive,
                    "case {case}, {}",
                    test_utils::fuzz::replay()
                );
                read += 1;
            }
            Err(_) if depth > 1.05 => missed.push((case, depth)),
            Err(why) => assert!(
                matches!(why, SideUnread::NotFound(_)),
                "case {case}: {why:?}"
            ),
        }
    }
    assert_eq!(missed, [], "{}", test_utils::fuzz::replay());
    assert!(read > 0, "a face is read");
}

/// **A face too thin for a clear point is refused, and is not read off an
/// image that has left its edge**: a strip of 0.24 m by `2·10⁻¹²`, with a
/// bump along one side as wide as it stands out, where the metric varies
/// fiftyfold. A disc in it is `0.99·1.37e-12` at the widest.
///
/// *Breaks if* [`Bent::face`] draws an image that is not under its edge: one
/// some ε off crosses the image of the other side, and the face reads
/// `Negative` or as no one region.
#[test]
fn a_strip_that_only_a_crossed_image_reads_is_refused() {
    let corners = [
        [0.131_447_022_056_329_1, 0.629_796_624_883_643_7],
        [0.324_606_674_690_240_57, 0.764_740_227_255_064_3],
        [0.324_606_674_689_063_7, 0.764_740_227_256_749],
        [0.208_710_883_110_940_5, 0.683_774_065_835_450_1],
        [0.208_710_883_110_563_88, 0.683_774_065_835_989_1],
        [0.208_710_883_108_340_18, 0.683_774_065_834_435_7],
        [0.208_710_883_108_716_8, 0.683_774_065_833_896_7],
        [0.131_447_022_055_152_2, 0.629_796_624_885_328_4],
    ];
    let sheet = Bent::new(0.02, 0.0, 1.0);
    let face = sheet.face(&corners, 0.0);
    not_found(On::open(&sheet.sheet).read([0.0; 2], &[face], band(1.37e-12), |x| x));
}

/// Corridors `1.9ε` wide from `n` ways into one spot, whose middle is the
/// one place that a point stands clear.
fn corridors(n: u32, long: f64) -> Vec<P> {
    let (e, turn) = (eps(), core::f64::consts::TAU / f64::from(n));
    let h = 0.95 * e;
    // Far enough out that two neighbouring corridors have come apart.
    let r = h / (0.5 * turn).sin();
    let from = (r * r - h * h).sqrt();
    (0..n)
        .flat_map(|i| {
            let (s, c) = (f64::from(i) * turn).sin_cos();
            let at = |x: f64, y: f64| [x * c - y * s, x * s + y * c];
            [at(long, -h), at(long, h), at(from, h)]
        })
        .collect()
}

/// **The pockets and the stars that the plane's search misses are found**:
/// corridors that meet in one spot, four to forty of them, and stars of
/// five to forty points.
#[test]
fn a_spot_that_only_corners_touch_is_found() {
    let e = eps();
    let sheet = Bent::new(1.0, 0.0, 1.0);
    let mut faces: Vec<_> = [4, 6, 12, 40].map(|n| (n, corridors(n, 0.2))).to_vec();
    faces.extend([5, 9, 40].map(|n| (n, star(n, 0.2, 3.0 * e))));
    for (k, (n, local)) in faces.into_iter().enumerate() {
        let face = placed(&local, [0.5, 0.5], 0.3);
        let read =
            On::open(&sheet.sheet).read([0.0; 2], &[sheet.face(&face, 0.0)], witness(), |x| x);
        assert_eq!(read, Ok(Sign::Positive), "{k}: {n}");
    }
}

/// **A room off a strip is found wherever it stands along it**: a square of
/// a centimetre off a strip a metre long and 1.9ε wide, each side of the
/// strip one edge, so that the room's corners are inside an edge.
///
/// *Breaks if* an edge is looked from by equal shares of it, and not from
/// its pieces.
#[test]
fn a_room_off_a_strip_is_found() {
    let sheet = plane(-6.0, 6.0);
    let (w, room, n) = (1.9 * eps(), 0.01, 100);
    let missed: Vec<_> = (3..98)
        .filter(|&at| {
            let c = f64::from(at) / f64::from(n);
            let (l, r) = (c - room / 2.0, c + room / 2.0);
            let top: Vec<P> = (0..=n)
                .rev()
                .flat_map(|i| {
                    if i == at {
                        vec![[r, w], [r, room], [l, room], [l, w]]
                    } else {
                        vec![[f64::from(i) / f64::from(n), w]]
                    }
                })
                .collect();
            let mut pieces = Vec::new();
            let rows = [
                vec![[0.0, 0.0], [1.0, 0.0]],
                vec![[1.0, 0.0], [1.0, w]],
                top,
                vec![[0.0, w], [0.0, 0.0]],
            ]
            .map(|p| polyline(&p, &mut pieces))
            .to_vec();
            let read = On::open(&sheet).read([0.0; 2], &[(pieces, rows)], witness(), |x| x);
            assert_ne!(read, Ok(Sign::Negative), "{at}");
            read.is_err()
        })
        .collect();
    assert_eq!(missed, [], "of 95");
}

/// **An edge of many pieces crowds out no other**: a pocket 2.25ε square off
/// a corridor 1.5ε wide, whose floor is one edge of 2,000 pieces. The disc
/// that fits the pocket touches the middle of its roof, an edge of one.
///
/// *Breaks if* the pieces of every edge share one number of looks.
#[test]
fn a_pocket_is_found_beside_an_edge_of_many_pieces() {
    let sheet = plane(-1.0, 1.0);
    let (long, at, c, w) = (0.2, 0.08, 1.5 * eps(), 2.25 * eps());
    let floor = (0..=2000).map(|i| [long * f64::from(i) / 2000.0, 0.0]);
    let mut pieces = Vec::new();
    let mut rows = vec![polyline(&floor.collect::<Vec<P>>(), &mut pieces)];
    let round = [
        [long, 0.0],
        [long, c],
        [at + w, c],
        [at + w, w],
        [at, w],
        [at, c],
        [0.0, c],
        [0.0, 0.0],
    ];
    rows.extend(round.windows(2).map(|p| polyline(p, &mut pieces)));
    let read = On::open(&sheet).read([0.0; 2], &[(pieces, rows)], witness(), |x| x);
    assert_eq!(read, Ok(Sign::Positive));
}

/// Four corridors ([`corridors`]) whose walls are cut into `60k` to `66k`
/// edges each: `500k + 4` edges in all.
fn cut_corridors(k: u32) -> Vec<P> {
    let spot = corridors(4, 0.2);
    let cuts = [60 * k, 61 * k, 63 * k, 66 * k];
    let mut p: Vec<P> = Vec::new();
    for i in 0..12 {
        let (a, b) = (spot[i], spot[(i + 1) % 12]);
        // Of each corridor: its end, its one wall in, and the next one's out.
        let n = [1, cuts[i / 3], cuts[(i / 3 + 1) % 4]][i % 3];
        p.extend((0..n).map(|k| {
            let t = f64::from(k) / f64::from(n);
            [0, 1].map(|c| a[c] + (b[c] - a[c]) * t)
        }));
    }
    p
}

/// **The corners that one level passes over are looked from at the next**:
/// the spot where four corridors meet, whose walls are cut into 504 edges,
/// so that none of the four corners that touch it is among the first 256
/// looked from.
///
/// *Breaks if* corners are looked from at the first level alone.
#[test]
fn a_corner_that_a_level_passes_over_is_looked_from_later() {
    let sheet = plane(-1.0, 1.0);
    let mut p = cut_corridors(1);
    p.rotate_left(2);
    assert_eq!(p.len(), 504);
    let read = On::open(&sheet).read([0.0; 2], &[(polygon(&p), vec![])], witness(), |x| x);
    assert_eq!(read, Ok(Sign::Positive));
}

/// **A face reads whichever corner its loop is stated from**: a gear whose
/// teeth point inwards, so that only their tips touch the wide disc at its
/// middle, stated from a tip and from a valley.
///
/// *Breaks if* the corners looked from keep time with the teeth.
#[test]
fn a_gear_reads_whichever_corner_it_is_stated_from() {
    let sheet = plane(0.0, 2.0);
    let (teeth, pitch) = (150_u32, 1.5 * eps());
    let big = f64::from(teeth) * pitch / core::f64::consts::TAU;
    for from in [0, 1] {
        let p: Vec<P> = (from..2 * teeth + from)
            .map(|i| {
                let t = core::f64::consts::PI * f64::from(i) / f64::from(teeth);
                let r = big - if i % 2 == 0 { 0.0 } else { pitch };
                [1.0 + r * t.cos(), 1.0 + r * t.sin()]
            })
            .collect();
        let over = |q: P| Point3::new(q[0], q[1], 0.0);
        let rows = (0..p.len())
            .map(|i| Row {
                pieces: i..i + 1,
                ..straight(over(p[i]), over(p[(i + 1) % p.len()]))
            })
            .collect();
        let loops = [(polygon(&p), rows)];
        let read = On::open(&sheet).read([0.0; 2], &loops, witness(), |x| x);
        assert_eq!(read, Ok(Sign::Positive), "stated from {from}");
    }
}

/// How often `p` winds round `q`, by the angle it is seen under.
fn winds(p: &[P], q: P) -> f64 {
    let sum: f64 = (0..p.len())
        .map(|i| {
            let [a, b] = [p[i], p[(i + 1) % p.len()]].map(|x| [x[0] - q[0], x[1] - q[1]]);
            (a[0] * b[1] - a[1] * b[0]).atan2(a[0] * b[0] + a[1] * b[1])
        })
        .sum();
    (sum / core::f64::consts::TAU).round()
}

/// **The promise: no movement in space by less than ε carries a face's edge
/// over the point it is read at.** Each edge of a seeded thin face stands up
/// to ε off the sheet, flat or curved, and every point of it is moved by
/// just under ε, at random or straight at the normal line of the point,
/// the worst way there is. The feet of the moved loop still wind round the
/// point once.
///
/// *Breaks if* a point is taken as clear by less than ε, or by its plain
/// distance from an edge that stands off the sheet.
#[test]
fn no_movement_within_eps_carries_an_edge_over_the_point_read_at() {
    let e = eps();
    let mut rng = test_utils::fuzz::start("spline-side-promise");
    let sheets = [
        Bent::new(1.0, 0.0, 1.0),
        Bent::new(1.0, 5.0, 1.0),
        Bent::new(1.0, 0.5 / (200.0 * e), 200.0 * e),
    ];
    let (mut read, mut refused) = (0, 0);
    for case in 0..test_utils::fuzz::scaled(84) {
        let sheet = &sheets[case / 7 % 3];
        let size = sheet.size();
        let p = thin_shape(&mut rng, case % 7, size);
        if p.iter().flatten().any(|&x| !(x > 0.0 && x < size)) {
            continue;
        }
        let off = rng.range(-1.0, 1.0) * e;
        let face = sheet.face(&p, off);
        let got = On::open(&sheet.sheet).read_at(
            [0.0; 2],
            core::slice::from_ref(&face),
            witness(),
            |x| x,
        );
        let Ok((side, at)) = got else {
            refused += 1;
            continue;
        };
        assert_eq!(side, Sign::Positive, "case {case}");
        read += 1;
        let q = sheet.sheet.ders(at[0], at[1]);
        let normal = q.du.cross(q.dv).normalize();
        for worst in [true, false] {
            let moved: Vec<P> = face
                .1
                .iter()
                .flat_map(|row| (0..64).map(move |k| (row, f64::from(k) / 64.0)))
                .map(|(row, t)| {
                    let c = row.edge.carrier.eval(t);
                    let by = if worst {
                        let from = c - q.point;
                        normal * from.dot(normal) - from
                    } else {
                        let mut r = || rng.range(-1.0, 1.0);
                        Vec3::new(r(), r(), r())
                    };
                    sheet.foot(c + by * (0.999 * e / by.norm()))
                })
                .collect();
            assert_eq!(
                winds(&moved, [q.point.x, q.point.y]),
                1.0,
                "case {case}, {}",
                test_utils::fuzz::replay()
            );
        }
    }
    assert!(read > 0 && refused > 0, "{read} read, {refused} refused");
}

/// **A loop closed by a segment that no carrier stands for is held clear of
/// it too**: a strip whose end is only the chain's own closing reads as one
/// with four edges does, and one whose long side is does not read across it.
///
/// *Breaks if* the closing segments of a loop that has edges are not
/// measured.
#[test]
fn a_segment_that_closes_a_joint_is_held_clear() {
    let e = eps();
    let sheet = Bent::new(1.0, 0.0, 1.0);
    let on = On::open(&sheet.sheet);
    for (w, side, reads) in [
        (0.2, 3, true),
        (2.5 * e, 3, true),
        (1.5 * e, 3, false),
        (0.2, 2, true),
        (1.5 * e, 2, false),
    ] {
        let (pieces, mut rows) = sheet.face(&placed(&strip(0.2, w), [0.3, 0.3], 0.4), 0.0);
        rows.remove(side);
        let read = on.read([0.0; 2], &[(pieces, rows)], witness(), |x| x);
        assert_eq!(read.is_ok(), reads, "{w}, side {side}: {read:?}");
    }
}

/// What the certificate answers at the place `at`, given to it and not
/// found, of one loop on an open chart.
fn certified(
    chart: &NurbsSurface<f64>,
    pieces: &[Piece<f64>],
    rows: &[Row<f64>],
    at: P,
) -> Result<bool, SideUnread> {
    let sheet = opened(chart, [0.0; 2], &[Loop { pieces, rows }]);
    let mut spent = super::Counter::new(super::Allowed::fixed(super::PIECES));
    sheet.stands_clear(&sheet.spot(at), witness(), &mut spent)
}

/// `loops`, held about `start`, on a chart that is closed in neither
/// channel.
fn opened<'a, S: Decide<Value = S>>(
    chart: &'a NurbsSurface<S>,
    start: [S; 2],
    loops: &[Loop<'a, S>],
) -> Sheet<'a, S, Net<'a, S>> {
    let held = |(lo, hi): (S, S)| (super::middle(lo), super::middle(hi));
    let domain = Rect {
        u: held(chart.knot_values_u().domain()),
        v: held(chart.knot_values_v().domain()),
    };
    Sheet::of(
        Net::of(chart),
        (domain, start),
        [None; 2],
        loops,
        None,
        witness(),
    )
    .unwrap()
}

/// The one edge `carrier` over `span`, its image piece 0.
fn one_edge(carrier: Curve3<f64>, span: (f64, f64), ends: [Point3<f64>; 2]) -> Row<f64> {
    Row {
        pieces: 0..1,
        edge: Edge {
            carrier,
            span,
            ends,
        },
        forward: true,
    }
}

/// The segment `a b` in space as an edge.
fn straight(a: Point3<f64>, b: Point3<f64>) -> Row<f64> {
    let (line, length) = geom::Line::chord(a, b);
    one_edge(Curve3::Line(line), (0.0, length), [a, b])
}

/// **The certificate asks how far an edge off the sheet stands from the
/// normal line**, whatever the search said: straight over the point it is
/// not clear 2.5ε up, where a movement of each by ε can carry its foot
/// across, and is 3.5ε up; a tenth of ε beside it is not clear ε up, though
/// `1.005ε` off, and 1.1ε beside it is. So for a line, and for a curve that
/// is halved.
///
/// *Breaks if* the certificate takes the plain distance, or does not take
/// 2ε off it.
#[test]
fn the_certificate_holds_an_edge_off_the_sheet() {
    let e = eps();
    let chart = plane(-6.0, 6.0);
    for (by, up, clear) in [
        (0.0, 2.5, false),
        (0.0, 3.5, true),
        (0.1, 1.0, false),
        (0.1, 2.0, false),
        (0.9, 1.0, false),
        (1.1, 1.0, true),
    ] {
        let over = |x: f64| Point3::new(x, by * e, up * e);
        let points = [-1.0, 0.0, 1.0].map(over).to_vec();
        let bent = NurbsCurve3::new(knots(&[0.0, 1.0], 2), points, vec![1.0; 3]).unwrap();
        let bent = Curve3::Nurbs(std::sync::Arc::new(bent));
        let ends = [over(-1.0), over(1.0)];
        for row in [straight(ends[0], ends[1]), one_edge(bent, (0.0, 1.0), ends)] {
            let pieces = [seg([-1.0, by * e], [1.0, by * e])];
            let read = certified(&chart, &pieces, core::slice::from_ref(&row), [0.0; 2]);
            assert_eq!(
                read,
                Ok(clear),
                "{by} beside, {up} up, on {:?}",
                row.edge.carrier
            );
        }
    }
}

/// [`the_certificate_holds_an_edge_off_the_sheet`], of a segment that
/// closes a joint: on a sheet folded flat over itself, one straight over
/// the point on the leaf above.
///
/// *Breaks if* a closing segment's plain distance has no 2ε taken off, or
/// its distance from the normal line is not asked.
#[test]
fn the_certificate_holds_a_closing_segment_off_the_point() {
    let e = eps();
    for (by, up, clear) in [
        (0.0, 2.5, false),
        (0.0, 3.5, true),
        (0.1, 1.0, false),
        (1.1, 1.0, true),
    ] {
        let leaves: Vec<_> = [[0.0, 0.0], [1.0, 0.0], [1.0, up * e], [0.0, up * e]]
            .iter()
            .map(|&[x, z]| vec![[x, 0.0, z], [x, 1.0, z]])
            .collect();
        let chart = surface((&[0.0, 1.0, 2.0, 3.0], 1), (&[0.0, 1.0], 1), &leaves);
        let v = 0.5 + by * e;
        // An edge far off, and what closes the joint after it.
        let far = |u: f64| Point3::new(u, 0.9, 0.0);
        let pieces = [seg([0.2, 0.9], [0.3, 0.9]), seg([2.2, v], [2.8, v])];
        let read = certified(&chart, &pieces, &[straight(far(0.2), far(0.3))], [0.5; 2]);
        assert_eq!(read, Ok(clear), "{by} beside, {up} up");
    }
}

/// **On a crease a point has no one normal line**, so an edge on either side
/// of it is held to 3ε: a floor that turns up into a wall, the point on the
/// turn.
///
/// *Breaks if* the normal that the chart is evaluated to there, one side's,
/// is taken.
#[test]
fn a_point_on_a_crease_holds_an_edge_by_its_plain_distance() {
    let e = eps();
    let grid = [[-1.0, 0.0], [0.0, 0.0], [0.0, 1.0]].map(|[x, z]| vec![[x, 0.0, z], [x, 1.0, z]]);
    let chart = surface((&[0.0, 1.0, 2.0], 1), (&[0.0, 1.0], 1), &grid);
    for (d, clear) in [(2.5 * e, false), (3.5 * e, true)] {
        for (u, x, z) in [(1.0 - d, -d, 0.0), (1.0 + d, 0.0, d)] {
            let at = |y: f64| Point3::new(x, y, z);
            let pieces = [seg([u, 0.1], [u, 0.9])];
            let read = certified(&chart, &pieces, &[straight(at(0.1), at(0.9))], [1.0, 0.5]);
            assert_eq!(read, Ok(clear), "{} up the wall, {} out", z / e, -x / e);
        }
    }
}

/// **The winding is not read along a ray through the place where a loop
/// that winds the channel starts**: its start and its end are two copies of
/// one place, which a rounding may put on either side of the ray.
///
/// *Breaks if* such a ray is counted.
#[test]
fn a_ray_through_a_wound_loops_start_is_not_read() {
    let chart = round_the_axis(0.0, 1.0, false);
    let loops = [
        [seg([0.3, 0.2], [1.3, 0.2])],
        [seg([0.9, 0.8], [-0.1, 0.8])],
    ];
    let loops = loops.each_ref().map(|pieces| Loop { pieces, rows: &[] });
    let domain = Rect {
        u: (0.0, 1.0),
        v: (0.0, 1.0),
    };
    let sheet = Sheet::of(
        Net::of(&chart),
        (domain, [0.0; 2]),
        [Some(1.0), None],
        &loops,
        Some(Channel::U),
        witness(),
    )
    .unwrap();
    for (u, want) in [(0.3, None), (0.9, None), (0.31, Some(1)), (0.89, Some(1))] {
        assert_eq!(sheet.winds_round([u, 0.5]), want, "{u}");
    }
}

/// **A closing segment is measured on every stretch of the chart that it
/// may lie on**, its box moved outward by a start that is itself a bracket:
/// `[1, 2]` held about a start in `[0.1, 0.3]` is `[1.1, 2.3]`.
///
/// *Breaks if* the box is moved by the middle of the start, or by one end.
#[test]
fn a_held_box_is_moved_outward_by_a_bracketed_start() {
    let chart: NurbsSurface<Interval> = plane(0.0, 6.0).fixture_at(Interval::from_f64);
    let start = [Interval::from_bounds(0.1, 0.3), Interval::from_f64(0.0)];
    let one = Interval::from_f64(1.0);
    let pieces = [Piece::segment([one; 3], [one; 3])];
    let loops = [Loop {
        pieces: &pieces,
        rows: &[],
    }];
    let sheet = opened(&chart, start, &loops);
    let held = Rect {
        u: (1.0, 2.0),
        v: (1.0, 1.0),
    };
    let points = sheet.hull_over(held).unwrap();
    let lo = points.iter().map(|p| super::certified_lo(p.x));
    let hi = points.iter().map(|p| super::certified_hi(p.x));
    let (lo, hi) = (
        lo.fold(f64::INFINITY, f64::min),
        hi.fold(f64::NEG_INFINITY, f64::max),
    );
    assert!(
        lo <= 1.1 && lo > 1.09 && (2.3..2.31).contains(&hi),
        "{lo}, {hi}"
    );
}

/// **The certificate measures an edge where it runs**, whatever the search
/// said: a point half of ε beside a curve that stands far from the chords
/// of its halves is not clear of it, nor is one 1.5ε from where a carrier
/// ends and 0.7ε from the vertex that it ends at.
///
/// *Breaks if* a curved stretch is taken to be as long as its chord, or
/// what joins a carrier to its vertices is not measured.
#[test]
fn a_point_is_held_clear_of_the_whole_edge() {
    let e = eps();
    let chart = plane(-6.0, 6.0);
    let net = [[0.0, 0.0], [0.5, 2.0], [1.0, 0.0]];
    let over = |p: P| Point3::new(p[0], p[1], 0.0);
    let points = net.map(over).to_vec();
    let carrier = NurbsCurve3::new(knots(&[0.0, 1.0], 2), points, vec![1.0; 3]).unwrap();
    let carrier = Curve3::Nurbs(std::sync::Arc::new(carrier));
    let pieces = [curve(&net.map(|p| (p, 1.0))), seg(net[2], net[0])];
    // The curve is at (1/4, 3/4) at a quarter, and runs along (1, 2) there.
    let beside = |by: f64| {
        let l = 5.0_f64.sqrt();
        [0.25 + by * 2.0 / l, 0.75 - by / l]
    };
    for (start, at, clear) in [
        (net[0], beside(0.5 * e), false),
        (net[0], beside(1.5 * e), true),
        (net[0], [-1.5 * e, 0.0], true),
        ([-0.8 * e, 0.0], [-1.5 * e, 0.0], false),
    ] {
        let rows = [one_edge(
            carrier.clone(),
            (0.0, 1.0),
            [over(start), over(net[2])],
        )];
        let read = certified(&chart, &pieces, &rows, at);
        assert_eq!(read, Ok(clear), "{at:?} beside a vertex at {start:?}");
    }
}

/// **How far a moved point's edge stands**: a vector's
/// distance from the normal line, past the segment of it that a moved point
/// can stand on.
///
/// *Breaks if* it is the plain distance, or the segment is not 2ε long.
#[test]
fn a_moved_point_reaches_twice_eps_up_the_normal() {
    let n = Vec3::new(0.0, 0.0, 1.0);
    let at = |x, z| super::vector_stands(Vec3::new(x, 0.0, z), n, 1.0);
    assert!((at(0.5, 0.0) - 0.5).abs() < 1e-15);
    assert!(
        (at(0.1, 1.0) - 0.1).abs() < 1e-15,
        "off the sheet, beside the line"
    );
    assert!(
        (at(0.0, 5.0) - 3.0).abs() < 1e-15,
        "past what a movement reaches"
    );
}

// ---- What check 6 says ----

/// Check 6's findings on the curved faces of `body`.
pub(super) fn check_6(body: &Body<f64>) -> Vec<ValidationError> {
    let errors = crate::validate_geometric(body, Tol::witness()).err();
    errors
        .into_iter()
        .flatten()
        .filter(|e| {
            matches!(
                e,
                ValidationError::CurvedSideUnread { .. }
                    | ValidationError::CurvedSenseInverted { .. }
            )
        })
        .collect()
}

/// Whether check 6 refuses every face of `body` as unread, each for a cause
/// that `why` takes, whichever way the first face's bit says.
pub(super) fn both_faces_refuse(body: &Body<f64>, why: impl Fn(&CurvedSideWhy) -> bool) -> bool {
    let faces: Vec<_> = body.faces().map(|(f, _)| f).collect();
    let flipped = body
        .flipped_face_sense_for_tests(faces[0], Tol::witness())
        .unwrap();
    [body, &flipped].into_iter().all(|body| {
        let found = check_6(body);
        found.len() == faces.len()
            && found.iter().zip(&faces).all(|(e, f)| {
                matches!(e, ValidationError::CurvedSideUnread { face, why: read } if face == f && why(read))
            })
    })
}

/// **Check 6 refuses a spline face whose side it does not read**, whichever
/// way its bit says: a triangle 1.5ε high, and a loop that crosses itself,
/// from either side of each. One 2.5ε high is read, so the one of its two
/// faces whose bit is wrong is named, and the other passes.
///
/// *Breaks if* an unread side passes, or is refused as an inverted one.
#[test]
fn check_6_refuses_a_side_that_it_does_not_read() {
    let flat = plane(0.0, 1.0);
    // Two of its edges run into its apex along the third.
    let thin = |high: f64| {
        let turn = [(0.2, 0.2), (0.8, 0.2), (0.5, 0.2 + high * eps())];
        crate::spline_region::rows::sheet(&flat, &turn).0
    };
    assert!(both_faces_refuse(&thin(1.5), |why| matches!(
        why,
        CurvedSideWhy::NotFound(_)
    )));
    let wide = check_6(&thin(2.5));
    assert!(
        matches!(wide[..], [ValidationError::CurvedSenseInverted { .. }]),
        "{wide:?}"
    );
    assert!(both_faces_refuse(&crossing_walk(), |why| *why == CurvedSideWhy::NoOneRegion));
}

/// **What check 6 leaves to another**: an outline that is one point is tier
/// 2's, a face with no surface yet check 1's, and loops that encode no side
/// hold nothing against the bit. Every gap of a chain but a pending one
/// refuses, and says which it is.
///
/// *Breaks if* a cause passes that nothing else refuses, or a defect is told
/// as a limit.
#[test]
fn an_unread_side_refuses_unless_another_says_why() {
    use SplineTrimGap::{Moved, NoBox, NoCells, NoClosedLift, NoPieces, Pending, Periods};
    for left in [
        ChartSideUnread::NoChart,
        ChartSideUnread::NoOutline,
        ChartSideUnread::Unencoded,
        ChartSideUnread::of_chain(Pending),
    ] {
        assert_eq!(left.refused(), None, "{left:?}");
    }
    let mut said = std::collections::BTreeSet::new();
    let gaps = [NoCells, Periods, NoClosedLift, Moved, NoPieces, NoBox];
    for gap in gaps {
        let why = ChartSideUnread::of_chain(gap).refused();
        assert_eq!(why, Some(CurvedSideWhy::Chain(gap)));
        said.insert(CurvedSideWhy::Chain(gap).written(None).to_string());
    }
    assert_eq!(
        said.len(),
        gaps.len(),
        "each gap in its own words: {said:?}"
    );
    // Loops that bound no one region are the body's defect, and no limit.
    let at_rest = geom_brep::recourse::ReadAt::Run(geom_brep::recourse::Reading::AtRest);
    assert!(CurvedSideWhy::NoOneRegion.end().standing(at_rest).is_err());
    let limit = Ok(geom_core::ladder::Refusal::Limit);
    assert_eq!(CurvedSideWhy::Unlifted.end().standing(at_rest), limit);
}

/// **A reached cap is refused, and as work that ran out**: a sound face can
/// meet it, so its refusal is neither a defect of the body nor a side that no
/// version reads.
///
/// *Breaks if* a reached cap passes check 6, or is told as a defect or as a
/// form that is not read.
#[test]
fn a_reached_cap_is_refused_as_work_that_ran_out() {
    let out = geom_core::work::Allowed::fixed(super::PIECES).ran_out(super::PIECES.size());
    let why = ChartSideUnread::Refused(SideUnread::RanOut(out).into()).refused();
    assert_eq!(why, Some(CurvedSideWhy::RanOut(out)));
    let at_rest = geom_brep::recourse::ReadAt::Run(geom_brep::recourse::Reading::AtRest);
    let standing = why.unwrap().end().standing(at_rest);
    assert_eq!(standing, Ok(geom_core::ladder::Refusal::Unsettled));
}

/// **A point that the search misses is refused as not found**: the spot
/// where four corridors meet, whose walls are cut into 2,004 edges, stated
/// from a corner such that none of the four that touch it is looked from
/// (`work/scalar/the-search-for-a-spline-faces-point-is-not-proved-to-find-one.md`).
/// The face is sound, so the refusal says that no point was found and not
/// that the face is thin, and that there is no way through yet. Stated from
/// its first corner it reads its side.
///
/// *Breaks if* the search finds the point: then the row states the next
/// shape that it misses, or goes. Or if the sentence blames the face.
#[test]
fn a_spot_that_the_search_misses_is_refused_as_not_found() {
    let sheet = plane(-1.0, 1.0);
    let from = |start: usize| {
        let mut p = cut_corridors(4);
        assert_eq!(p.len(), 2_004);
        p.rotate_left(start);
        On::open(&sheet).read([0.0; 2], &[(polygon(&p), vec![])], witness(), |x| x)
    };
    assert_eq!(from(0), Ok(Sign::Positive));
    let why = from(672).map_err(CurvedSideWhy::from);
    let Err(why @ CurvedSideWhy::NotFound(_)) = why else {
        panic!("{why:?}");
    };
    let at_rest = geom_brep::recourse::ReadAt::Run(geom_brep::recourse::Reading::AtRest);
    let said = why.written(Some(at_rest)).to_string();
    assert!(
        said.contains("no point inside it is found") && said.ends_with(geom_core::NOT_YET_ENDING),
        "{said}"
    );
    assert_eq!(
        why.end().standing(at_rest),
        Ok(geom_core::ladder::Refusal::Limit)
    );
}

/// **A point of the sheet is placed by the loops round it**, wherever it is
/// read along the places given: inside a square, outside it, and unread where
/// an edge of the square stands within 3ε of it.
///
/// *Breaks if* the clearance is not asked, or is asked against 1ε alone.
#[test]
fn a_point_is_placed_by_the_loops_round_it() {
    let sheet = plane(0.0, 4.0);
    let eps = eps();
    let square = [[1.0, 1.0], [3.0, 1.0], [3.0, 3.0], [1.0, 3.0]];
    for (x, want) in [
        (2.0, Some(true)),
        (0.0, Some(false)),
        (3.5, Some(false)),
        (1.0, None),
        (1.0 + 2.5 * eps, None),
        (1.0 - 2.5 * eps, None),
        (1.0 + 4.0 * eps, Some(true)),
        (1.0 - 4.0 * eps, Some(false)),
    ] {
        for loops in [polygon(&square), back(&polygon(&square))] {
            let stated = Loop {
                pieces: &loops,
                rows: &[],
            };
            let domain = Rect {
                u: (0.0, 4.0),
                v: (0.0, 4.0),
            };
            let sheet = Sheet::of(
                Net::of(&sheet),
                (domain, [0.0; 2]),
                [None; 2],
                &[stated],
                None,
                witness(),
            )
            .unwrap();
            let point = Point3::new(x, 2.0, 0.0);
            let clear = sheet.stands_off(point, witness()).unwrap();
            let read = clear.then(|| sheet.holds_a_point([[x, 2.0]])).flatten();
            assert_eq!(read, want, "x = {x}");
        }
    }
}

/// **Loops that wind a channel once in all hold the end on their left**: about
/// the chart normal, `+v` of a turn along `+u` and `−u` of one along `+v`, and
/// the other end about the other normal. Nothing is said of loops that turn
/// twice, or not at all, or both ways, nor on a chart that is open along the
/// turn or closed across it.
#[test]
fn a_turn_holds_the_end_on_its_left() {
    use geom_brep::ChartAxis::{U, V};
    use geom_brep::ChartEnd::{High, Low};
    let d = |u, v| crate::joint::Deck { u, v, twin: false };
    let (round_u, round_v) = ([true, false], [false, true]);
    for (decks, across, closed, want) in [
        (vec![d(1, 0)], V, round_u, Some(High)),
        (vec![d(-1, 0), d(0, 0)], V, round_u, Some(Low)),
        (vec![d(0, 1)], U, round_v, Some(Low)),
        (vec![d(0, -1)], U, round_v, Some(High)),
        (vec![d(1, 0), d(1, 0), d(-1, 0)], V, round_u, Some(High)),
        (vec![d(1, 0), d(-1, 0)], V, round_u, None),
        (vec![d(2, 0)], V, round_u, None),
        (vec![d(1, 1)], V, round_u, None),
        (vec![d(1, 0)], V, [true, true], None),
        (vec![d(1, 0)], V, [false, false], None),
        (vec![d(1, 0)], U, round_u, None),
    ] {
        let of = |sense| super::super::end_on_the_left(&decks, across, closed, sense);
        let other = want.map(|end| if end == High { Low } else { High });
        assert_eq!(of(FaceSense::ALONG), want, "{decks:?}");
        assert_eq!(of(FaceSense::ALONG.reversed()), other, "{decks:?} reversed");
    }
}
