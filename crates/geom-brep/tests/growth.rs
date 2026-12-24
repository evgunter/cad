//! **A blend is the one that its edge grows into** (`geom_brep::growth`),
//! read against pairs of analytic supports whose answer is known another
//! way: two crossing cylinders, where the centre's path and its curvature
//! have closed forms at every station, and coaxial pairs, whose whole blend
//! does. Lengths are in metres; the names speak of millimetres.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::f64::consts::{FRAC_PI_4, SQRT_2, TAU};

use geom::Surface;
use geom_brep::SurfaceSide::{self, Inner, Outer};
use geom_brep::growth::{Grown, Growth, GrowthRefusal, Stop, StopKind, Stretch, grow};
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

#[track_caller]
fn stops_at(answer: Result<Growth, GrowthRefusal>, kind: StopKind, limit: f64) -> Stop {
    let stop = stop(answer);
    assert_eq!(stop.kind, kind, "{stop:?}");
    let (lo, hi) = (stop.size.lo(), stop.size.hi());
    assert!(
        lo <= limit && limit <= hi && hi - lo < limit / 50.0,
        "the stop at {limit} is enclosed in [{lo}, {hi}]"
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
    let stop = stops_at(answer, StopKind::Pinched, 3.5 * MM);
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
    stops_at(answer, StopKind::Pinched, 0.75 * MM);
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

/// The branch witness and the swept region hold what they say: every ball
/// of the growth, at its own station and size.
#[test]
fn the_witness_and_the_swept_region_hold_every_ball() {
    let tee = Crossing {
        big: 10.0 * MM,
        small: 6.0 * MM,
    };
    let growth = tee
        .grow::<f64>(TEE, (0.3, None), (Grown::Ball, MM))
        .unwrap();
    let inside = |b: Point3<Interval>, p: [f64; 3]| {
        [b.x, b.y, b.z]
            .iter()
            .zip(p)
            .all(|(b, p)| b.lo() <= p + 1e-12 && p <= b.hi() + 1e-12)
    };
    for i in 0..64 {
        let (s, c) = (TAU * f64::from(i) / 64.0).sin_cos();
        for r in [0.2 * MM, 0.7 * MM, MM] {
            let (a, b) = (10.0 * MM + r, 6.0 * MM + r);
            let (y, z) = (b * c, b * s);
            let centre = [(a * a - y * y).sqrt(), y, z];
            let feet = [
                [centre[0] * 10.0 * MM / a, y * 10.0 * MM / a, z],
                [centre[0], 6.0 * MM * c, 6.0 * MM * s],
            ];
            for foot in feet {
                assert!(
                    growth
                        .swept()
                        .iter()
                        .any(|p| p.sizes.lo() <= r && r <= p.sizes.hi() && inside(p.bounds, foot)),
                    "no piece of size {r} holds {foot:?}"
                );
            }
            if r == MM {
                assert!(
                    growth.sections().iter().any(|s| inside(s.center, centre)
                        && inside(s.contacts[0], feet[0])
                        && inside(s.contacts[1], feet[1])),
                    "no section holds the ball at {centre:?}"
                );
            }
        }
    }
    // Closed, so no piece is at an end.
    assert!(growth.swept().iter().all(|p| p.ends == [false; 2]));
}

/// Half of a hole's rim is judged as the whole rim is where the two share
/// what decides, and its pieces mark its two ends.
#[test]
fn an_open_edge_is_judged_over_its_own_stretch() {
    let hole = Crossing {
        big: 10.0 * MM,
        small: 3.0 * MM,
    };
    let half = (0.3, Some(3.6));
    let growth = hole.grow::<f64>(HOLE, half, (Grown::Ball, MM)).unwrap();
    let (chord, fold) = hole.least(HOLE, MM, (0.3, 3.6));
    holds_sampled("chord", growth.chord().least, chord, MM);
    holds_sampled("fold", growth.fold().least, fold, MM);
    for end in [0, 1] {
        assert!(growth.swept().iter().any(|p| p.ends[end]));
    }
    // The thinnest place, at a half turn, is on it.
    let answer = hole.grow::<f64>(HOLE, half, (Grown::Ball, 4.0 * MM));
    let stop = stops_at(answer, StopKind::Pinched, 3.5 * MM);
    assert!(stop.at.y < 0.0, "caught at {:?}", stop.at);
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
        stops_at(answer, StopKind::Pinched, caught);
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
        stops_at(over, StopKind::Headroom(0), big);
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
    stops_at(cap(4.5), StopKind::Pinched, 4.0 * MM);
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
    stops_at(
        in_cone(4.5),
        StopKind::Headroom(0),
        10.0 * MM / (1.0 + SQRT_2),
    );
}

/// A flat at the hole's rim is judged by its feet, square to the edge: at
/// 25 mm the shaft's section there, a 10 mm circle, reaches only 20.
#[test]
fn a_flat_whose_foot_runs_out_stops_at_the_sections_far_side() {
    let hole = Crossing {
        big: 10.0 * MM,
        small: 3.0 * MM,
    };
    let growth = hole
        .grow::<f64>(HOLE, (0.3, None), (Grown::Flat, MM))
        .unwrap();
    assert!(growth.chord().least.lo() > MM && growth.fold().least.lo() > 0.5 * MM);
    let answer = hole.grow::<f64>(HOLE, (0.3, None), (Grown::Flat, 25.0 * MM));
    let stop = stop(answer);
    assert_eq!(stop.kind, StopKind::FootRunsOut(0));
    assert!(
        stop.size.lo() <= 20.0 * MM && stop.size.hi() < 21.0 * MM,
        "{stop:?}"
    );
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
    stops_at(answer, StopKind::Pinched, 3.5 * MM);
}

/// **Two equal cylinders touch where their crossing's branches meet**, so an
/// edge that runs up to that point is not judged.
#[test]
fn an_edge_that_ends_where_its_supports_touch_is_not_judged() {
    let equal = Crossing {
        big: 10.0 * MM,
        small: 10.0 * MM,
    };
    let answer = equal.grow::<f64>(TEE, (1.0, Some(std::f64::consts::PI)), (Grown::Ball, MM));
    assert!(
        matches!(answer, Err(GrowthRefusal::EndNotCrossed(_))),
        "{answer:?}"
    );
}

/// A ball resting along a whole circle at its limit is where the reading
/// stops short: it says how far it got, and calls nothing impossible.
#[test]
fn a_ball_caught_along_a_whole_circle_is_undecided_past_it() {
    let torus = Surface::Torus {
        frame: frame([0.0; 3], Z, X),
        ring: geom::RingTorus::fixture(10.0 * MM, 3.0 * MM, Tol::witness()),
    };
    let rim = ((10.0 + 8.0f64.sqrt()) * MM, -MM);
    let answer = about_z([torus, plane(-MM)], HOLE, rim, (Grown::Ball, 2.1 * MM));
    let Err(GrowthRefusal::Undecided { grown, .. }) = answer else {
        panic!("expected the reading to stop short: {answer:?}");
    };
    // The tube's top is 4 above the plane.
    assert!(
        grown <= 2.0 * MM && grown > 1.9 * MM,
        "proved to {grown}, of a true 2 mm"
    );
}
