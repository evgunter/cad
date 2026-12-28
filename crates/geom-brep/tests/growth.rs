//! **A blend is the one that its edge grows into** (`geom_brep::growth`),
//! read against pairs of analytic supports whose answer is known another
//! way: two crossing cylinders, where the centre's path and its curvature
//! have closed forms at every station, and coaxial pairs, whose whole blend
//! does. Lengths are in metres; the names speak of millimetres.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::f64::consts::{FRAC_PI_4, PI, SQRT_2, TAU};

use geom::Surface;
use geom_brep::SurfaceSide::{self, Inner, Outer};
use geom_brep::growth::{Grown, Growth, GrowthEnd, GrowthRefusal, Stop, Stretch, grow};
use geom_core::test_support::RawEnds;
use geom_core::{Band, CertifiedBounds, Interval, Point3, Real, Tol, Vec3};
use test_utils::fuzz;

const MM: f64 = 1e-3;

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

fn frame<T: Real>(origin: [f64; 3], axis: [f64; 3], u: [f64; 3]) -> geom::Frame<T> {
    let f = T::from_f64;
    let v = |[x, y, z]: [f64; 3]| Vec3::new(f(x), f(y), f(z));
    let [x, y, z] = origin;
    geom::Frame::new(Point3::new(f(x), f(y), f(z)), v(axis), v(u))
}

const X: [f64; 3] = [1.0, 0.0, 0.0];
const Z: [f64; 3] = [0.0, 0.0, 1.0];

fn cylinder<T: geom_core::Decide>(axis: [f64; 3], u: [f64; 3], r: f64) -> Surface<T> {
    Surface::Cylinder {
        frame: frame([0.0; 3], axis, u),
        radius: geom::Radius::fixture(T::from_f64(r), Tol::witness()),
    }
}

fn plane(height: f64) -> Surface<f64> {
    Surface::Plane {
        frame: frame([0.0, 0.0, height], Z, X),
    }
}

/// Two crossing cylinders: `big` about z, `small < big` about x, and their
/// crossing at x > 0 at the angle `th` round the small one, with the way
/// along it there.
struct Crossing {
    big: f64,
    small: f64,
}

/// A hole through a shaft: the ball in the shaft's metal, off the hole.
const HOLE: [SurfaceSide; 2] = [Inner, Outer];
/// A branch on a pipe: the ball outside both.
const TEE: [SurfaceSide; 2] = [Outer, Outer];

impl Crossing {
    fn at(&self, th: f64) -> ([f64; 3], [f64; 3]) {
        let (y, z) = (self.small * th.cos(), self.small * th.sin());
        let x = (self.big * self.big - y * y).sqrt();
        ([x, y, z], [y * z / x, -z, y])
    }

    fn grow<T: CertifiedBounds + geom_core::Decide>(
        &self,
        sides: [SurfaceSide; 2],
        (from, to): (f64, Option<f64>),
        (grown, size): (Grown, f64),
    ) -> Result<Growth, GrowthRefusal> {
        let f = T::from_f64;
        let point = |[x, y, z]: [f64; 3]| Point3::new(f(x), f(y), f(z));
        let (p, [tx, ty, tz]) = self.at(from);
        let turn = to.map_or(TAU, |to| to - from);
        grow::<T>(
            [&cylinder(Z, X, self.big), &cylinder(X, Z, self.small)],
            sides,
            Stretch {
                from: point(p),
                toward: Vec3::new(f(tx), f(ty), f(tz)),
                to: to.map(|to| point(self.at(to).0)),
            },
            turn * self.small,
            (grown, f(size)),
            band(),
        )
    }

    /// The ball of radius `r` at `th`: its chord and its room before the
    /// fold, from the offsets' own crossing. `None` where they do not
    /// cross.
    fn ball(&self, sides: [SurfaceSide; 2], r: f64, th: f64) -> Option<(f64, f64)> {
        let off = |s, a: f64| if s == Outer { a + r } else { a - r };
        let (a, b) = (off(sides[0], self.big), off(sides[1], self.small));
        // c = (√(a² − y²), y, z), (y, z) on the circle of radius b.
        let (s, c) = th.sin_cos();
        let (y, z) = (b * c, b * s);
        let x2 = a * a - y * y;
        if x2 <= 0.0 {
            return None;
        }
        let x = x2.sqrt();
        let (y1, z1, y2, z2) = (-z, y, -y, -z);
        let x1 = -y * y1 / x;
        let x2 = -(y1 * y1 + y * y2 + x1 * x1) / x;
        let (d1, d2) = ([x1, y1, z1], [x2, y2, z2]);
        let dot = |u: [f64; 3], v: [f64; 3]| u[0] * v[0] + u[1] * v[1] + u[2] * v[2];
        let speed = dot(d1, d1);
        let along = dot(d1, d2) / speed;
        let bend = [0, 1, 2].map(|i| (d2[i] - along * d1[i]) / speed);
        // From the centre to each contact.
        let out = |s| if s == Outer { -1.0 } else { 1.0 };
        let to = [
            [x, y, 0.0].map(|v| v * out(sides[0]) / a),
            [0.0, y, z].map(|v| v * out(sides[1]) / b),
        ];
        let apart = [0, 1, 2].map(|i| r * (to[0][i] - to[1][i]));
        // The hardest bend toward the arc between them, over the arc.
        let across = dot(to[0], to[1]).clamp(-1.0, 1.0).acos();
        let hardest = (0..=400)
            .map(|i| {
                let w = f64::from(i) / 400.0;
                let (p, q) = (((1.0 - w) * across).sin(), (w * across).sin());
                let d = [0, 1, 2].map(|i| (p * to[0][i] + q * to[1][i]) / across.sin());
                dot(bend, d)
            })
            .fold(f64::NEG_INFINITY, f64::max);
        Some((dot(apart, apart).sqrt(), (1.0 - r * hardest) * r))
    }

    /// The least of [`Self::ball`] from `from` to `to`, by samples: at or a
    /// little above the true least.
    fn least(&self, sides: [SurfaceSide; 2], r: f64, (from, to): (f64, f64)) -> (f64, f64) {
        (0..=4000)
            .map(|i| from + (to - from) * f64::from(i) / 4000.0)
            .map(|th| self.ball(sides, r, th).unwrap())
            .fold((f64::INFINITY, f64::INFINITY), |a, b| {
                (a.0.min(b.0), a.1.min(b.1))
            })
    }
}

