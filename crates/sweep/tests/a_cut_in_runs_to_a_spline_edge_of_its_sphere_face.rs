//! **A section inside a sphere face that a spline bounds is cut in, and
//! the cut closed.** A cylinder off a ball's centre, a cone and a torus
//! each meet the ball in a curve that is no circle, which the kernel holds
//! as a spline. Where the next operand meets the sphere face in a loop that
//! crosses no edge, the face is cut along a meridian of its chart through
//! the loop, and the cut runs to the nearest boundary on either side: here
//! the spline, which it splits where the meridian's plane crosses it
//! (`topo::boolean::ops`' `apply_cut_ins`). The output stage closes the
//! cut and joins the spline again.
//!
//! The unit ball is poled on `y`, its seam on `z = 0, x > 0`. The operands:
//!
//! - **drilled**: less a blind bore from `+x` whose mouth crosses the
//!   seam, so the mouth's edges are in the face's outer loop. The section
//!   is a cap above the mouth, off the seam, and its meridian runs from the
//!   mouth to the pole;
//! - **cored**: what a tool about `−x` leaves of the ball, whose sphere face
//!   is a cap bounded by splines alone. The cut runs from spline to spline;
//! - **drilled to the centre, with the section on `−x`**, its loop at the
//!   height of the mouth's edge, a circle. The cut runs from pole to pole,
//!   and the mouth crosses the meridian's plane on its other half, where
//!   nothing is a hit.
//!
//! The partners each meet the face in one loop: a brick up to the section's
//! plane, a ball whose own face is cut in too, and the side of a rod,
//! whose section is a marched loop. Each runs ∪, ∩ and both differences in
//! both operand orders. A volume is read against the operands' and the
//! section's own: caps and lenses in closed form, a tool in the ball by its
//! slices, two discs' common area each, in quadrature along its axis.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use geom_core::{Affine3, Point2, Point3, RigidMotion, Tol, Vec3};
use sweep::test_support::cut_trace::assert_no_cut_trace;
use sweep::test_support::{ball_poled_y, brick, finished, revolved_about_y};
use topo::{AtRestBody, Body};

use crate::common::differential::{every_op_both_orders, finest_pad, judged_within};
use crate::common::oracles::{ball_volume, cap_volume, lens_volume, simpson};

fn tol() -> Tol {
    Tol::witness()
}

fn v(x: f64, y: f64, z: f64) -> Vec3<f64> {
    Vec3::new(x, y, z)
}

/// A solid of revolution about its own `y`.
#[derive(Clone, Copy)]
enum Tool {
    /// A radius, and the heights of its ends.
    Rod(f64, (f64, f64)),
    /// The radii at its ends, and their heights.
    Cone((f64, f64), (f64, f64)),
    /// A major and a minor radius.
    Ring(f64, f64),
}

impl Tool {
    fn body(self) -> Body<f64> {
        let p = |x, y, bulge| (Point2::new(x, y), bulge);
        let frustum = |(r0, r1): (f64, f64), (lo, hi): (f64, f64)| {
            vec![
                p(0.0, lo, 0.0),
                p(r0, lo, 0.0),
                p(r1, hi, 0.0),
                p(0.0, hi, 0.0),
            ]
        };
        let profile = match self {
            Tool::Rod(r, ends) => frustum((r, r), ends),
            Tool::Cone(radii, ends) => frustum(radii, ends),
            Tool::Ring(big, r) => vec![p(big - r, 0.0, 1.0), p(big + r, 0.0, 1.0)],
        };
        revolved_about_y(profile, sweep::Revolution::Full, tol())
    }

    fn ends(self) -> (f64, f64) {
        match self {
            Tool::Rod(_, ends) | Tool::Cone(_, ends) => ends,
            Tool::Ring(_, r) => (-r, r),
        }
    }

    /// The inner and outer radius of its slice at a height.
    fn slice(self, y: f64) -> (f64, f64) {
        match self {
            Tool::Rod(r, _) => (0.0, r),
            Tool::Cone((r0, r1), (lo, hi)) => (0.0, r0 + (r1 - r0) * (y - lo) / (hi - lo)),
            Tool::Ring(big, r) => {
                let half = (r * r - y * y).max(0.0).sqrt();
                (big - half, big + half)
            }
        }
    }
}

