//! Rows of the crossing proof's search ([`where_it_meets`]): the interval
//! it answers, over point values and families, against the parameters
//! where the path can meet the carrier; the pieces it reads; each piece's
//! value ([`over_segment`]); and a body whose embedding question asks it
//! over a family. The body it was built for is extruded:
//! `sweep`'s `a_notched_plate_over_a_family_ends_at_its_pairs`.

use super::*;
use crate::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, Side, Which, embedded};
use geom_core::test_support::RawEnds as _;
use geom_core::{ParamSymbol, Sym, SymBudget, Tol};
use std::cell::Cell;

type Boxed = Sym<Interval>;
type Range = (f64, f64);

fn band() -> Band {
    Band::linear(Tol::witness()).expect("the witness band")
}

fn undecided(v: Interval) -> bool {
    let past = band().escalate();
    v.lo() < past && v.hi() > -past
}

/// Every undecided piece halved, both halves read, until a piece lies
/// within the band, spans no more than it, or no longer halves: the hull
/// of the pieces left. For values each point of which narrows to the band.
///
/// These are the search's own stops, so against it this shows that
/// reading two ends finds the hull of reading every piece, and that no
/// stop fires early. It is no witness that a stop is sound:
/// [`holds_the_undecided`] is, which reads no piece.
fn exhaustive(value: &impl Fn(Range) -> Interval, s: Range) -> Option<Range> {
    let (v, past) = (value(s), band().escalate());
    if !undecided(v) {
        return None;
    }
    let mid = geom::mid_param(s.0, s.1);
    let within = v.lo() > -past && v.hi() < past;
    if within || v.hi() - v.lo() <= past || !(s.0 < mid && mid < s.1) {
        return Some(s);
    }
    match (exhaustive(value, (s.0, mid)), exhaustive(value, (mid, s.1))) {
        (Some(l), Some(h)) => Some((l.0, h.1)),
        (l, h) => l.or(h),
    }
}

/// More pieces than any row's search may read: a search without its bound
/// fails here rather than running on.
const MOST: usize = 100 * END_READINGS;

/// What the search answers for `value`, and how many pieces it read.
fn searched(value: &impl Fn(Range) -> Interval) -> (Option<Range>, usize) {
    let read = Cell::new(0);
    let met = where_it_meets(
        |s| {
            read.set(read.get() + usize::from(s.0 < s.1));
            assert!(read.get() <= MOST, "the search read past {MOST} pieces");
            Some(value(s))
        },
        band(),
    )
    .expect("the value certifies");
    (met, read.get())
}

/// Every sampled parameter whose value alone is undecided is in `met`: a
/// parameter where the path can meet the carrier, by no piece and no stop.
fn holds_the_undecided(value: &impl Fn(Range) -> Interval, met: Option<Range>, what: &str) {
    for i in 0..=20_000 {
        let t = f64::from(i) / 20_000.0;
        assert!(
            !undecided(value((t, t))) || met.is_some_and(|(l, h)| l <= t && t <= h),
            "{what}: the path can meet the carrier at {t}, outside {met:?}"
        );
    }
}

/// `t − c`, held to `± w` as a family's spread holds it.
fn line(c: f64, w: f64) -> impl Fn(Range) -> Interval {
    move |s| Interval::from_bounds(s.0 - c - w, s.1 - c + w)
}

/// **A value whose width the halving takes to the band is searched as the
/// halving of every piece searches it**: a line crossing near each end and
/// between, as a point and as a family narrower than the band, and a
/// curve crossing twice, its enclosure wider than its values, so that
/// undecided pieces have both halves decided. The interval is the
/// exhaustive one, bit for bit. Red if either end takes the wrong half
/// first, or a stop fires one level early.
#[test]
fn a_value_that_narrows_is_searched_to_the_band_at_both_ends() {
    let past = band().escalate();
    for c in [100.0 * past, 0.3, 0.5, 0.7, 1.0 - 100.0 * past] {
        for w in [0.0, 0.1 * past, 0.4 * past] {
            let (value, what) = (line(c, w), format!("t − {c} ± {w:e}"));
            let (met, read) = searched(&value);
            assert_eq!(met, exhaustive(&value, (0.0, 1.0)), "{what}");
            holds_the_undecided(&value, met, &what);
            assert!(read <= 200, "{what}: {read} pieces read");
        }
    }
    let twice = |s: Range| {
        let t = Interval::from_bounds(s.0, s.1);
        (t - at(0.2)) * (t - at(0.7))
    };
    let (met, read) = searched(&twice);
    assert_eq!(met, exhaustive(&twice, (0.0, 1.0)), "crossing twice");
    holds_the_undecided(&twice, met, "crossing twice");
    assert!(read <= 400, "crossing twice: {read} pieces read");
    let clear = |s: Range| Interval::from_bounds(s.0 + 2.0 * past, s.1 + 2.0 * past);
    assert_eq!(searched(&clear).0, None, "a path that meets nothing");
}

