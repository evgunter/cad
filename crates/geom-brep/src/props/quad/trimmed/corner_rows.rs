//! **Where a round cuts an image that has corners** ([`image_cuts`]): on
//! the corner that leads a cut's cell, at no more pieces than a smooth
//! image takes.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
#![allow(clippy::cast_precision_loss, clippy::float_cmp)]

use geom_core::Tol;
use geom_core::interval::Interval;
use geom_core::spline::KnotVector;
use geom_core::{Band, Bounds as _};

use super::super::net::PatchNet;
use super::super::run::{KERNEL_QUESTION_WORK, LaneEnd, LaneRun, RoundWindow};
use super::tests::{clamped, stored_with_knots};
use super::{RPt2, TrimChord, TrimPiece, image_cuts, trimmed_patch_face_rounds};
use crate::props::bracket::pt;

/// The image of degree `p` with the net `control` on `interior` knots over
/// `[0, 1]`.
fn image(p: usize, interior: &[f64], control: &[(f64, f64)]) -> TrimPiece {
    TrimPiece::new(
        KnotVector::clamped(clamped(p, interior), p).unwrap(),
        control.iter().map(|q| (pt(q.0), pt(q.1))).collect(),
        vec![1.0; control.len()],
    )
    .unwrap()
}

/// One stored image through the points `run`, a knot at each.
fn polyline(run: &[(f64, f64)]) -> TrimPiece {
    let legs = run.len() - 1;
    let interior: Vec<f64> = (1..legs).map(|k| k as f64 / legs as f64).collect();
    image(1, &interior, run)
}

/// How an edge's image is held.
#[derive(Clone, Copy)]
enum Held {
    /// Stored as the edge is walked.
    Along,
    /// Stored against it.
    Against,
    /// An iso chord, with no image to cut.
    Iso,
}
use Held::{Against, Along, Iso};

/// The edge walked along `run`.
fn edge(run: &[(f64, f64)], held: Held) -> TrimChord {
    let ends = [run[0], run[run.len() - 1]].map(|q| (pt(q.0), pt(q.1)));
    let mut stored = run.to_vec();
    if matches!(held, Against) {
        stored.reverse();
    }
    TrimChord {
        a: ends[0],
        b: ends[1],
        piece: (!matches!(held, Iso)).then(|| polyline(&stored)),
        forward: !matches!(held, Against),
        env: pt(0.0),
    }
}

