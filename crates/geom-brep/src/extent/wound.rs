//! **How far a face runs from a closed curve that bounds it**
//! ([`wound_run`]): what its boundary's stations, which all lie on the curve,
//! cannot say.
//!
//! # A line that the face meets
//!
//! Loops that wind about a line, their turns about it summed, are met by the
//! line on every surface that they bound together, flat or not and on either
//! side: they have no way off the line. So the face runs from an edge as far
//! as the line stands from it. The turns of closed loops sum to a whole number
//! of times round, so more than half of one is one.
//!
//! No surface is read and no two arcs are compared: arcs that each state a
//! circle of their own wind as one that states it, and a loop out along an arc
//! and back, or round a lens that the line misses, does not.
//!
//! # Which line
//!
//! Any line that is shown to be met is a bound, so the line is a choice and
//! nothing rests on how it is made. A centred oval's is its own
//! ([`centre_line`]). For any other curve it is wanted where the face is
//! widest: a face pinched at a waist runs as far as its lobes are wide, and a
//! line through the middle of its points stands at the waist. So chords are
//! drawn across the face from places round the curve, in the plane that the
//! loops go round, and the line goes through the middle of the one whose
//! middle is farthest from the curve ([`widest`]).
//!
//! # How near it is read
//!
//! The line's distance from the curve, and whether an arc turns about it, are
//! read by halving the pieces that decide, until what a piece's length leaves
//! open is a small part of the distance itself. So what is given up is a share
//! of the run and never of the curve's length: a face a thousand times as long
//! as it is wide is read as closely as a disc.

use super::near_run::{key_hi, key_lo};
use super::*;
use geom_core::Share;

/// How many times [`turn_about`] halves an arc that does not keep clear of the
/// line.
// work-bound: construction — a piece is halved only where it is longer than the line is away, so an arc spends more than this only where the line stands a sixteen millionth of its length off it: the line is given up, and no run is said of the face
const TURN_HALVINGS: u32 = 24;

/// How many places round the curve a chord is drawn from ([`widest`]).
// work-bound: unspendable — no loop: a choice of line, which whatever is shown is shown of
const CHORDS: usize = 16;

/// How many times an arc is halved into the chords that [`widest`] reads the
/// loops by, each asked where the line that the last gives is not shown to be
/// met: a face narrower than the first cut's chords bow needs the second's.
// work-bound: construction — another line is tried, and where the last is not shown to be met no run is said of the face
const CUTS: [u32; 2] = [6, 10];

/// The pieces that a distance is read in ([`stands_off`]).
// work-bound: construction — the distance read so far is a bound from below, and where it is none no run is said of the face
const PIECES: usize = 512;

/// **The angle that `carrier` turns about `line` from `t0` to `t1`**, signed;
/// `None` where it is not shown to keep clear of the line.
///
/// A piece held in a convex region that misses the line turns by the angle
/// between its ends as the line sees them, less than half a turn either way.
/// The region is the triangle of a conic's ends and the corner where its
/// tangents there meet, and a line's own segment: each misses the line where
/// all its corners are on the middle's side of it. That holds an ellipse a
/// thousand times as long as it is wide in its quarters. Any other curve's is
/// the ball about its start of the piece's length. A piece that is not so held
/// is halved.
fn turn_about<T: SpanLocate>(
    carrier: &Curve3<T>,
    (t0, t1): (T, T),
    line: &Line<T>,
    halvings: u32,
) -> Option<T> {
    let axis = line.dir.get();
    let off = |p: Point3<T>| {
        let out = p - line.origin;
        out - axis * out.dot(axis)
    };
    let middle = geom::mid_param(t0, t1);
    let (a, b) = (off(carrier.eval(t0)), off(carrier.eval(t1)));
    let clear = match (carrier, carrier.conic()) {
        (Curve3::Line(_), _) => {
            let toward = a + b;
            [a, b].iter().all(|p| p.dot(toward).structure_positive())
        }
        (_, Some(conic)) => {
            let half = (t1 - t0).abs() / T::integer(2);
            // The end tangents meet `1/cos` as far from the centre `C` as the
            // middle `M` stands, of half the angle between the ends: `M − C`
            // is `−M″`.
            let at = conic.point_at(middle);
            let out = -conic.second_derivative_at(middle);
            let toward = off(at);
            (T::pi() - (t1 - t0).abs()).structure_positive()
                && [a, b, off(at + out * (T::one() / half.cos() - T::one()))]
                    .iter()
                    .all(|p| p.dot(toward).structure_positive())
        }
        _ => {
            let length =
                geom::carrier_speed::speed_sup_between(carrier, t0, t1).to_meters((t1 - t0).abs());
            (a.norm() - length).structure_positive()
        }
    };
    if clear {
        // atan2: turn — the angle between two directions, atan2(cross, dot)
        return Some(a.cross(b).dot(axis).atan2(a.dot(b)));
    }
    let left = halvings.checked_sub(1)?;
    let half = |span| turn_about(carrier, span, line, left);
    Some(half((t0, middle))? + half((middle, t1))?)
}