/// **A family wider than the band ends in a few pieces**, wherever it
/// crosses: `t − c ± w`, whose value no halving narrows below `2w`. The
/// interval holds every parameter the family can meet the carrier at, and
/// passes the outermost of them by no more than `2w`: the piece an end
/// stops at is no longer than that and its far side is undecided. Red if
/// either end takes the wrong half first, if the family's stop is removed
/// (the pieces run to where the parameters stop halving), or if it fires
/// at a piece twice as wide.
#[test]
fn a_family_wider_than_the_band_ends_in_a_few_pieces() {
    let past = band().escalate();
    for w in [0.05, 1e-3] {
        for i in 1..=89 {
            let c = 0.05 + 0.01 * f64::from(i);
            let (value, what) = (line(c, w), format!("t − {c} ± {w}"));
            let (met, read) = searched(&value);
            holds_the_undecided(&value, met, &what);
            let (low, high) = met.expect("the family meets the carrier");
            let slack = 2.0 * w * (1.0 + 1e-9);
            assert!(
                low >= c - w - past - slack && high <= c + w + past + slack,
                "{what}: {met:?} passes the family by more than its width"
            );
            assert!(read <= 48, "{what}: {read} pieces read");
        }
    }
}

/// **A curved value that keeps its width in either half is still halved.**
/// A path from `-1` to `1` past a sphere of radius `√1.01` whose centre
/// stands a metre off its middle: the distance is least there, so each half
/// of the whole path keeps the whole's width, far past the band. Halving
/// brings the interval down to the two meetings, about `0.45` and `0.55`.
/// Red where a piece whose half is no narrower than itself is kept whole:
/// the interval is then the whole path.
#[test]
fn a_curved_value_keeping_its_width_in_either_half_is_still_halved() {
    let distance = |s: Range| {
        let u = Interval::from_bounds(2.0 * s.0 - 1.0, 2.0 * s.1 - 1.0);
        (u.powi(2) + at(1.0)).sqrt() - at(1.01).sqrt()
    };
    let width = |s: Range| {
        let v = distance(s);
        v.hi() - v.lo()
    };
    assert_eq!(width((0.0, 0.5)), width((0.0, 1.0)), "the near half");
    assert_eq!(width((0.5, 1.0)), width((0.0, 1.0)), "the far half");
    let (met, read) = searched(&distance);
    assert_eq!(met, exhaustive(&distance, (0.0, 1.0)), "every piece halved");
    holds_the_undecided(&distance, met, "the sphere");
    let (low, high) = met.expect("the path meets the sphere");
    assert!(
        (0.4..=0.45).contains(&low) && (0.55..0.6).contains(&high),
        "the two meetings, not the path: {low} {high}"
    );
    assert!(read <= 200, "{read} pieces read");
}

/// **A search whose pieces are undecided until far down stops at its
/// readings**: a value clear of the band everywhere, undecided over every
/// piece longer than `2^-12`, so that all 8,191 pieces would be read
/// before it is known to meet nothing. Each end stops where it has got
/// to, short of the other. [`exhaustive`] shows here only that the value
/// meets nothing once every piece is read.
#[test]
fn a_search_out_of_readings_answers_what_it_has_not_passed() {
    let past = band().escalate();
    let loose = |s: Range| {
        let by = (s.1 - s.0) * 4096.0 * past;
        Interval::from_bounds(2.0 * past - by, 2.0 * past + by)
    };
    assert_eq!(exhaustive(&loose, (0.0, 1.0)), None, "it meets nothing");
    let (met, read) = searched(&loose);
    assert_eq!(read, 2 * END_READINGS, "each end spends its readings");
    let (low, high) = met.expect("neither end reached the other");
    assert!(
        0.0 < low && low < high && high < 1.0,
        "each end passed the pieces it read: {met:?}"
    );
}