/// `x` encloses a least that samples put at `sampled` or a little below.
fn holds_sampled(what: &str, x: Interval, sampled: f64, size: f64) {
    let (lo, hi) = (x.lo(), x.hi());
    assert!(
        lo <= sampled && sampled <= hi + 1e-3 * size,
        "{what} at size {size}: [{lo}, {hi}] against the sampled least {sampled}"
    );
    // The enclosure narrows until it says something of the size.
    assert!(
        hi - lo < size / 8.0 || lo > 0.0 || hi < 0.0,
        "{what} at size {size}: [{lo}, {hi}] is too wide to read"
    );
}

fn stop(answer: Result<Growth, GrowthRefusal>) -> Stop {
    match answer {
        Err(GrowthRefusal::Stops(stop)) => stop,
        other => panic!("expected the growth to stop: {other:?}"),
    }
}

/// The growth stops at `limit` and is told to: proved to just short of it
/// and refuted past it.
#[track_caller]
fn stops_at(answer: Result<Growth, GrowthRefusal>, kind: GrowthEnd, limit: f64) -> Stop {
    let stop = stop(answer);
    assert_eq!(stop.kind, kind, "{stop:?}");
    assert!(
        stop.is_first()
            && stop.grown <= limit * (1.0 + 1e-12)
            && limit * (1.0 - 1e-12) <= stop.limit
            && stop.limit - stop.grown < limit / 200.0,
        "the stop at {limit} is told as {stop:?}"
    );
    stop
}

/// **A 4 mm ball at a 3 mm hole in a 10 mm shaft does not fit, though every
/// reading at 4 mm alone passes**: the growth is caught at (10 − 3)/2.
#[test]
fn a_ball_caught_between_the_hole_and_the_shaft_stops_at_half_the_wall() {
    let hole = Crossing {
        big: 10.0 * MM,
        small: 3.0 * MM,
    };
    let answer = hole.grow::<f64>(HOLE, (0.3, None), (Grown::Ball, 4.0 * MM));
    let stop = stops_at(answer, GrowthEnd::BallDoesNotFit, 3.5 * MM);
    // Where the ring is thinnest: across, halfway between the walls.
    let [x, y, z] = [stop.at.x, stop.at.y, stop.at.z];
    assert!(
        x.abs() < 0.05 * MM && z.abs() < 0.05 * MM && (y.abs() - 6.5 * MM).abs() < 0.05 * MM,
        "caught at {:?}",
        stop.at
    );
}

/// The same with a hole nearly as wide as the shaft and a ball of 1.
#[test]
fn a_ball_caught_beside_a_wide_hole_stops_at_half_the_wall() {
    let hole = Crossing {
        big: 10.0 * MM,
        small: 8.5 * MM,
    };
    let answer = hole.grow::<f64>(HOLE, (0.3, None), (Grown::Ball, MM));
    stops_at(answer, GrowthEnd::BallDoesNotFit, 0.75 * MM);
}

/// The fold at a hole's rim begins between 3.0 and 3.1 mm, well short of
/// where the ball is caught, so a 3.4 mm ball grows and its band folds.
#[test]
fn the_band_at_a_holes_rim_folds_before_the_ball_is_caught() {
    let hole = Crossing {
        big: 10.0 * MM,
        small: 3.0 * MM,
    };
    for (r, folds) in [(3.0, false), (3.1, true), (3.4, true)] {
        let r = r * MM;
        let growth = hole
            .grow::<f64>(HOLE, (0.3, None), (Grown::Ball, r))
            .unwrap();
        let (chord, fold) = hole.least(HOLE, r, (0.0, TAU));
        holds_sampled("chord", growth.chord().least, chord, r);
        holds_sampled("fold", growth.fold().least, fold, r);
        assert!(growth.chord().least.lo() > 0.0);
        if folds {
            assert!(growth.fold().least.hi() < 0.0, "{r}: {:?}", growth.fold());
        } else {
            assert!(growth.fold().least.lo() > 0.0, "{r}: {:?}", growth.fold());
        }
    }
}

/// The band's fold is told to a width a hair short of where the ball is caught,
/// where the path turns on itself.
#[test]
fn a_fold_beside_the_stop_is_told_to_a_width() {
    let hole = HOLE_IN_SHAFT;
    for r in [3.495 * MM, 3.4989 * MM] {
        let growth = hole.grow::<f64>(HOLE, (0.3, None), (Grown::Ball, r));
        // A tolerance this coarse has the stop within its band.
        if 3.5 * MM - r <= band().escalate() {
            stops_at(growth, GrowthEnd::BallDoesNotFit, 3.5 * MM);
            continue;
        }
        let fold = growth.unwrap().fold().least;
        let (_, sampled) = hole.least(HOLE, r, (0.0, TAU));
        assert!(
            fold.lo() <= sampled && sampled <= fold.hi() + 1e-3 * r && fold.hi() - fold.lo() < r,
            "{fold:?} against {sampled}"
        );
    }
}

/// **A 1 mm fillet where a 6 mm branch meets a 10 mm pipe is valid.**
#[test]
fn a_fillet_at_a_tee_is_valid() {
    let tee = Crossing {
        big: 10.0 * MM,
        small: 6.0 * MM,
    };
    let growth = tee
        .grow::<f64>(TEE, (0.3, None), (Grown::Ball, MM))
        .unwrap();
    let (chord, fold) = tee.least(TEE, MM, (0.0, TAU));
    holds_sampled("chord", growth.chord().least, chord, MM);
    holds_sampled("fold", growth.fold().least, fold, MM);
    assert!(growth.chord().least.lo() > 0.0 && growth.fold().least.lo() > 0.0);
}

/// Whether the box holds the point, to rounding.
fn inside(b: Point3<Interval>, p: [f64; 3]) -> bool {
    [b.x, b.y, b.z]
        .iter()
        .zip(p)
        .all(|(b, p)| b.lo() <= p + 1e-12 && p <= b.hi() + 1e-12)
}