/// **A cut moves onto the corner that leads its cell, and onto no
/// other.** At four pieces of `[0, 1]` the cells meet at `3/8` and `5/8`,
/// and the first and the last run to the ends.
///
/// - A right angle alone in a cell takes the cut wherever it stands there,
///   an eighth of the domain off the uniform one or at the far side of the
///   first cell; in degree 2 as in degree 1.
/// - Of two corners in a cell the sharper takes it.
/// - Of two alike the first takes it, and of three none leads.
/// - A knot on a line is no corner, nor is one that joins two smooth arcs
///   and turns by rounding, though it stands alone in its cell.
///
/// Red against the uniform cuts alone, against the first corner of a cell
/// taking its cut, against any corner taking it whatever else turns there,
/// against a corner that must turn more than the rest, and against an arc's
/// turning counted at its control point alone.
#[test]
fn a_cut_stands_on_the_corner_that_leads_its_cell() {
    let bend = |at: f64| image(1, &[at], &[(0.0, 0.0), (at, 0.0), (at, 1.0)]);
    for (at, cuts) in [
        (0.05, [0.05, 0.5, 0.75]),
        (0.4, [0.25, 0.4, 0.75]),
        (0.6, [0.25, 0.6, 0.75]),
        (0.95, [0.25, 0.5, 0.95]),
    ] {
        assert_eq!(image_cuts(&bend(at), 4), cuts, "a right angle at {at}");
    }
    let smooth_but_once = image(
        2,
        &[0.4, 0.4],
        &[(0.0, 0.0), (0.2, 0.01), (0.4, 0.0), (0.4, 0.3), (0.41, 0.6)],
    );
    assert_eq!(image_cuts(&smooth_but_once, 4), [0.25, 0.4, 0.75]);
    let two = image(
        1,
        &[0.42, 0.58],
        &[(0.0, 0.0), (0.42, 0.0), (0.58, 0.02), (0.58, 1.0)],
    );
    assert_eq!(
        image_cuts(&two, 4),
        [0.25, 0.58, 0.75],
        "the sharper of two"
    );
    let twins = image(
        1,
        &[0.45, 0.55],
        &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (2.0, 1.0)],
    );
    assert_eq!(image_cuts(&twins, 4), [0.25, 0.45, 0.75], "two alike");
    let three = image(
        1,
        &[0.42, 0.45, 0.58],
        &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (2.0, 1.0), (2.0, 2.0)],
    );
    assert_eq!(image_cuts(&three, 4), [0.25, 0.5, 0.75], "three alike");
    let straight = image(1, &[0.4], &[(0.0, 0.0), (0.4, 0.2), (1.0, 0.5)]);
    assert_eq!(image_cuts(&straight, 4), [0.25, 0.5, 0.75], "no corner");
    // `v = u(1 − u)/2` in two arcs that meet at 0.41, the joint `off` it.
    let v = |u: f64| 0.5 * u * (1.0 - u);
    let at = 0.41;
    let arcs = |off: f64| {
        let ends = [0.0, at, 1.0];
        let mid = |a: f64, b: f64| (0.5 * (a + b), 0.25 * (a + b) - 0.5 * a * b);
        let [a, b, c] = ends.map(|u| (u, v(u)));
        let net = [a, mid(0.0, at), (b.0, b.1 + off), mid(at, 1.0), c];
        image(2, &[at, at], &net)
    };
    for off in [0.0, 1e-11, -1e-11] {
        assert_eq!(image_cuts(&arcs(off), 4), [0.25, 0.5, 0.75], "{off:e}");
    }
}

/// **A smooth curve fitted finely by chords is cut where the curve is**:
/// 2500 chords of a parabola have a corner at each knot and take the
/// uniform cuts, moved onto knots within the clearance, while a cell holds
/// nineteen of them or more: a fine fit buys no pieces and spends none.
///
/// Red against cutting at every corner, and against a cell's sharpest
/// corner taking its cut whatever else turns there.
#[test]
fn a_fine_fit_by_chords_is_cut_uniformly() {
    let points: Vec<(f64, f64)> = (0..=2500)
        .map(|k| f64::from(k) / 2500.0)
        .map(|t| (t, 0.5 * t * (1.0 - t)))
        .collect();
    let fit = polyline(&points);
    for m in [8, 32, 128] {
        let cuts = image_cuts(&fit, m);
        assert_eq!(cuts.len(), m - 1, "{m} pieces");
        let step = 1.0 / m as f64;
        for (k, cut) in cuts.iter().enumerate() {
            let uniform = step * (k + 1) as f64;
            assert!(
                (cut - uniform).abs() <= step / 256.0,
                "{m} pieces, cut {k}: {cut} for {uniform}"
            );
        }
    }
}

/// A closed wall unrolled over three periods of `u`: control point
/// `(i, j)` stands at the radius `radial[i]·scale[j]`, the angle
/// `i/radial.len()` of a turn and the height `j/(scale.len() − 1)`.
struct Unrolled {
    period: f64,
    /// The interior `u` knots of one period.
    inner: &'static [f64],
    radial: &'static [f64],
    scale: &'static [f64],
    /// How far (m) the farthest point of each period's last row stands off
    /// its first row's, both scaled from the origin.
    gap: f64,
    /// The trim's polygon runs the other way round.
    reversed: bool,
    /// The edges: how many of the polygon's sides each runs along, and how
    /// its image is held.
    edges: &'static [(usize, Held)],
    flux: f64,
    /// The most the face may spend.
    spent: usize,
}