/// **A search out of readings holds every parameter it has not decided**:
/// a path `2·past` clear of the carrier but for two dips to it, about `c`
/// and `1 − c`, undecided within an eighth of a `2^-12` leaf of each. As
/// above, a piece longer than a leaf is undecided wherever it lies, so
/// each end spends its readings on the way in. The dip stands at each leaf
/// of the first quarter in turn, before and past where the readings run
/// out, so at one of them it is in the first piece an end has not read.
/// Red if a search out of readings drops that piece and answers the next
/// one's near side.
#[test]
fn a_search_out_of_readings_holds_every_parameter_it_has_not_decided() {
    let past = band().escalate();
    let leaf = 1.0 / 4096.0;
    let slope = 8.0 * past / leaf;
    let (mut spent, mut found) = (0, 0);
    for k in 0..1024 {
        let c = (f64::from(k) + 0.5) * leaf;
        // The distance to the nearer dip, at its least and its most over `s`.
        let value = |s: Range| {
            let from = |c: f64| {
                let least = (s.0 - c).max(c - s.1).max(0.0);
                (least, (c - s.0).abs().max((s.1 - c).abs()))
            };
            let (l, r) = (from(c), from(1.0 - c));
            let of = |d: f64| (slope * d).min(2.0 * past);
            let by = (s.1 - s.0) * 4096.0 * past;
            Interval::from_bounds(of(l.0.min(r.0)) - by, of(l.1.min(r.1)) + by)
        };
        assert!(
            undecided(value((c, c))) && undecided(value((1.0 - c, 1.0 - c))),
            "leaf {k}: the path meets the carrier at each dip"
        );
        let (met, read) = searched(&value);
        let (low, high) = met.expect("the path meets the carrier");
        let reach = leaf / 8.0;
        assert!(
            low <= c - reach,
            "leaf {k}, low end: {low} passes the dip at {c} ({read} pieces read)"
        );
        assert!(
            high >= 1.0 - c + reach,
            "leaf {k}, high end: {high} passes the dip at {} ({read} pieces read)",
            1.0 - c
        );
        if read == 2 * END_READINGS {
            spent += 1;
        } else {
            found += 1;
        }
    }
    assert!(
        spent > 0 && found > 0,
        "the dip stands on both sides of where the readings run out: \
         {spent} searches spent them, {found} did not"
    );
}

/// **A family decided past the band at every parameter is passed, however
/// wide**: `2·past` to `12·past` at each, undecided over every piece longer
/// than a hundredth. Red if the family's stop does not ask that its
/// parameter be undecided: the search then keeps a piece it can pass, and
/// a crossing told without it is withheld.
#[test]
fn a_wide_family_clear_of_the_carrier_is_passed() {
    let past = band().escalate();
    let clear = |s: Range| {
        let by = (s.1 - s.0) * 100.0 * past;
        Interval::from_bounds(2.0 * past - by, 12.0 * past + by)
    };
    let (met, read) = searched(&clear);
    assert_eq!(met, None, "every parameter is decided");
    assert!(read < 2 * END_READINGS, "{read} pieces read");
}

/// The frame at `o` of axis `z` and first leg `x`.
fn upright(o: [f64; 3]) -> geom::Frame<Interval> {
    geom::Frame::new(
        Point3::new(at(o[0]), at(o[1]), at(o[2])),
        Vec3::new(at(0.0), at(0.0), at(1.0)),
        Vec3::new(at(1.0), at(0.0), at(0.0)),
    )
}

fn cylinder(o: [f64; 3], r: f64) -> Surface<Interval> {
    Surface::Cylinder {
        frame: upright(o),
        radius: geom::Radius::fixture(at(r), Tol::witness()),
    }
}

/// **A path at a shallow slope to the carrier is read in a few pieces**:
/// across the plane `z = 0`'s chart from `(0, 1)` to `(1, 0)`, against a
/// plane whose value along it moves by a hundred bands while each chart
/// direction moves by a metre. Read over its box alone, every piece longer
/// than a few bands is undecided near the crossing, and the search is out
/// of readings with neither end near it. The interval holds the crossing,
/// about which the path lies within the band over a hundredth to either
/// side, and stops within three hundredths of it. Red if a piece is read over its box alone.
#[test]
fn a_path_at_a_shallow_slope_is_read_in_a_few_pieces() {
    let slope = 100.0 * band().escalate();
    let surface = Surface::Plane {
        frame: upright([0.0, 0.0, 0.0]),
    };
    // `x + (1 + slope)·y − (1 + slope/2)`: along the path, `slope·(½ − t)`.
    let psi = Psi::Linear {
        n: Vec3::new(at(1.0), at(1.0 + slope), at(0.0)),
        q: Point3::new(at(1.0 + 0.5 * slope), at(0.0), at(0.0)),
    };
    let along = |t: f64| (t, 1.0 - t);
    let segment = |s: Range| over_segment(&surface, &psi, (along(s.0), along(s.1)));
    let (met, read) = searched(&|s| segment(s).expect("a plane's value"));
    let (low, high) = met.expect("the path crosses the plane");
    assert!(
        (0.47..0.5).contains(&low) && 0.5 < high && high <= 0.53,
        "about the crossing at ½: {met:?}"
    );
    assert!(read <= 40, "{read} pieces read");
}