/// The branch witness holds what it says: every ball of the blend, and of an
/// open edge none past its ends.
#[test]
fn the_witness_holds_every_ball_of_the_edge_and_no_other() {
    let tee = Crossing {
        big: 10.0 * MM,
        small: 6.0 * MM,
    };
    let half = (0.3, 3.6);
    let whole = tee.grow::<f64>(TEE, (0.3, None), (Grown::Ball, MM));
    let whole = whole.unwrap();
    let part = tee.grow::<f64>(TEE, (0.3, Some(3.6)), (Grown::Ball, MM));
    let part = part.unwrap();
    for i in 0..64 {
        let th = TAU * f64::from(i) / 64.0;
        let (s, c) = th.sin_cos();
        let (a, b) = (11.0 * MM, 7.0 * MM);
        let (y, z) = (b * c, b * s);
        let centre = [(a * a - y * y).sqrt(), y, z];
        let feet = [
            [centre[0] * 10.0 / 11.0, y * 10.0 / 11.0, z],
            [centre[0], 6.0 * MM * c, 6.0 * MM * s],
        ];
        let held = |g: &Growth| {
            g.sections().iter().any(|s| {
                inside(s.center, centre)
                    && inside(s.contacts[0], feet[0])
                    && inside(s.contacts[1], feet[1])
            })
        };
        assert!(held(&whole), "no section holds the ball at {th}");
        // The growth moves the ends' stations, by far less than this here.
        if half.0 + 0.15 < th && th < half.1 - 0.15 {
            assert!(held(&part), "no section holds the ball at {th}");
        } else if th < half.0 - 0.15 || half.1 + 0.15 < th {
            assert!(!held(&part), "a section goes past the end to {th}");
        }
    }
}

/// **No station is left out where a round edge closes**: the first cell is read
/// from where the last one runs into it, which is before the place that the walk
/// set out from.
#[test]
fn the_witness_holds_the_balls_beside_a_round_edges_start() {
    let hole = Crossing {
        big: 10.0 * MM,
        small: 2.0 * MM,
    };
    let r = 1.6 * MM;
    for from in [0.05, 1.1, 2.15] {
        let growth = hole.grow::<f64>(HOLE, (from, None), (Grown::Ball, r));
        let growth = growth.unwrap();
        for i in 0..400 {
            let th = from - 5e-4 * f64::from(i);
            let (y, z) = ((hole.small + r) * th.cos(), (hole.small + r) * th.sin());
            let centre = [((hole.big - r).powi(2) - y * y).sqrt(), y, z];
            assert!(
                growth.sections().iter().any(|s| inside(s.center, centre)),
                "from {from}: no section holds the ball at {th}"
            );
        }
    }
}

const HOLE_IN_SHAFT: Crossing = Crossing {
    big: 10.0 * MM,
    small: 3.0 * MM,
};

/// Half of a hole's rim is judged as the whole rim is where the two share
/// what decides.
#[test]
fn an_open_edge_is_judged_over_its_own_stretch() {
    let hole = HOLE_IN_SHAFT;
    let half = (0.3, Some(3.6));
    let growth = hole.grow::<f64>(HOLE, half, (Grown::Ball, MM)).unwrap();
    let (chord, fold) = hole.least(HOLE, MM, (0.3, 3.6));
    holds_sampled("chord", growth.chord().least, chord, MM);
    holds_sampled("fold", growth.fold().least, fold, MM);
    // The thinnest place, at a half turn, is on it.
    let answer = hole.grow::<f64>(HOLE, half, (Grown::Ball, 4.0 * MM));
    let stop = stops_at(answer, GrowthEnd::BallDoesNotFit, 3.5 * MM);
    assert!(stop.at.y < 0.0, "caught at {:?}", stop.at);
}

/// **What lies past an open edge's end decides nothing.** The rim folds at
/// its thinnest places, at no turn and at a half; an edge that stops just
/// short of both does not, and has the room that its own stations leave.
#[test]
fn a_fold_past_an_open_edges_end_is_not_the_edges() {
    let hole = HOLE_IN_SHAFT;
    let r = 3.2 * MM;
    let (from, to) = (0.0447, PI - 0.0447);
    let open = hole.grow::<f64>(HOLE, (from, Some(to)), (Grown::Ball, r));
    let fold = open.unwrap().fold().least;
    // The growth carries the ends' stations a little farther in, so the
    // least over the stations it set out from is no more than the band's.
    let (_, at_the_ends) = hole.least(HOLE, r, (from, to));
    let (_, inner) = hole.least(HOLE, r, (from + 0.2, to - 0.2));
    assert!(
        fold.lo() > 0.0 && fold.lo() > at_the_ends - 1e-3 * r && fold.hi() < inner,
        "{fold:?} between {at_the_ends} and {inner}"
    );
    let whole = hole.grow::<f64>(HOLE, (from, None), (Grown::Ball, r));
    assert!(whole.unwrap().fold().least.hi() < 0.0);
}

/// **A stop that is past an open edge's end is not the edge's.** Each of
/// these leaves the thinnest place out, where the whole rim's ball is caught
/// at 3.5, and one of them by a hair: balls of more than that grow from it,
/// and it is told so at every size. The path round the edge's end is of
/// sizes that the growth had passed before.
#[test]
fn a_stop_past_an_open_edges_end_is_not_the_edges() {
    let hole = HOLE_IN_SHAFT;
    for (from, to) in [(0.0076, 0.7267), (0.05 * TAU, 0.45 * TAU)] {
        for r in [3.6, 3.8, 4.0, 4.2] {
            let answer = hole.grow::<f64>(HOLE, (from, Some(to)), (Grown::Ball, r * MM));
            assert!(answer.is_ok(), "{r} from {from} to {to}: {answer:?}");
        }
    }
}

/// An edge that is all but a hair of a whole loop is walked the long way
/// round: its end lies just behind its start.
#[test]
fn an_edge_that_is_nearly_a_loop_goes_the_long_way_round() {
    let hole = HOLE_IN_SHAFT;
    let (from, to) = (1.02, 1.0 + TAU);
    for grown in [Grown::Ball, Grown::Flat] {
        let growth = hole.grow::<f64>(HOLE, (from, Some(to)), (grown, MM));
        let whole = hole.grow::<f64>(HOLE, (from, None), (grown, MM));
        let (part, whole) = (growth.unwrap(), whole.unwrap());
        // The least fold is at the thin places, across from the gap.
        let (a, b) = (part.fold().least, whole.fold().least);
        assert!(a.lo() <= b.hi() && b.lo() <= a.hi(), "{a:?} {b:?}");
        assert!(part.sections().len() > 8);
    }
}