/// The area two discs of radii `a` and `b` share, their centres `d` apart.
fn discs(a: f64, b: f64, d: f64) -> f64 {
    if a <= 0.0 || b <= 0.0 || d >= a + b {
        return 0.0;
    }
    if d <= (a - b).abs() {
        return PI * a.min(b).powi(2);
    }
    let x = (d * d + a * a - b * b) / (2.0 * d);
    let segment = |r: f64, h: f64| {
        r * r * (h / r).clamp(-1.0, 1.0).acos() - h * (r * r - h * h).max(0.0).sqrt()
    };
    segment(a, x) + segment(b, d - x)
}

/// `body` turned so that its `+y` lies along `y` and its `+x`, where a
/// revolve's seam is, along `x`'s part square to that, then moved to `at`.
fn posed(body: &Body<f64>, y: Vec3<f64>, x: Vec3<f64>, at: Vec3<f64>) -> AtRestBody<f64> {
    let about =
        |axis: Vec3<f64>, angle: f64| Affine3::rotation_about_axis(Point3::origin(), axis, angle);
    let (ex, ey) = (v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0));
    let y = y.normalize();
    let x = (x - y * x.dot(y)).normalize();
    // The first turn takes `ey` to `y` about their common normal, and `ex`
    // to `seam` with it.
    let across = ey.cross(y);
    let first = if across.norm() > 1e-12 {
        about(across.normalize(), across.norm().atan2(ey.dot(y)))
    } else {
        about(ex, ey.dot(y).clamp(-1.0, 1.0).acos())
    };
    let seam = first.transform_vec(ex);
    let turn = about(y, y.dot(seam.cross(x)).atan2(seam.dot(x))) * first;
    let turned =
        topo::transform_rigid(body, &geom_core::test_support::rigid(&turn, tol())).unwrap();
    let shift = RigidMotion::translation(at).unwrap();
    finished(
        "the operand",
        topo::transform_rigid(&turned, &shift).unwrap(),
        tol(),
    )
}

/// A tool in place: its axis along `dir`, its seam toward `seam`, its
/// origin at `at`.
#[derive(Clone, Copy)]
struct Placed {
    tool: Tool,
    dir: Vec3<f64>,
    seam: Vec3<f64>,
    at: Vec3<f64>,
}

impl Placed {
    fn body(&self) -> AtRestBody<f64> {
        posed(&self.tool.body(), self.dir, self.seam, self.at)
    }

    /// The volume it shares with the unit ball about the origin: each
    /// slice's annulus against the ball's disc, over the height.
    fn in_ball(&self) -> f64 {
        const PANELS: i32 = 64;
        let dir = self.dir.normalize();
        // The ball's centre along the axis and off it.
        let height = -self.at.dot(dir);
        let off = (self.at + dir * height).norm();
        let slice = |s: f64| {
            let disc = (1.0 - (s - height).powi(2)).max(0.0).sqrt();
            let (inner, outer) = self.tool.slice(s);
            discs(disc, outer, off) - discs(disc, inner, off)
        };
        let (lo, hi) = self.tool.ends();
        let (lo, hi) = (lo.max(height - 1.0), hi.min(height + 1.0));
        let at = |i: i32| lo + (hi - lo) * f64::from(i) / f64::from(PANELS);
        (0..PANELS).map(|i| simpson(&slice, at(i), at(i + 1))).sum()
    }
}

/// The direction at latitude `lat` and azimuth `az` of the ball's chart,
/// the azimuth from the seam's half-plane toward `+z`.
fn toward(lat: f64, az: f64) -> Vec3<f64> {
    v(lat.cos() * az.cos(), lat.sin(), lat.cos() * az.sin())
}

fn ball() -> AtRestBody<f64> {
    finished("the ball", ball_poled_y(1.0, Vec3::zero(), tol()), tol())
}

/// The brick `lo ≤ p·d ≤ hi`, four across.
fn slab(d: Vec3<f64>, (lo, hi): (f64, f64)) -> AtRestBody<f64> {
    let brick = brick::<f64>((-2.0, 2.0), (lo, hi), (-2.0, 2.0), tol());
    posed(&brick, d, v(0.0, 0.0, 1.0), Vec3::zero())
}