/// **How far a face that the closed loops `arcs` bound runs from `carrier`,
/// one of their curves**, from below, where that is past `held`, a run already
/// shown; each arc between its parameters as its loop walks it. `None` where no
/// more is shown (module docs).
#[must_use]
pub fn wound_run<T: SpanLocate>(
    carrier: &Curve3<T>,
    arcs: &[(&Curve3<T>, (T, T))],
    held: Lever<T>,
) -> Option<Lever<T>> {
    let past = |run: &Lever<T>| (run.length() - held.length()).structure_positive();
    if is_centred_oval(carrier) {
        let run = oval_run(carrier).filter(past)?;
        return winds(arcs, &centre_line(carrier)?).then_some(run);
    }
    CUTS.into_iter()
        .find_map(|halvings| {
            let line = widest(carrier, arcs, halvings, key_lo(held.length()))?;
            winds(arcs, &line).then(|| stands_off(carrier, arcs, &line))?
        })
        .filter(past)
}

/// Whether the loops `arcs` wind about `line`.
fn winds<T: SpanLocate>(arcs: &[(&Curve3<T>, (T, T))], line: &Line<T>) -> bool {
    let turned = arcs.iter().try_fold(T::zero(), |sum, (arc, span)| {
        Some(sum + turn_about(arc, *span, line, TURN_HALVINGS)?)
    });
    turned.is_some_and(|turned| (turned.abs() - T::pi()).structure_positive())
}

/// **How far `line` stands from `carrier` over its arcs**, from below, to
/// within a sixteenth; `None` where it is not shown to stand off it.
///
/// A point a length `x` along a piece from one end is within `x` of it, and
/// within the rest of the piece's length of the other, so it stands from the
/// line by no less than the mean of what the ends do less half that length. The
/// piece whose bound is least is halved.
fn stands_off<T: SpanLocate>(
    carrier: &Curve3<T>,
    arcs: &[(&Curve3<T>, (T, T))],
    line: &Line<T>,
) -> Option<Lever<T>> {
    let from = |t: T| (carrier.eval(t) - line.origin).cross(line.dir.get()).norm();
    let bound = |(a, off_a): (T, T), (b, off_b): (T, T)| {
        let speed = geom::carrier_speed::speed_sup_between(carrier, a, b);
        (off_a + off_b - speed.to_meters((b - a).abs())) / T::integer(2)
    };
    let mut nearest = f64::INFINITY;
    let mut pieces = Vec::new();
    for (_, (a, b)) in arcs.iter().filter(|(arc, _)| core::ptr::eq(*arc, carrier)) {
        let ends = [*a, *b].map(|t| (t, from(t)));
        nearest = ends.iter().fold(nearest, |n, (_, off)| n.min(key_hi(*off)));
        pieces.push((ends, bound(ends[0], ends[1])));
    }
    while pieces.len() < PIECES {
        let least = (0..pieces.len())
            .min_by(|&i, &j| key_lo(pieces[i].1).total_cmp(&key_lo(pieces[j].1)))?;
        if key_lo(pieces[least].1) >= nearest * (15.0 / 16.0) {
            break;
        }
        let ([a, b], _) = pieces.swap_remove(least);
        let t = geom::mid_param(a.0, b.0);
        let middle = (t, from(t));
        nearest = nearest.min(key_hi(middle.1));
        pieces.push(([a, middle], bound(a, middle)));
        pieces.push(([middle, b], bound(middle, b)));
    }
    pieces
        .into_iter()
        .map(|(_, off)| off)
        .reduce(T::min)
        .filter(|off| off.structure_positive())
        .map(extent_lever)
}