/// The farthest that a hole's wall lets a flat's foot go on the shaft from
/// the station `th`: the far side of the shaft's section square to the edge.
fn far_side(hole: &Crossing, th: f64) -> f64 {
    let ([x, y, z], [tx, ty, tz]) = hole.at(th);
    let far = |i: i32| {
        let (s, c) = (TAU * f64::from(i) / 200_000.0).sin_cos();
        let (px, py) = (hole.big * c, hole.big * s);
        let pz = z - ((px - x) * tx + (py - y) * ty) / tz;
        (px - x).hypot(py - y).hypot(pz - z)
    };
    (0..200_000).map(far).fold(0.0, f64::max)
}

/// The shaft's section grows longer away from the thin places, so an edge
/// that leaves them out has room for a longer flat, up to what the section
/// at its own end allows.
#[test]
fn a_flat_on_an_open_edge_runs_out_at_the_edges_own_end() {
    let hole = HOLE_IN_SHAFT;
    let (from, to) = (1.0494, 0.5 * PI - 0.05);
    let limit = far_side(&hole, from);
    assert!((limit - 23.29 * MM).abs() < 0.01 * MM, "{limit}");
    let ask = |d: f64| hole.grow::<f64>(HOLE, (from, Some(to)), (Grown::Flat, d));
    ask(0.99 * limit).unwrap();
    // The hole's own section there is as long as the shaft's, so either may
    // be told.
    let stop = stop(ask(1.04 * limit));
    assert!(
        matches!(stop.kind, GrowthEnd::FootRunsOut { .. }),
        "{stop:?}"
    );
    let stop = stops_at(Err(GrowthRefusal::Stops(stop)), stop.kind, limit);
    let ([x, y, z], _) = hole.at(from);
    let off = (stop.at.x - x).hypot(stop.at.y - y).hypot(stop.at.z - z);
    assert!(off < 0.3 * MM, "{stop:?}");
}

/// Balls on short open edges grow to exactly the size they are asked for.
#[test]
fn a_ball_on_a_short_open_edge_grows_to_the_size_asked_for() {
    let tee = Crossing {
        big: 10.0 * MM,
        small: 5.0 * MM,
    };
    for from in [0.2, 1.0, 2.3] {
        let to = from + 1.6;
        for r in [0.1, 0.5, 1.0, 2.0] {
            let r = r * MM;
            let ball = tee.grow::<f64>(TEE, (from, Some(to)), (Grown::Ball, r));
            let ball = ball.unwrap();
            assert!(ball.chord().least.lo() > 0.0 && ball.fold().least.lo() > 0.0);
        }
    }
}

/// **The stop told is the first**, though a farther one is there to find: a
/// hole off the shaft's axis is caught on its thin side, at half of the wall
/// there, long before it is on the other.
#[test]
fn a_hole_off_the_axis_stops_at_its_thin_side() {
    let big = 10.0 * MM;
    for (small, off, asked) in [(5.702, 0.752, 5.56), (3.0, 2.0, 4.4), (4.0, -1.5, 2.4)] {
        let (small, off) = (small * MM, off * MM);
        let first = 0.5 * (big - small - off.abs());
        let bore = Surface::Cylinder {
            frame: frame([0.0, off, 0.0], X, Z),
            radius: geom::Radius::fixture(small, Tol::witness()),
        };
        let y = off + small * 0.3f64.cos();
        let from = Point3::new((big * big - y * y).sqrt(), y, small * 0.3f64.sin());
        let toward = Vec3::new(
            y * small * 0.3f64.sin() / from.x,
            -small * 0.3f64.sin(),
            small * 0.3f64.cos(),
        );
        let ask = |r: f64| {
            let edge = Stretch {
                from,
                toward,
                to: None,
            };
            let supports = [&cylinder(Z, X, big), &bore];
            grow::<f64>(supports, HOLE, edge, TAU * small, (Grown::Ball, r), band())
        };
        let stop = stops_at(ask(asked * MM), GrowthEnd::BallDoesNotFit, first);
        assert!(stop.at.y * off > 0.0, "{stop:?}");
        ask(0.98 * first).unwrap();
    }
}

/// **Two feet that meet stop a flat**, and it is not taken up again on the
/// other side of there. Two round walls make a lens, whose far tip both feet
/// come to at once.
#[test]
fn a_flat_stops_where_its_two_feet_meet() {
    let (r, apart) = (10.0 * MM, 18.0 * MM);
    let tip = (r * r - 0.25 * apart * apart).sqrt();
    let wall = |x: f64| Surface::Cylinder {
        frame: frame([x, 0.0, 0.0], Z, X),
        radius: geom::Radius::fixture(r, Tol::witness()),
    };
    let ask = |d: f64| {
        let edge = Stretch {
            from: Point3::new(0.0, -tip, 0.0),
            toward: Vec3::new(0.0, 0.0, 1.0),
            to: Some(Point3::new(0.0, -tip, 5.0 * MM)),
        };
        let supports = [&wall(-0.5 * apart), &wall(0.5 * apart)];
        grow::<f64>(
            supports,
            [Inner, Inner],
            edge,
            5.0 * MM,
            (Grown::Flat, d),
            band(),
        )
    };
    // The tip is 8.718 across.
    let across = 2.0 * tip;
    let below = ask(0.97 * across).unwrap().chord().least;
    assert!(below.lo() > 0.0 && below.hi() < 0.1 * across, "{below:?}");
    ask(0.995 * across).unwrap();
    for d in [9.0 * MM, 12.0 * MM] {
        stops_at(ask(d), GrowthEnd::ContactsMeet, across);
    }
}