/// **A segment's reading holds the carrier's value at each of its points**:
/// segments of a cylinder's chart both ways round and up, short and long,
/// against a plane and a second cylinder, each sampled at 65 points. Red
/// if the rate is carried over less than the segment, or taken from the
/// wrong end.
#[test]
fn a_segments_reading_holds_its_points() {
    let surface = cylinder([0.0, 0.0, 0.0], 1.0);
    let Surface::Cylinder { frame, .. } = cylinder([1.5, 0.25, 0.0], 1.0) else {
        unreachable!("a cylinder")
    };
    let carriers = [
        Psi::Linear {
            n: Vec3::new(at(0.6), at(0.0), at(0.8)),
            q: Point3::new(at(0.5), at(0.0), at(0.0)),
        },
        Psi::Carrier(Implicit::Cylinder {
            o: frame.origin(),
            axis: frame.axis_unit(),
            r: at(1.0),
        }),
    ];
    let mut tighter = 0;
    for psi in &carriers {
        for a in [(-1.0, -0.5), (0.0, 0.0), (0.4, 1.0)] {
            for d in [
                (0.5, 0.3),
                (-0.5, 0.3),
                (0.02, -0.03),
                (-0.02, -0.01),
                (0.1, 0.0),
            ] {
                let b = (a.0 + d.0, a.1 + d.1);
                let read = over_segment(&surface, psi, (a, b)).expect("a closed form");
                let (u, v) = segment_rect((a, b));
                let rect = surface.rect_enclosure(u, v);
                let over_box = psi.value(rect).expect("a closed form");
                tighter += usize::from(read.hi() - read.lo() < over_box.hi() - over_box.lo());
                for i in 0..=64 {
                    let t = f64::from(i) / 64.0;
                    let at = (a.0 + t * d.0, a.1 + t * d.1);
                    let v = over_segment(&surface, psi, (at, at)).expect("a closed form");
                    assert!(
                        read.lo() <= v.hi() && v.lo() <= read.hi(),
                        "{a:?} → {b:?} at {t}: {v:?} outside {read:?}"
                    );
                }
            }
        }
    }
    assert!(tighter > 0, "no segment's rate read tighter than its box");
}

/// Where the notch's tip stands, by the family's parameter.
#[derive(Clone, Copy, Debug)]
pub(super) enum Tip {
    /// `(1.5, t)`: over the base edge.
    Down,
    /// `(3 − t, t)`: toward the plate's corner.
    Corner,
    /// `(3 − t, 1)`: toward the right edge.
    Right,
}