/// **The line through the widest place of the face that the loops `arcs`
/// bound, off `carrier`**, square to the area that they go round; `None` where
/// they go round none, or are not seen to be wider than `held`.
///
/// Each arc is taken as `2^halvings` chords, and the plane across the area as
/// flat: a choice (module docs), so it is made on the numbers' middles.
fn widest<T: SpanLocate>(
    carrier: &Curve3<T>,
    arcs: &[(&Curve3<T>, (T, T))],
    halvings: u32,
    held: f64,
) -> Option<Line<T>> {
    struct Chord<T: Real> {
        ends: [Point3<T>; 2],
        flat: [(f64, f64); 2],
        own: bool,
    }
    let first = arcs.first().map(|(arc, (t, _))| arc.eval(*t))?;
    let mut chords = Vec::new();
    for (arc, span) in arcs {
        let cuts = match arc {
            Curve3::Line(_) => 0,
            _ => halvings,
        };
        let own = core::ptr::eq(*arc, carrier);
        let mut a = arc.eval(span.0);
        for (_, t) in halved(*span, cuts, geom::mid_param) {
            let b = arc.eval(t);
            chords.push(Chord {
                ends: [a, b],
                flat: [(0.0, 0.0); 2],
                own,
            });
            a = b;
        }
    }
    let area = chords.iter().fold(Vec3::zero(), |sum, chord| {
        let [a, b] = chord.ends;
        sum + (a - first).cross(b - first)
    });
    if !area.norm().structure_positive() {
        return None;
    }
    let dir = geom_core::UnitVec3::chord(area).0;
    let (u, v) = {
        let n = dir.get();
        let small = |x: T| (T::from_f64(0.75) - x.abs()).structure_positive();
        let aside = if small(n.x) {
            Vec3::unit_x()
        } else {
            Vec3::unit_y()
        };
        let u = n.cross(aside).normalize();
        (u, n.cross(u))
    };
    let flat = |p: Point3<T>| {
        let middle = |x: T| (key_lo(x) + key_hi(x)) / 2.0;
        let out = p - first;
        (middle(out.dot(u)), middle(out.dot(v)))
    };
    for chord in &mut chords {
        chord.flat = chord.ends.map(flat);
    }
    let own = || chords.iter().filter(|chord| chord.own);
    let stride = own().count().div_ceil(CHORDS).max(1);
    // How far a place stands from the curve, and the place.
    let mut best: Option<(f64, Point3<T>)> = None;
    for from in own().step_by(stride) {
        let [(ax, ay), (bx, by)] = from.flat;
        let (x, y) = (geom::mid_param(ax, bx), geom::mid_param(ay, by));
        let (nx, ny) = (ay - by, bx - ax);
        // Where the line across `from` through its middle meets each other
        // chord: how far along it, and how far along the chord.
        let met = |to: &Chord<T>| {
            let [(px, py), (qx, qy)] = to.flat;
            let side = |sx: f64, sy: f64| (sx - x) * ny - (sy - y) * nx;
            let (p, q) = (side(px, py), side(qx, qy));
            ((p > 0.0) != (q > 0.0)).then(|| {
                // Any place on the chord serves, so one that is told exactly.
                let s = Share::of((p / (p - q) * 256.0) as u32, 256_u32);
                let at = s.get();
                let (hx, hy) = (px + at * (qx - px), py + at * (qy - py));
                let along = (hx - x) * nx + (hy - y) * ny;
                (along / (nx.powi(2) + ny.powi(2)), s, to.ends)
            })
        };
        let hits: Vec<_> = chords
            .iter()
            .filter(|to| !core::ptr::eq(*to, from))
            .filter_map(met)
            .collect();
        for way in [1.0, -1.0] {
            let ahead = || hits.iter().filter(|(t, ..)| t * way > 0.0);
            // The face is on the side that the loops are crossed an odd number
            // of times on.
            if ahead().count() % 2 == 0 {
                continue;
            }
            let Some((t, s, [p, q])) = ahead()
                .min_by(|a, b| a.0.abs().total_cmp(&b.0.abs()))
                .copied()
            else {
                continue;
            };
            let (cx, cy) = (x + nx * t / 2.0, y + ny * t / 2.0);
            let off = own()
                .map(|chord| from_segment((cx, cy), chord.flat))
                .fold(f64::INFINITY, f64::min);
            if off > held && best.is_none_or(|(most, _)| off > most) {
                let across = p + (q - p) * T::share(s);
                best = Some((off, from.ends[0].mid(from.ends[1]).mid(across)));
            }
        }
    }
    best.map(|(_, origin)| Line { origin, dir })
}