/// The same round a closed edge: the ring that a bore leaves of a ball. Its
/// flat's foot on the bore comes to the other rim as its foot on the ball
/// does.
#[test]
fn a_flat_on_a_bored_ball_stops_at_the_other_rim() {
    let (bore, high) = (5.0 * MM, 6.0 * MM);
    let ball = Surface::Sphere {
        frame: frame([0.0; 3], Z, X),
        radius: geom::Radius::fixture(bore.hypot(0.5 * high), Tol::witness()),
    };
    let ask = |d: f64| {
        about_z(
            [ball.clone(), cylinder(Z, X, bore)],
            HOLE,
            (bore, 0.5 * high),
            (Grown::Flat, d),
        )
    };
    let near = ask(0.95 * high).unwrap().chord().least;
    assert!(near.lo() > 0.0, "{near:?}");
    for d in [6.6 * MM, 9.0 * MM] {
        stops_at(ask(d), GrowthEnd::ContactsMeet, high);
    }
}

/// A ball outside a cone and on the floor it stands on rests on the cone as
/// far up as its apex and no farther.
#[test]
fn a_ball_beside_a_cone_rests_on_it_short_of_its_apex() {
    let cone = Surface::Cone {
        frame: frame([0.0, 0.0, 10.0 * MM], [0.0, 0.0, -1.0], X),
        half_angle: geom::HalfAngle::fixture(FRAC_PI_4),
    };
    let ask = |r: f64| {
        about_z(
            [cone.clone(), plane(0.0)],
            TEE,
            (10.0 * MM, 0.0),
            (Grown::Ball, r),
        )
    };
    // The contact is `r·tan(22.5°)` up a side of `10·√2`.
    let last = 10.0 * SQRT_2 * MM / (0.5 * FRAC_PI_4).tan();
    ask(0.9 * last).unwrap();
    assert!(ask(1.1 * last).is_err());
}

/// **A support's own radius is told as a size that no ball goes past, and
/// not as where this one stops**: in a ring of tube 3 cut 1 below its middle
/// the ball is caught at 2, along a whole circle at once, which the reading
/// does not settle.
#[test]
fn a_bore_is_told_as_a_ceiling() {
    let answer = in_a_tube(3.1 * MM);
    let stop = stop(answer);
    assert_eq!(stop.kind, GrowthEnd::Headroom { support: 0 });
    assert!(!stop.is_first(), "{stop:?}");
    assert!(
        stop.limit >= 3.0 * MM && stop.limit < 3.0001 * MM,
        "{stop:?}"
    );
    assert!(stop.grown <= 2.0 * MM && stop.grown > 1.9 * MM, "{stop:?}");
}

/// **A support's own radius a little past the size asked for is told**, where the
/// growth is asked to go on past it: a pin of 1.542 in a ring, whose ball fills
/// it at once along its whole axis.
#[test]
fn a_bore_within_the_band_past_the_size_is_the_stop() {
    let (ring, tube, pin) = (8.44 * MM, 3.376 * MM, 1.54218 * MM);
    let round = Surface::Torus {
        frame: frame([0.0; 3], Z, X),
        ring: geom::RingTorus::fixture(ring, tube, Tol::witness()),
    };
    let at = |th: f64| {
        let (y, z) = (pin * th.cos(), pin * th.sin());
        let out = ring + (tube * tube - z * z).sqrt();
        let x = (out * out - y * y).sqrt();
        let out_z = -z / (tube * tube - z * z).sqrt();
        // How it moves for each unit of `th`.
        let (dy, dz) = (-z, y);
        [[x, y, z], [(out * out_z * dz - y * dy) / x, dy, dz]]
    };
    let [p, v] = at(0.3);
    let edge = Stretch {
        from: Point3::new(p[0], p[1], p[2]),
        toward: Vec3::new(v[0], v[1], v[2]),
        to: None,
    };
    let asked = pin - 0.5 * band().escalate();
    let answer = grow::<f64>(
        [&round, &cylinder(X, Z, pin)],
        [Outer, Inner],
        edge,
        TAU * pin,
        (Grown::Ball, asked),
        band(),
    );
    let stop = stops_at(answer, GrowthEnd::Headroom { support: 1 }, pin);
    assert!(
        stop.margin(Interval::from_bounds(asked, asked)).lo() > 0.0,
        "{stop:?}"
    );
}

/// **Asking for more proves no less.** Past the shaft's own radius, a ceiling far
/// over what this slanted hole's rim is proved to, the growth is followed as far
/// as it is for a size under it.
#[test]
fn a_far_ceiling_does_not_cut_the_growth_short() {
    let (big, small) = (10.0 * MM, 3.0 * MM);
    let (sin, cos) = 69.0f64.to_radians().sin_cos();
    let bore = Surface::Cylinder {
        frame: frame([0.0; 3], [cos, 0.0, sin], [-sin, 0.0, cos]),
        radius: geom::Radius::fixture(small, Tol::witness()),
    };
    // On the bore at `th` round it, where it leaves the shaft.
    let (s, c) = 0.3f64.sin_cos();
    let (y, up) = (small * c, small * s);
    let x = (big * big - y * y).sqrt();
    let along = (x + up * sin) / cos;
    let (dy, dup) = (-up, y);
    let dx = -y * dy / x;
    let edge = Stretch {
        from: Point3::new(x, y, along * sin + up * cos),
        toward: Vec3::new(dx, dy, (dx + dup * sin) / cos * sin + dup * cos),
        to: None,
    };
    let answer = grow::<f64>(
        [&cylinder(Z, X, big), &bore],
        HOLE,
        edge,
        TAU * small / cos,
        (Grown::Ball, 10.5 * MM),
        band(),
    );
    let stop = stop(answer);
    assert!(!stop.is_first() && stop.grown > 1.4 * MM, "{stop:?}");
}

/// A round edge's last cell is not cut to meet its first: these come round
/// with one cell many times the other, at exactly the size asked for.
#[test]
fn a_round_edge_closes_whatever_its_first_and_last_cells() {
    let (big, small, r) = (12.4458 * MM, 2.7577 * MM, 3.5822 * MM);
    let hole = Crossing { big, small };
    for i in 0..12 {
        let from = (TAU * f64::from(i) / 12.0 + 0.05, None);
        hole.grow::<f64>(HOLE, from, (Grown::Ball, r)).unwrap();
    }
}