/// Where a section lies in the sphere face: the direction of its middle,
/// the half angle of a circle there, and how deep the rod's side goes.
#[derive(Clone, Copy)]
struct Spot {
    d: Vec3<f64>,
    half: f64,
    deep: f64,
}

/// Above the drilled mouths, off the seam by less than a mouth's half
/// width.
fn above_the_mouth() -> Spot {
    Spot {
        d: toward(0.35, 0.2),
        half: 0.12,
        deep: 0.006,
    }
}

/// About `−x`.
fn on_the_far_side() -> Spot {
    Spot {
        d: toward(0.05, PI),
        half: 0.3,
        deep: 0.04,
    }
}

/// The body that meets the sphere face in one loop at a [`Spot`].
#[derive(Clone, Copy, Debug)]
enum Partner {
    /// The brick up to the section's plane. It shows that the op builds, and
    /// not where the cut ends: a cut run on past the nearest boundary
    /// closes as well, and [`Self::Ball`] is what refuses it.
    UpTo,
    /// A ball about a point outside, its seam away from the section.
    Ball,
    /// A rod lying across `d`, its seam away from the section.
    RodSide,
}

impl Partner {
    /// The partner, its volume, and the volume it shares with an operand of
    /// volume `operand` that holds the unit ball's part about the spot.
    fn at(self, Spot { d, half, deep }: Spot, operand: f64) -> (AtRestBody<f64>, f64, f64) {
        let up = d.cross(v(0.3, 0.5, 0.8)).normalize();
        let plane = half.cos();
        let cap = cap_volume(1.0, 1.0 - plane);
        match self {
            Partner::UpTo => (slab(d, (-2.0, plane)), 16.0 * (2.0 + plane), operand - cap),
            Partner::Ball => {
                let out = 1.05;
                let r = (1.0 + out * out - 2.0 * out * plane).sqrt();
                (
                    posed(&ball_poled_y(r, Vec3::zero(), tol()), up, d, d * out),
                    ball_volume(r),
                    lens_volume(1.0, r, out),
                )
            }
            Partner::RodSide => {
                let (r, long) = (0.3, 1.0);
                let rod = Placed {
                    tool: Tool::Rod(r, (-long, long)),
                    dir: up,
                    seam: d,
                    at: d * (1.0 + r - deep),
                };
                (rod.body(), PI * r * r * 2.0 * long, rod.in_ball())
            }
        }
    }
}

/// Every op of `x` (volume `vx`) with each partner at `spot`, in both
/// orders: cut in on `x`'s face, sound at its volume, and no cut left.
fn every_op_sound(what: &str, x: &AtRestBody<f64>, vx: f64, spot: Spot, partners: &[Partner]) {
    // The area bounds every operand's and result's here. At the least ε the
    // measurement of a ringed sphere face stops at its work limit: a ball
    // with a ring's bore is 1.1e-7 wide once a section rings it, whether or
    // not a cut-in made the section.
    let pad = finest_pad(tol(), 120.0).max(2e-7);
    for partner in partners {
        let (p, vp, both) = partner.at(spot, vx);
        topo::test_support::take_cut_ins();
        let ran = every_op_both_orders(x, &p, (vx, vp, both), tol());
        // One entry an op, the cuts of its first operand and its second.
        let cuts = topo::test_support::take_cut_ins();
        let of_x = cuts.iter().enumerate().map(|(i, made)| made[i % 2]);
        assert_eq!(
            of_x.collect::<Vec<_>>(),
            [1; 6],
            "{what} × {partner:?}: each op cuts the sphere face in: {cuts:?}"
        );
        for (op, r, want) in ran {
            let label = format!("{what} × {partner:?}, {op}");
            if let Ok(built) = &r {
                assert_no_cut_trace(&label, built, [x, &p]);
            }
            let line = judged_within(r, Some(want), tol(), pad).line;
            assert!(line.starts_with("OK SOUND"), "{label}: {line}");
        }
    }
}

/// The ball less `bore`, and its volume.
fn drilled(bore: Placed) -> (AtRestBody<f64>, f64) {
    let cut = topo::subtract(&ball(), &bore.body(), tol()).unwrap();
    let drilled = cut.body().unwrap().body.clone();
    (drilled, ball_volume(1.0) - bore.in_ball())
}