impl Unrolled {
    /// The face's run over `window` at ε 1e-6, and its flux's width at
    /// each round: the region is a neck `0.02` wide in `v`
    /// that opens to a body `0.6` tall, its edges changed by `with`.
    fn run(
        &self,
        window: RoundWindow,
        with: impl FnOnce(&mut Vec<TrimChord>),
    ) -> (LaneRun, Vec<f64>) {
        let (m, n) = (self.radial.len(), self.scale.len());
        let point = |i: usize, j: usize| {
            let th = core::f64::consts::TAU * (i % m) as f64 / m as f64;
            let s = self.scale[j] * self.radial[i % m];
            [s * th.cos(), s * th.sin(), j as f64 / (n - 1) as f64]
        };
        let far = (0..m)
            .flat_map(|i| (0..n).map(move |j| (i, j)))
            .map(|(i, j)| point(i, j).iter().map(|x| x * x).sum::<f64>().sqrt())
            .fold(0.0, f64::max);
        let row = |i: usize| {
            let off = if i == m { 1.0 + self.gap / far } else { 1.0 };
            (0..n).map(move |j| point(i, j).map(|x| pt(x * off)))
        };
        let mut knots = vec![0.0; 3];
        let mut control: Vec<[Interval; 3]> = row(0).collect();
        for turn in 0..3u8 {
            let from = f64::from(turn) * self.period;
            knots.extend(self.inner.iter().map(|x| x + from));
            let to = f64::from(turn + 1) * self.period;
            knots.extend(vec![to; if turn == 2 { 3 } else { 2 }]);
            control.extend((1..=m).flat_map(row));
        }
        let ku = KnotVector::clamped(knots, 2).unwrap();
        let mut kv = vec![0.0; 3];
        kv.extend((1..n - 2).map(|k| k as f64 / (n - 2) as f64));
        kv.extend([1.0; 3]);
        let kv = KnotVector::clamped(kv, 2).unwrap();
        let weights = vec![1.0; control.len()];
        let net = PatchNet::new(&ku, &kv, &control, &weights).unwrap();

        let at = |turns: f64, v: f64| (turns * self.period, v);
        let mut sides = vec![
            at(0.9, 0.49),
            at(1.9, 0.2),
            at(2.3, 0.2),
            at(2.3, 0.8),
            at(1.9, 0.8),
            at(0.9, 0.51),
        ];
        if self.reversed {
            sides.reverse();
        }
        sides.push(sides[0]);
        let mut from = 0;
        let mut chords: Vec<TrimChord> = self
            .edges
            .iter()
            .map(|&(count, held)| {
                from += count;
                edge(&sides[from - count..=from], held)
            })
            .collect();
        assert_eq!(from, 6, "the edges hold every side");
        with(&mut chords);
        let mut widths = Vec::new();
        let run = trimmed_patch_face_rounds::<f64>(
            &net,
            &[&chords],
            Band::linear_at(Tol::witness(), 1e-6).unwrap(),
            window,
            None,
            &mut |b, _| {
                widths.push(b.flux.ends().map_or(f64::INFINITY, geom_core::Ends::width));
                Ok(false)
            },
        )
        .unwrap();
        println!(
            "{:?}, {} spent, the flux {:?}, widths {widths:?}",
            run.end, run.spent, run.bounds.flux
        );
        (run, widths)
    }
}

/// A whole question's rounds.
fn whole() -> RoundWindow {
    RoundWindow::schedule(KERNEL_QUESTION_WORK)
}