/// A family of holes and branches: each ball that fits agrees with the
/// crossing's own closed form at every station, and each that does not
/// stops at half the wall.
#[test]
fn crossing_cylinders_agree_with_their_closed_form() {
    let mut rng = fuzz::start("growth_crossing_cylinders");
    for _ in 0..fuzz::scaled(2) {
        let big = rng.range(5.0, 20.0) * MM;
        let small = big * rng.range(0.2, 0.7);
        let pair = Crossing { big, small };
        let from = (rng.range(0.0, TAU), None);
        let r = small * rng.range(0.05, 0.4);
        let growth = pair.grow::<f64>(TEE, from, (Grown::Ball, r)).unwrap();
        let (chord, fold) = pair.least(TEE, r, (0.0, TAU));
        holds_sampled("tee chord", growth.chord().least, chord, r);
        holds_sampled("tee fold", growth.fold().least, fold, r);
        let caught = 0.5 * (big - small);
        let r = caught * rng.range(0.1, 0.8);
        let growth = pair.grow::<f64>(HOLE, from, (Grown::Ball, r)).unwrap();
        let (chord, fold) = pair.least(HOLE, r, (0.0, TAU));
        holds_sampled("hole chord", growth.chord().least, chord, r);
        holds_sampled("hole fold", growth.fold().least, fold, r);
        let over = caught * rng.range(1.05, 1.5);
        let answer = pair.grow::<f64>(HOLE, from, (Grown::Ball, over));
        stops_at(answer, GrowthEnd::BallDoesNotFit, caught);
    }
}

/// A closed rim about z through `(x, 0, z)`.
fn about_z(
    supports: [Surface<f64>; 2],
    sides: [SurfaceSide; 2],
    (x, z): (f64, f64),
    ask: (Grown, f64),
) -> Result<Growth, GrowthRefusal> {
    grow(
        [&supports[0], &supports[1]],
        sides,
        Stretch {
            from: Point3::new(x, 0.0, z),
            toward: Vec3::new(0.0, 1.0, 0.0),
            to: None,
        },
        TAU * x,
        ask,
        band(),
    )
}

/// As [`encloses`], of a flat's margin, which is narrowed less: decided on
/// its side of nought, and within a half of the size.
#[track_caller]
fn decides(what: &str, x: Interval, exact: f64, size: f64) {
    let slack = 1e-9 * size;
    assert!(
        x.lo() <= exact + slack && exact - slack <= x.hi(),
        "{what} at size {size}: [{}, {}] against {exact}",
        x.lo(),
        x.hi()
    );
    assert!(
        x.lo() > 0.0 && x.hi() - x.lo() < size / 2.0 && x.hi() <= exact + 1e-3 * size,
        "{what} at size {size}: [{}, {}] says too little of {exact}",
        x.lo(),
        x.hi()
    );
}

#[track_caller]
fn encloses(what: &str, x: Interval, exact: f64, size: f64) {
    let slack = 1e-9 * size;
    assert!(
        x.lo() <= exact + slack && exact - slack <= x.hi() && x.hi() - x.lo() < size / 8.0,
        "{what} at size {size}: [{}, {}] against {exact}",
        x.lo(),
        x.hi()
    );
}

/// A post's rims, where the ball's centre runs a circle: at the free end
/// (`R − r` about the axis, bending away from the band's own arc) and at
/// the foot (`R + r`, bending toward it).
#[test]
fn a_posts_rims_agree_with_their_closed_forms() {
    let mut rng = fuzz::start("growth_post_rims");
    for _ in 0..fuzz::scaled(3) {
        let big = rng.range(2.0, 30.0) * MM;
        let post = || [cylinder(Z, X, big), plane(0.0)];
        let r = big * rng.range(0.05, 0.9);
        let end = about_z(post(), HOLE, (big, 0.0), (Grown::Ball, r)).unwrap();
        encloses("end chord", end.chord().least, r * SQRT_2, r);
        encloses("end fold", end.fold().least, r, r);
        let foot = about_z(post(), TEE, (big, 0.0), (Grown::Ball, r)).unwrap();
        encloses("foot chord", foot.chord().least, r * SQRT_2, r);
        encloses("foot fold", foot.fold().least, r * big / (big + r), r);
        let over = about_z(post(), HOLE, (big, 0.0), (Grown::Ball, big * 1.1));
        stops_at(over, GrowthEnd::Headroom { support: 0 }, big);
        // A flat's strip runs in from the edge at the end, and out from it
        // at the foot.
        let end = about_z(post(), HOLE, (big, 0.0), (Grown::Flat, r)).unwrap();
        decides("end flat chord", end.chord().least, r * SQRT_2, r);
        decides("end flat fold", end.fold().least, r * (1.0 - r / big), r);
        let foot = about_z(post(), TEE, (big, 0.0), (Grown::Flat, r)).unwrap();
        decides("foot flat chord", foot.chord().least, r * SQRT_2, r);
        decides("foot flat fold", foot.fold().least, r, r);
    }
}