/// **The notched plate over a family**: a `3 × 2` plate, a V cut from its
/// top, its tip moving with `t` over `over`, held at `Sym<Interval>`;
/// `ask` reads its tier-3 verdict.
pub(super) fn notched<R>(
    tip: Tip,
    over: Range,
    ask: impl FnOnce(&crate::Geometric<'_, Boxed>) -> R,
) -> R {
    const TIP: (f64, f64) = (1.5, 0.625);
    let budget = SymBudget {
        max_terms: 64,
        max_degree: 8,
    };
    geom_core::sym::with_session(budget, || {
        let t = Sym::param_over(
            ParamSymbol::new(test_utils::symbol_id("crossing_search_rows_tip")),
            Interval::from_bounds(over.0, over.1),
            over.0,
            over.1,
        );
        let c = Boxed::from_f64;
        let mut body = crate::Body::<Boxed>::new();
        crate::test_support_fixtures::prism_ops(
            &mut body,
            &[
                (0.0, 0.0),
                (3.0, 0.0),
                (3.0, 2.0),
                (2.0, 2.0),
                TIP,
                (1.0, 2.0),
                (0.0, 2.0),
            ],
            (0.0, 1.0),
            |x, y, z| {
                let (px, py) = match tip {
                    _ if (x, y) != TIP => (c(x), c(y)),
                    Tip::Down => (c(1.5), t),
                    Tip::Corner => (c(3.0) - t, t),
                    Tip::Right => (c(3.0) - t, c(1.0)),
                };
                Point3::new(px, py, c(z))
            },
            crate::test_support_fixtures::FaceGeometry::Certified,
            Tol::witness(),
        );
        crate::test_support_fixtures::describe_as_intersections(&mut body, Tol::witness());
        ask(&crate::geometric(&body, Tol::witness()).expect("the notched plate is valid"))
    })
    .0
}

pub(super) fn embedding(of: &crate::Geometric<'_, Boxed>, max_cell_pairs: usize) -> Embedding {
    let budgets = Budgets {
        max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs,
        max_decisions: crate::clearance::DEFAULT_MAX_DECISIONS,
    };
    let faces = of.body().faces().map(|(k, _)| k).collect();
    embedded(of, faces, band(), budgets).verdict
}

/// The pieces the crossing proof reads for each ordered pair of `of`'s
/// faces, each face's whole window one cell placed inside its face:
/// the decisions its log holds, stations included.
fn readings(of: &crate::Geometric<'_, Boxed>) -> Vec<usize> {
    let faces = of.body().faces().map(|(k, _)| k).collect();
    let windows = Side::windows_of(of, faces, Which::First).expect("the plate's windows");
    let (rects, boundaries) = (windows.rects(), windows.boundaries());
    let local = Local {
        edges: Vec::new(),
        vertices: Vec::new(),
    };
    let zero = Interval::from_bounds(0.0, 0.0);
    let piece = |i: usize| {
        let ((face, surface, boundary), (_, u, v)) = (boundaries[i], rects[i]);
        Piece {
            face,
            surface,
            whole: false,
            boundary,
            u,
            v,
            local: &local,
            ball: Ball::holding(Point3::new(zero, zero, zero), Point3::new(zero, zero, zero)),
            toward: None,
        }
    };
    let n = boundaries.len();
    (0..n)
        .flat_map(|i| (0..n).filter(move |&j| j != i).map(move |j| (i, j)))
        .map(|(i, j)| {
            let log = geom_core::k_stats::Bracket::open();
            let _ = passes(&piece(i), &piece(j), false, band(), &mut |_, _, _| true);
            let log = log.finish();
            log.verdicts.len() + log.escalations.len()
        })
        .collect()
}

/// **A plate the crossing proof is asked of over a family ends**, at its
/// verdict: the tip over `t ∈ [0.3, 0.31]` over the base, and
/// `t ∈ [0.8, 0.81]` toward the right edge, embedded as its members are. The
/// notch walls' planes are held a hundredth wide, so the proof is asked
/// where no halving of a path narrows the value to the band; over any
/// pair of faces it decides no more than 120 readings, nine of them its
/// stations. Red if the search reads on where the value's width is the
/// family's: read to where the parameters stop halving at both ends, a
/// pair decides about 180, and with every piece between them read, the
/// question runs out of memory.
#[test]
fn a_notched_plate_over_a_family_ends_at_its_verdict() {
    let bounded = |plate: &crate::Geometric<'_, Boxed>| {
        let read = readings(plate);
        let most = read.iter().max().copied().unwrap_or(0);
        assert!(most > 9, "no pair of faces was searched: {read:?}");
        assert!(most <= 120, "a pair of faces read {most} pieces: {read:?}");
    };
    notched(Tip::Down, (0.3, 0.31), |plate| {
        assert_eq!(embedding(plate, 256), Embedding::Embedded, "over the base");
        bounded(plate);
    });
    notched(Tip::Right, (0.8, 0.81), |plate| {
        assert_eq!(embedding(plate, 256), Embedding::Embedded, "to the right");
        bounded(plate);
    });
    // The members the two verdicts speak for, each a plate of its own.
    for (tip, lo, hi) in [(Tip::Down, 0.3, 0.31), (Tip::Right, 0.8, 0.81)] {
        for t in [lo, f64::midpoint(lo, hi), hi] {
            notched(tip, (t, t), |plate| {
                assert_eq!(
                    embedding(plate, 65_536),
                    Embedding::Embedded,
                    "{tip:?} at {t}"
                );
            });
        }
    }
}