/// Four walls and their trims, each with the most a cut at every stored
/// knot spent on it.
fn walls() -> [Unrolled; 4] {
    [
        Unrolled {
            period: core::f64::consts::TAU,
            inner: &[
                core::f64::consts::FRAC_PI_2,
                core::f64::consts::PI,
                4.712_388_980_384_69,
            ],
            radial: &[
                1.244626556691207,
                0.9518977316506201,
                0.9788880449214353,
                0.9072500823518574,
                1.157572411536424,
            ],
            scale: &[
                1.1105199266008432,
                1.0800312685703601,
                1.0507338950807532,
                1.0946132507179458,
                1.3237807323664306,
            ],
            gap: 2.5e-7,
            reversed: false,
            edges: &[(1, Along), (3, Against), (1, Against), (1, Against)],
            flux: 2.28637639745674,
            spent: 670_000,
        },
        Unrolled {
            period: 1.1,
            inner: &[
                0.18333333333333335,
                0.3666666666666667,
                0.55,
                0.7333333333333334,
                0.9166666666666667,
            ],
            radial: &[
                0.9102916593446724,
                1.2133396974703898,
                1.1927008570080428,
                1.2104921747820252,
                0.9169826828818263,
                1.2219747330255708,
                0.9664331110405224,
            ],
            scale: &[
                1.2835500096937333,
                1.0770111227763108,
                1.3491747051169019,
                1.1011533441712897,
            ],
            gap: 2.5e-7,
            reversed: true,
            edges: &[(2, Against), (1, Along), (1, Iso), (1, Against), (1, Iso)],
            flux: -3.76716046552218,
            spent: 640_000,
        },
        Unrolled {
            period: 1.1,
            inner: &[
                0.19396801482551396,
                0.33029472938562104,
                0.5578377476132298,
                0.6998965802643677,
                0.9542341890172403,
            ],
            radial: &[
                0.8740108281747269,
                1.0807895773273637,
                1.0547197622576843,
                1.0203980367827779,
                0.9639043677332296,
                1.0152595988881041,
                1.0985658257090256,
            ],
            scale: &[
                1.391459608222742,
                0.9392959945024646,
                1.045164510988408,
                1.217067799939868,
            ],
            gap: 0.0,
            reversed: true,
            edges: &[(3, Along), (1, Along), (1, Along), (1, Against)],
            flux: -2.4273606088578,
            spent: 3_800_000,
        },
        Unrolled {
            period: 1.1,
            inner: &[0.27670717656591753, 0.502509322501763, 0.8770340449752202],
            radial: &[
                1.1855863668211786,
                1.1625885121725155,
                0.8798306113263588,
                1.071788825861144,
                1.0355001489380484,
            ],
            scale: &[
                1.196055621282952,
                1.3441838326672375,
                1.2455470978416003,
                0.9020094899734192,
            ],
            gap: 0.0,
            reversed: true,
            edges: &[(1, Along), (1, Along), (1, Iso), (3, Against)],
            flux: -4.27483766528122,
            spent: 620_000,
        },
    ]
}

/// **A face whose trim images have corners is read as tightly as one whose
/// corners are its vertices**: four closed walls unrolled, each trimmed by
/// a hexagon of straight sides, two or three of them held by one image.
/// Every piece of round 0 is a straight run, so the face is read to its
/// rounding in one round, for no more than a cut at each stored knot
/// spent. The fluxes are an integration's outside this lane.
///
/// Red against the uniform cuts alone: a piece round a corner has a lune
/// that falls four times a round, and three of the four end at the wall
/// some `3e-5` wide with the budget spent. The second wall's one image of
/// two sides has its corner on a uniform cut, and is read either way.
#[test]
fn a_face_with_corners_inside_its_images_is_read_in_one_round() {
    for (id, wall) in walls().iter().enumerate() {
        let (run, widths) = wall.run(whole(), |_| ());
        let flux = run.bounds.flux.ends().unwrap();
        assert_eq!((run.end, widths.len()), (LaneEnd::Floor, 1), "wall {id}");
        assert!(
            flux.lo() - 1e-12 <= wall.flux && wall.flux <= flux.hi() + 1e-12,
            "wall {id}: {} outside {flux:?}",
            wall.flux
        );
        assert!(flux.width() <= 2e-12, "wall {id}: {flux:?}");
        assert!(run.spent <= wall.spent, "wall {id}: spent {}", run.spent);
    }
}

/// The edge along the body's far side, the column `u`, and the `v` it runs
/// from and to.
fn far_side(chords: &[TrimChord], u: f64) -> (usize, f64, f64) {
    let lo = |x: Interval| x.ends().unwrap().lo();
    let on = |q: &RPt2| (lo(q.0) - u).abs() < 1e-9;
    let at = chords.iter().position(|c| on(&c.a) && on(&c.b)).unwrap();
    (at, lo(chords[at].a.1), lo(chords[at].b.1))
}