/// **What a support does beyond its edge stops nothing.** A post of radius
/// 2 turns at its top into a round of 0.6, 10 to 40 degrees off smooth, so
/// the wedge lies inside both, and the round's circle crosses the post's
/// line again below the edge, where neither has a face to blend. Flats of
/// setbacks on both sides of that second crossing grow, their feet at the
/// setback along each trace, and so do balls.
#[test]
fn a_gentle_crest_is_judged_on_its_faces_and_not_beyond_its_edge() {
    let (big, r) = (2.0 * MM, 0.6 * MM);
    for off in [10.0f64, 20.0, 40.0] {
        let (sin, cos) = off.to_radians().sin_cos();
        // The round's centre, in the half plane (distance from the axis,
        // height); the edge is at (big, 0).
        let (cx, cz) = (big - r * cos, -r * sin);
        let crest = || {
            let round = Surface::Torus {
                frame: frame([0.0, 0.0, cz], Z, X),
                ring: geom::RingTorus::fixture(cx, r, Tol::witness()),
            };
            [cylinder(Z, X, big), round]
        };
        let sides = [Inner, Inner];
        let again = 2.0 * r * sin;
        for d in [0.5 * again, 0.95 * again, 1.5 * again, 0.5 * MM] {
            let answer = about_z(crest(), sides, (big, 0.0), (Grown::Flat, d));
            // A foot this near the round's own diameter is a limit of the
            // reading (`work/canal/a-shallow-crests-growth-is-undecided.md`).
            if d > 1.9 * r {
                undecided(answer, d);
                continue;
            }
            let flat = answer.unwrap();
            let turned = off.to_radians() + 2.0 * (0.5 * d / r).asin();
            let feet = [[big, -d], [cx + r * turned.cos(), cz + r * turned.sin()]];
            let chord = (feet[0][0] - feet[1][0]).hypot(feet[0][1] - feet[1][1]);
            decides("crest flat chord", flat.chord().least, chord, d);
            let fold = d * (feet[1][0] / big).min(1.0);
            decides("crest flat fold", flat.fold().least, fold, d);
        }
        // The ball is caught at r(1 + cos)/2, between the post's side and
        // the round's far one.
        for share in [0.3, 0.9] {
            let rho = share * 0.5 * r * (1.0 + cos);
            let answer = about_z(crest(), sides, (big, 0.0), (Grown::Ball, rho));
            // So is a ball in the shallowest wedge, and one nearly caught in
            // the next (the same row).
            if off < 15.0 || (off < 30.0 && share > 0.8) {
                undecided(answer, rho);
                continue;
            }
            let ball = answer.unwrap();
            let (x, left) = (big - rho, r - rho);
            let out = (x - cx) / left;
            let z = cz + left * (1.0 - out * out).sqrt();
            let foot = [cx + r * out, cz + r * (1.0 - out * out).sqrt()];
            let chord = (big - foot[0]).hypot(z - foot[1]);
            encloses("crest ball chord", ball.chord().least, chord, rho);
            let fold = rho * (1.0 + rho * out / x);
            encloses("crest ball fold", ball.fold().least, fold, rho);
        }
    }
}

/// The reading stops short of `size`, and refutes nothing.
#[track_caller]
fn undecided(answer: Result<Growth, GrowthRefusal>, size: f64) {
    match answer {
        Err(GrowthRefusal::Undecided { grown, .. }) => assert!(grown < size, "{grown}"),
        other => panic!("expected the reading to stop short of {size}: {other:?}"),
    }
}

/// A branch and a hole nearly as wide as what they cross, where the walls
/// come within 0.1 rad of tangent at the shallowest station: a ball and a
/// flat are still decided at both.
#[test]
fn crossing_cylinders_are_decided_down_to_a_shallow_angle() {
    let pair = Crossing {
        big: 10.0 * MM,
        small: 10.0 * MM * 0.1f64.cos(),
    };
    let half_caught = 0.25 * (pair.big - pair.small);
    for (sides, r) in [(TEE, MM), (HOLE, half_caught)] {
        let ball = pair.grow::<f64>(sides, (0.3, None), (Grown::Ball, r));
        let ball = ball.unwrap();
        let (chord, fold) = pair.least(sides, r, (0.0, TAU));
        holds_sampled("shallow chord", ball.chord().least, chord, r);
        holds_sampled("shallow fold", ball.fold().least, fold, r);
        let flat = pair.grow::<f64>(sides, (0.3, None), (Grown::Flat, r));
        assert!(flat.unwrap().chord().least.lo() > 0.0);
    }
}

/// A ball in the cap of a sphere is caught halfway up it, and one in a cone
/// at its apex, where it touches the whole of a circle.
#[test]
fn a_cap_and_a_cone_stop_the_ball_at_their_closed_forms() {
    let sphere = Surface::Sphere {
        frame: frame([0.0; 3], Z, X),
        radius: geom::Radius::fixture(10.0 * MM, Tol::witness()),
    };
    let rim = ((96.0f64).sqrt() * MM, 2.0 * MM);
    let cap = |r: f64| {
        about_z(
            [sphere.clone(), plane(2.0 * MM)],
            HOLE,
            rim,
            (Grown::Ball, r * MM),
        )
    };
    cap(3.0).unwrap();
    stops_at(cap(4.5), GrowthEnd::BallDoesNotFit, 4.0 * MM);
    let cone = Surface::Cone {
        frame: frame([0.0, 0.0, 10.0 * MM], [0.0, 0.0, -1.0], X),
        half_angle: geom::HalfAngle::fixture(FRAC_PI_4),
    };
    let in_cone = |r: f64| {
        about_z(
            [cone.clone(), plane(0.0)],
            HOLE,
            (10.0 * MM, 0.0),
            (Grown::Ball, r * MM),
        )
    };
    in_cone(4.0).unwrap();
    // Within a hundredth of the stop, whatever the tolerance.
    in_cone(4.1).unwrap();
    stops_at(
        in_cone(4.5),
        GrowthEnd::Headroom { support: 0 },
        10.0 * MM / (1.0 + SQRT_2),
    );
}

/// A flat at the hole's rim is judged by its feet, square to the edge. At
/// the hole's thin sides one goes straight along the hole and the other
/// round the shaft, and both come to the hole's far mouth together, where
/// the shaft itself still reaches farther.
#[test]
fn a_flat_through_a_shaft_stops_at_the_holes_far_mouth() {
    let hole = Crossing {
        big: 10.0 * MM,
        small: 3.0 * MM,
    };
    let growth = hole
        .grow::<f64>(HOLE, (0.3, None), (Grown::Flat, MM))
        .unwrap();
    assert!(growth.chord().least.lo() > MM && growth.fold().least.lo() > 0.5 * MM);
    // From wherever the rim is said to start.
    for from in [0.3, 1.5, 4.0] {
        let answer = hole.grow::<f64>(HOLE, (from, None), (Grown::Flat, 25.0 * MM));
        stops_at(answer, GrowthEnd::ContactsMeet, 2.0 * 91.0f64.sqrt() * MM);
    }
}