/// How far a place of the plane is from a segment of it.
fn from_segment((x, y): (f64, f64), [(ax, ay), (bx, by)]: [(f64, f64); 2]) -> f64 {
    let (dx, dy) = (bx - ax, by - ay);
    let along = ((x - ax) * dx + (y - ay) * dy) / (dx.powi(2) + dy.powi(2));
    // A segment of no length is its end.
    let along = if along.is_finite() {
        along.clamp(0.0, 1.0)
    } else {
        0.0
    };
    ((x - ax - along * dx).powi(2) + (y - ay - along * dy).powi(2)).sqrt()
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use core::f64::consts::{PI, TAU};

    fn circle(x: f64, r: f64) -> Curve3<f64> {
        Curve3::circle(
            Point3::new(x, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            geom_core::Size::fixture(r),
            Vec3::new(1.0, 0.0, 0.0),
        )
    }

    fn lever(length: f64) -> Lever<f64> {
        geom_core::test_support::fixture_lever(length)
    }

    fn run(arcs: &[(&Curve3<f64>, (f64, f64))]) -> Option<f64> {
        wound_run(arcs[0].0, arcs, lever(0.0)).map(Lever::length)
    }

    /// **A disc whose two arcs each state a circle of their own runs to its
    /// middle**, walked either way.
    #[test]
    fn a_disc_of_two_circles_a_hair_apart_runs_to_its_middle() {
        let (a, b) = (circle(0.0, 1.0), circle(1e-10, 1.0 + 1e-10));
        for arcs in [
            [(&a, (0.0, PI)), (&b, (PI, TAU))],
            [(&a, (TAU, PI)), (&b, (PI, 0.0))],
        ] {
            let got = run(&arcs).expect("the loop winds");
            assert!((got - 1.0).abs() < 1e-9, "{got}");
        }
    }

    /// **A tilted cut of a thin rod runs to its middle**: an ellipse a thousand
    /// times as long as it is wide, in two arcs. Red where an arc is told clear
    /// of the middle by its length alone, which passes it many times over.
    #[test]
    fn a_long_ellipses_lid_runs_to_its_middle() {
        let size = geom_core::Size::fixture;
        let (z, x) = (Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0));
        let long = Curve3::ellipse(Point3::origin(), z, size(1.0), size(1e-3), x).unwrap();
        let got = run(&[(&long, (0.0, PI)), (&long, (PI, TAU))]).expect("the loop winds");
        assert!((0.9e-3..=1e-3).contains(&got), "{got}");
    }

    /// **A face between a short arc of a spline and its chord runs from the arc
    /// by what it bows**: a five hundredth of a parabola, whose chord stands
    /// `1e-5` off it. Red, at nothing, where the spline is read in pieces of
    /// the whole of it, each of which bows by more.
    #[test]
    fn a_face_between_a_splines_short_arc_and_its_chord_runs_from_the_arc() {
        let knots = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2);
        let points = [(0.0, 0.0), (0.8, 1.0), (0.0, 2.0)];
        let arc = Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::new(
                knots.unwrap(),
                points.map(|(x, z)| Point3::new(x, 0.0, z)).to_vec(),
                vec![1.0; 3],
            )
            .unwrap(),
        ));
        let span = (0.4975, 0.5025);
        let (a, b) = (arc.eval(span.0), arc.eval(span.1));
        let chord = Curve3::line(a, geom_core::UnitVec3::chord(b - a).0);
        let chord_span = (0.0, (b - a).norm());
        let face = BoundaryStations::of_boundary([(&arc, span), (&chord, chord_span)], []);
        let got = face.run_from_edge(&arc, span).length();
        assert!((0.9e-5..=1.0e-5).contains(&got), "{got:e}");
    }

    /// **A closed spline's lid runs to its middle, from below**: a rounded
    /// square whose sides pass `1` from its middle.
    #[test]
    fn a_closed_splines_lid_runs_toward_its_middle() {
        let corners = [
            (0.0, -1.0),
            (1.0, -1.0),
            (1.0, 1.0),
            (-1.0, 1.0),
            (-1.0, -1.0),
            (0.0, -1.0),
        ];
        let net = geom::NurbsCurve3::new(
            geom_core::spline::KnotVector::clamped(
                vec![0.0, 0.0, 0.0, 1.0, 2.0, 3.0, 4.0, 4.0, 4.0],
                2,
            )
            .unwrap(),
            corners.map(|(x, y)| Point3::new(x, y, 0.0)).to_vec(),
            vec![1.0; 6],
        )
        .unwrap();
        let lid = Curve3::Nurbs(std::sync::Arc::new(net));
        let got = run(&[(&lid, (0.0, 4.0))]).expect("the loop winds");
        assert!((0.8..=1.0).contains(&got), "{got}");
    }

    /// **A loop that does not go round its edge's middle is given no run**: an
    /// arc walked out and back, a lens of two unit circles `1.9` apart, and a
    /// crescent, whose outer circle's middle is in the bite. Each is thinner
    /// than the radius that a disc would run.
    #[test]
    fn a_loop_beside_its_edges_middle_has_no_run() {
        let (unit, far) = (circle(0.0, 1.0), circle(1.9, 1.0));
        assert_eq!(run(&[(&unit, (0.0, 3.0)), (&unit, (3.0, 0.0))]), None);

        let half = 0.95_f64.acos();
        let lens = [(&unit, (-half, half)), (&far, (PI - half, PI + half))];
        assert_eq!(run(&lens), None);

        let bite = circle(0.3, 0.9);
        let (x, y) = (0.28_f64 / 0.6, (1.0 - (0.28_f64 / 0.6).powi(2)).sqrt());
        let (out, back) = (y.atan2(x), y.atan2(x - 0.3));
        let crescent = [(&unit, (out, TAU - out)), (&bite, (TAU - back, back))];
        assert_eq!(run(&crescent), None);
    }

    /// A closed quadratic spline round `corners`.
    fn closed(corners: &[(f64, f64)]) -> Curve3<f64> {
        let n = corners.len();
        let mid = |i: usize| {
            let ((a, b), (c, d)) = (corners[i % n], corners[(i + 1) % n]);
            Point3::new(f64::midpoint(a, c), f64::midpoint(b, d), 0.0)
        };
        let mut points = vec![mid(n - 1)];
        let mut knots = vec![0.0; 3];
        for (i, &(x, y)) in corners.iter().enumerate() {
            points.extend([Point3::new(x, y, 0.0), mid(i)]);
            knots.extend([i as f64 + 1.0; 2]);
        }
        knots.push(n as f64);
        let count = points.len();
        let knots = geom_core::spline::KnotVector::clamped(knots, 2).unwrap();
        let net = geom::NurbsCurve3::new(knots, points, vec![1.0; count]).unwrap();
        Curve3::Nurbs(std::sync::Arc::new(net))
    }

    /// **A lid pinched at a waist runs as far as its lobes are wide, and a lid
    /// a thousand times as long as it is wide runs half its width**, however
    /// little of the loop's length either is.
    ///
    /// Red, with no run, where the line is through the middle of the points or
    /// is read off pieces that are a share of the whole loop.
    #[test]
    fn a_lids_run_is_read_to_a_share_of_itself() {
        for waist in [1e-2, 1e-4, 1e-7] {
            let w = waist / 2.0;
            let lid = closed(&[
                (-1.0, -1.0),
                (-0.1, -1.0),
                (0.0, -w),
                (0.1, -1.0),
                (1.0, -1.0),
                (1.0, 1.0),
                (0.1, 1.0),
                (0.0, w),
                (-0.1, 1.0),
                (-1.0, 1.0),
            ]);
            let got = run(&[(&lid, (0.0, 10.0))]).expect("the loop winds");
            assert!((0.35..0.55).contains(&got), "{waist}: {got}");
        }
        for width in [1e-1, 1e-3] {
            let w = width / 2.0;
            let strip = closed(&[
                (-1.0, -w),
                (0.0, -w),
                (1.0, -w),
                (1.0, w),
                (0.0, w),
                (-1.0, w),
            ]);
            for span in [(0.0, 6.0), (6.0, 0.0)] {
                let got = run(&[(&strip, span)]).expect("the loop winds");
                assert!(
                    (0.9 * w..=w * (1.0 + 1e-9)).contains(&got),
                    "{width}: {got}"
                );
            }
        }
    }

    /// **A loop walked out along a spline and back has no run**, and neither
    /// have no loops at all.
    #[test]
    fn a_loop_out_and_back_has_no_run() {
        let arc = closed(&[(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]);
        assert_eq!(run(&[(&arc, (0.3, 3.1)), (&arc, (3.1, 0.3))]), None);
        assert_eq!(run(&[(&arc, (0.0, 4.0)), (&arc, (4.0, 0.0))]), None);
        assert_eq!(wound_run(&arc, &[], lever(0.0)).map(Lever::length), None);
    }

    /// **A disc with a pinhole beside its rim runs from the rim as a whole one
    /// does**: the turns of its two loops are summed. A run already held as
    /// long is not read again.
    #[test]
    fn a_disc_with_a_pinhole_runs_to_its_middle() {
        let (rim, hole) = (circle(0.0, 1.0), circle(0.99, 1e-3));
        let arcs = [(&rim, (0.0, TAU)), (&hole, (TAU, 0.0))];
        let got = run(&arcs).expect("the loops wind");
        assert!((got - 1.0).abs() < 1e-12, "{got}");
        assert_eq!(wound_run(&rim, &arcs, lever(1.0)).map(Lever::length), None);
    }
}