/// **A side held by a fine fit costs and reads as the curve does**: the
/// fourth wall's far side bulged to a parabola, held as one arc and as
/// 2500 chords of it, over three rounds. The fit has a corner at every
/// knot, buys no piece with them, and reads no wider than the arc by more
/// than its cuts' moves onto knots.
///
/// Red against cutting at every corner.
#[test]
fn a_fine_fit_by_chords_costs_what_the_curve_does() {
    let wall = &walls()[3];
    let u = 2.3 * wall.period;
    let window = RoundWindow {
        first: 0,
        last: 2,
        budget: KERNEL_QUESTION_WORK,
    };
    let held_as = |fit: bool| {
        wall.run(window, |chords| {
            let (at, from, to) = far_side(chords, u);
            let mid = f64::midpoint(from, to);
            chords[at] = if fit {
                let points: Vec<(f64, f64)> = (0..=2500)
                    .map(|k| f64::from(k) / 2500.0)
                    .map(|t| (u - 0.4 * t * (1.0 - t), from + t * (to - from)))
                    .collect();
                edge(&points, Along)
            } else {
                stored_with_knots(&[(u, from), (u - 0.2, mid), (u, to)], 0)
            };
        })
    };
    let ((arc, of_arc), (fit, of_fit)) = (held_as(false), held_as(true));
    assert_eq!((of_arc.len(), of_fit.len()), (3, 3));
    // The area's climb reads a chord at a time, so its share of the spend
    // follows the chords' lengths, and those move with the cuts.
    let spent = |r: &LaneRun| r.spent as f64;
    assert!(
        spent(&fit) <= 1.01 * spent(&arc),
        "{} for {}",
        fit.spent,
        arc.spent
    );
    for (round, (a, b)) in of_arc.iter().zip(&of_fit).enumerate() {
        assert!(*b <= 1.05 * a, "round {round}: {b} for {a}");
    }
}

/// **Corners crowded into one cell are read once the rounds part them.**
/// A side of the fourth wall's body is a staircase of five right angles
/// held by one image, `1/50` of its domain apart: round 0 holds them two
/// and three to a cell. A cut takes at most one of a cell, so the first
/// rounds read a lune round the rest; from the round whose cells hold one
/// each, every piece is a straight run and the face is read to its
/// rounding. The same staircase held by an image a step is read so in one
/// round, and says what the flux is.
///
/// Red against the uniform cuts alone, under which the width falls four
/// times a round to the budget's end.
#[test]
fn corners_crowded_into_one_cell_are_read_once_they_are_apart() {
    let wall = &walls()[3];
    // The side `u = 2.3` periods, walked up from `v = 0.2` or down to it.
    let u = 2.3 * wall.period;
    let stairs = |from: f64, to: f64| {
        let step = (to - from) / 10.0;
        vec![
            (u, from),
            (u, from + 4.0 * step),
            (u - 0.02, from + 4.0 * step),
            (u - 0.02, from + 5.0 * step),
            (u - 0.04, from + 5.0 * step),
            (u - 0.04, to),
            (u, to),
        ]
    };
    let side = |chords: &[TrimChord]| {
        let (at, from, to) = far_side(chords, u);
        (at, stairs(from, to))
    };
    let (apart, one) = wall.run(whole(), |chords| {
        let (at, steps) = side(chords);
        chords.splice(at..=at, steps.windows(2).map(|w| edge(w, Along)));
    });
    let (held, widths) = wall.run(whole(), |chords| {
        let (at, steps) = side(chords);
        let mut chord = edge(&steps, Along);
        chord.piece = Some(image(1, &[0.40, 0.42, 0.44, 0.46, 0.48], &steps));
        chords[at] = chord;
    });
    assert_eq!((apart.end, one.len()), (LaneEnd::Floor, 1));
    assert_eq!((held.end, widths.len()), (LaneEnd::Floor, 4), "{widths:?}");
    assert!(widths[2] > 1e-6 && widths[3] <= 5e-12, "{widths:?}");
    let [a, b] = [apart, held].map(|r| r.bounds.flux.ends().unwrap());
    assert!(a.lo() <= b.hi() && b.lo() <= a.hi(), "{a:?} and {b:?}");
}