/// A size known to a width is grown and read over all of it.
#[test]
fn an_enclosed_size_is_read_at_each_size_it_may_be() {
    let hole = HOLE_IN_SHAFT;
    let ([x, y, z], [tx, ty, tz]) = hole.at(0.3);
    let i = |x: f64| Interval::from_bounds(x, x);
    let (low, high) = (2.95 * MM, 2.96 * MM);
    let growth = grow::<Interval>(
        [&cylinder(Z, X, hole.big), &cylinder(X, Z, hole.small)],
        HOLE,
        Stretch {
            from: Point3::new(i(x), i(y), i(z)),
            toward: Vec3::new(i(tx), i(ty), i(tz)),
            to: None,
        },
        TAU * hole.small,
        (Grown::Ball, Interval::from_bounds(low, high)),
        band(),
    )
    .unwrap();
    for r in [low, high] {
        let (chord, fold) = hole.least(HOLE, r, (0.0, TAU));
        for (x, sampled) in [(growth.chord(), chord), (growth.fold(), fold)] {
            let x = x.least;
            assert!(x.lo() <= sampled && sampled <= x.hi() + 1e-3 * r, "{x:?}");
        }
    }
}

/// At `Interval` the same questions get the same answers.
#[test]
fn an_enclosed_pair_is_judged_as_its_middle_is() {
    let hole = Crossing {
        big: 10.0 * MM,
        small: 3.0 * MM,
    };
    let growth = hole
        .grow::<Interval>(HOLE, (0.3, None), (Grown::Ball, MM))
        .unwrap();
    let (_, fold) = hole.least(HOLE, MM, (0.0, TAU));
    holds_sampled("fold", growth.fold().least, fold, MM);
    let answer = hole.grow::<Interval>(HOLE, (0.3, None), (Grown::Ball, 4.0 * MM));
    stops_at(answer, GrowthEnd::BallDoesNotFit, 3.5 * MM);
}

/// **Two equal cylinders touch where their crossing's branches meet**, so an
/// edge that runs up to that point is not judged.
#[test]
fn an_edge_that_ends_where_its_supports_touch_is_not_judged() {
    let equal = Crossing {
        big: 10.0 * MM,
        small: 10.0 * MM,
    };
    let answer = equal.grow::<f64>(TEE, (1.0, Some(PI)), (Grown::Ball, MM));
    assert!(
        matches!(answer, Err(GrowthRefusal::EndNotCrossed(_))),
        "{answer:?}"
    );
}

/// A ball in a ring of tube 3, on the plane that cuts it 1 below its middle.
fn in_a_tube(r: f64) -> Result<Growth, GrowthRefusal> {
    let torus = Surface::Torus {
        frame: frame([0.0; 3], Z, X),
        ring: geom::RingTorus::fixture(10.0 * MM, 3.0 * MM, Tol::witness()),
    };
    let rim = ((10.0 + 8.0f64.sqrt()) * MM, -MM);
    about_z([torus, plane(-MM)], HOLE, rim, (Grown::Ball, r))
}

/// A ball resting along a whole circle at its limit is where the reading
/// stops short: it says how far it got, and calls nothing impossible.
#[test]
fn a_ball_caught_along_a_whole_circle_is_undecided_past_it() {
    let answer = in_a_tube(2.1 * MM);
    let Err(GrowthRefusal::Undecided { grown, .. }) = answer else {
        panic!("expected the reading to stop short: {answer:?}");
    };
    // The tube's top is 4 above the plane.
    assert!(
        grown <= 2.0 * MM && grown > 1.9 * MM,
        "proved to {grown}, of a true 2 mm"
    );
}

fn zsay(a: &Result<Growth, GrowthRefusal>) -> String {
    match a {
        Ok(g) => format!(
            "OK chord {:?} fold {:?}",
            (g.chord().least.lo(), g.chord().least.hi()),
            (g.fold().least.lo(), g.fold().least.hi())
        ),
        Err(e) => format!("{e:?}").chars().take(170).collect(),
    }
}
#[test]
fn zz_probe() {
    let what = std::env::var("ZW").unwrap();
    let go = |name: String, f: &dyn Fn() -> Result<Growth, GrowthRefusal>| {
        let t = std::time::Instant::now();
        let a = f();
        println!("ZZ {name}: {} {:.2}s", zsay(&a), t.elapsed().as_secs_f64());
    };
    let torus = |s: f64| Surface::Torus {
        frame: frame([0.0; 3], Z, X),
        ring: geom::RingTorus::fixture(8.44 * s, 3.376 * s, Tol::witness()),
    };
    if what == "clear" {
        let _ = go;
        let _ = torus(1.0);
        let (ring, tube, h, tilt, x0) = (8.3208, 3.5991, -1.0817, 0.5138f64, 11.7535);
        let t = Surface::Torus {
            frame: frame([0.0; 3], Z, X),
            ring: geom::RingTorus::fixture(ring * MM, tube * MM, Tol::witness()),
        };
        let pl = Surface::Plane {
            frame: frame(
                [x0 * MM, 0.0, h * MM],
                [tilt.sin(), 0.0, tilt.cos()],
                [tilt.cos(), 0.0, -tilt.sin()],
            ),
        };
        let at = |phi: f64| {
            let (mut a, mut b) = (ring, ring + 2.0 * tube);
            for _ in 0..80 {
                let m = 0.5 * (a + b);
                let z = h - (m * phi.cos() - x0) * tilt.tan();
                if (m - ring).powi(2) + z * z > tube * tube {
                    b = m
                } else {
                    a = m
                }
            }
            let m = 0.5 * (a + b);
            [
                m * phi.cos() * MM,
                m * phi.sin() * MM,
                (h - (m * phi.cos() - x0) * tilt.tan()) * MM,
            ]
        };
        let c: f64 = std::env::var("PHI").unwrap().parse().unwrap();
        for off in [-0.1, -0.05, -0.02, 0.0, 0.02, 0.05, 0.1] {
            for d in [6.9, 7.1, 8.0, 11.3] {
                let (p, q) = (at(c + off - 0.01), at(c + off + 0.01));
                let len =
                    ((p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2) + (p[2] - q[2]).powi(2)).sqrt();
                go(format!("c {off} {d}"), &|| {
                    grow::<f64>(
                        [&t, &pl],
                        [Inner, Inner],
                        Stretch {
                            from: Point3::new(p[0], p[1], p[2]),
                            toward: Vec3::new(q[0] - p[0], q[1] - p[1], q[2] - p[2]),
                            to: Some(Point3::new(q[0], q[1], q[2])),
                        },
                        len,
                        (Grown::Flat, d * MM),
                        band(),
                    )
                });
            }
        }
    }
}