/// `tool` from `+x`, its axis a depth 0.4 below the centre.
fn from_the_seam(tool: Tool) -> Placed {
    Placed {
        tool,
        dir: v(1.0, 0.0, 0.0),
        seam: v(0.0, 0.0, 1.0),
        at: v(0.0, -0.4, 0.0),
    }
}

/// A blind cylindrical bore against every partner.
#[test]
fn a_ball_with_a_cylindrical_bore_is_cut_in_beside_the_mouth() {
    let bore = from_the_seam(Tool::Rod(0.3, (0.2, 2.0)));
    let (x, volume) = drilled(bore);
    every_op_sound(
        "a cylinder's bore",
        &x,
        volume,
        above_the_mouth(),
        &[Partner::UpTo, Partner::Ball, Partner::RodSide],
    );
}

/// A conical bore, and a groove by a ring whose tube passes through the
/// ball: its other mouth is by the lower pole.
#[test]
fn a_ball_with_a_conical_or_a_toroidal_bore_is_cut_in_beside_the_mouth() {
    let ring = Placed {
        tool: Tool::Ring(0.6, 0.25),
        dir: v(0.0, 0.0, 1.0),
        seam: v(1.0, 0.0, 0.0),
        at: v(0.9, -0.95, 0.0),
    };
    for (what, bore, partner) in [
        (
            "a cone's bore",
            from_the_seam(Tool::Cone((0.15, 0.4), (0.2, 1.6))),
            Partner::Ball,
        ),
        ("a ring's bore", ring, Partner::UpTo),
    ] {
        let (x, volume) = drilled(bore);
        every_op_sound(what, &x, volume, above_the_mouth(), &[partner]);
    }
}

/// What a cylinder, a cone and a ring about `−x` leave of the ball: the cut
/// runs from the cap's spline boundary to its spline boundary.
#[test]
fn a_cap_bounded_by_splines_alone_is_cut_in_from_rim_to_rim() {
    let about_the_far_side = |tool| Placed {
        tool,
        dir: v(-1.0, 0.0, 0.0),
        seam: v(0.0, 0.0, 1.0),
        at: v(0.0, 0.1, 0.05),
    };
    let ring = Placed {
        tool: Tool::Ring(0.8, 0.45),
        dir: v(0.0, 0.0, 1.0),
        seam: v(1.0, 0.0, 0.0),
        at: v(-0.9, -0.75, 0.02),
    };
    for (what, core, partners) in [
        (
            "a cylinder's core",
            about_the_far_side(Tool::Rod(0.5, (0.3, 2.0))),
            &[Partner::UpTo, Partner::RodSide][..],
        ),
        (
            "a cone's core",
            about_the_far_side(Tool::Cone((0.3, 0.7), (0.3, 1.6))),
            &[Partner::UpTo],
        ),
        ("a ring's core", ring, &[Partner::UpTo]),
    ] {
        let cut = topo::intersect(&ball(), &core.body(), tol()).unwrap();
        let x = cut.body().unwrap().body.clone();
        every_op_sound(what, &x, core.in_ball(), on_the_far_side(), partners);
    }
}

/// A rod's side against the face on `−x`, its loop at the height where a
/// mouth's edge crosses the cut's plane on the far half. A loop is placed
/// against the boundary by height, so that crossing read as a hit would
/// stand inside the section and refuse the cut. The bore runs to the ball's
/// centre, so its mouth is a circle: a spline wholly on the far half is
/// passed over by its region, before its crossings are read.
#[test]
fn a_mouth_crossing_on_the_far_half_at_the_loops_height_is_no_hit() {
    let (height, r): (f64, f64) = (-0.113, 0.3);
    let (x, volume) = drilled(Placed {
        tool: Tool::Rod(r, (0.2, 2.0)),
        dir: toward(height - r.asin(), 0.0),
        seam: v(0.0, 0.0, 1.0),
        at: Vec3::zero(),
    });
    every_op_sound(
        "a bore opposite the section",
        &x,
        volume,
        Spot {
            d: toward(height, PI - 0.1),
            ..on_the_far_side()
        },
        &[Partner::RodSide],
    );
}
