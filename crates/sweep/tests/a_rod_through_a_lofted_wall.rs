//! **A partner driven through the middle of a lofted wall**, so that it
//! meets the wall in a loop that touches no edge of the wall: the section is
//! one closed branch on the wall's chart, carried as a periodic carrier
//! (geom-brep's README, `C11`), and the wall keeps a hole.
//!
//! Every pose is measured against a volume this file works out from the
//! shapes alone: the lofts' sections are written down here, and what a
//! partner shares with a loft is integrated along the partner's own lines
//! ([`Host::leaves`]), each followed until it leaves the loft. Neither reads the
//! kernel.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::membership;
use core::f64::consts::{PI, TAU};
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::test_support::{
    arc_polygon, ball_poled, finished, lofted_cylinder, prism_on, revolved_about_y,
    sketch_from_axes, stacked_at,
};
use topo::construction::Construct as _;
use topo::{AtRestBody, Body, BooleanError, BooleanOp, BooleanResult};

type P3 = [f64; 3];

/// The deviation every result is meshed at.
const DELTA: f64 = 1e-2;

/// The width every result's volume is asked at, in metres of mean
/// displacement of its boundary, at every ε: narrow enough that a bracket
/// says something of the smallest part here.
const VOLUME_WIDTH: f64 = 2e-5;

/// **A loft of three squares** at `z = 0, ½, 1`, each of a half-width and
/// turned about `z`, fitted at degree 2. At a height the wall's rulings run
/// straight between its corners, and each corner runs on the parabola
/// through its three places.
#[derive(Clone, Copy)]
struct Loft([(f64, f64); 3]);

/// Half-widths 1, 1.3, 1: a square barrel.
const BARREL: Loft = Loft([(1.0, 0.0), (1.3, 0.0), (1.0, 0.0)]);
/// The unit square turned 0.15 a section.
const TWISTED: Loft = Loft([(1.0, 0.0), (1.0, 0.15), (1.0, 0.3)]);

impl Loft {
    fn square((h, turn): (f64, f64)) -> [(f64, f64); 4] {
        let (s, c) = turn.sin_cos();
        [(-h, -h), (h, -h), (h, h), (-h, h)].map(|(x, y)| (c * x - s * y, s * x + c * y))
    }

    fn body(self, t: Tol) -> AtRestBody<f64> {
        let sections: Vec<sweep::Section> = (self.0.iter())
            .map(|&s| {
                let corners = Self::square(s).map(|(x, y)| Point2::new(x, y));
                vec![<profile::ProfileLoop<f64> as profile::RawLoop<f64>>::polygon(corners)]
            })
            .collect();
        let lofted = sweep::loft_body::<f64>(
            &sections,
            &stacked_at(&[0.0, 0.5, 1.0]),
            &sweep::LoftMatch::InOrder,
            2,
            t,
        )
        .expect("the loft builds");
        finished("the loft", lofted.body.into_body(), t)
    }

    /// The corners of the section at height `z`.
    fn corners(self, z: f64) -> [(f64, f64); 4] {
        let at = [
            (1.0 - z) * (1.0 - 2.0 * z),
            4.0 * z * (1.0 - z),
            z * (2.0 * z - 1.0),
        ];
        let squares = self.0.map(Self::square);
        core::array::from_fn(|i| {
            (0..3).fold((0.0, 0.0), |(x, y), k| {
                let (a, b) = squares[k][i];
                (x + at[k] * a, y + at[k] * b)
            })
        })
    }

    fn holds(self, [x, y, z]: P3) -> bool {
        let c = self.corners(z);
        (0.0..=1.0).contains(&z)
            && (0..4).all(|i| {
                let ((ax, ay), (bx, by)) = (c[i], c[(i + 1) % 4]);
                (bx - ax) * (y - ay) - (by - ay) * (x - ax) >= 0.0
            })
    }

    /// Simpson over the section's area, a quartic in `z`.
    fn volume(self) -> f64 {
        let area = |z: f64| {
            let c = self.corners(z);
            (0..4)
                .map(|i| {
                    let ((ax, ay), (bx, by)) = (c[i], c[(i + 1) % 4]);
                    0.5 * (ax * by - bx * ay)
                })
                .sum::<f64>()
        };
        let n = 200;
        (0..=n)
            .map(|k| {
                let weight = if k == 0 || k == n {
                    1.0
                } else if k % 2 == 1 {
                    4.0
                } else {
                    2.0
                };
                weight * area(f64::from(k) / f64::from(n))
            })
            .sum::<f64>()
            / (3.0 * f64::from(n))
    }

    fn host(self, t: Tol) -> Host {
        Host {
            body: self.body(t),
            volume: self.volume(),
            holds: Box::new(move |p| self.holds(p)),
        }
    }
}

/// A lofted solid, its volume and the points it holds.
struct Host {
    body: AtRestBody<f64>,
    volume: f64,
    holds: Box<dyn Fn(P3) -> bool>,
}

impl Host {
    /// The unit circle lofted straight over `0 ≤ z ≤ 1`: four rational
    /// quarter walls, their joints at the quarter turns.
    fn round(t: Tol) -> Self {
        Self {
            body: finished("the lofted cylinder", lofted_cylinder(1.0, t), t),
            volume: PI,
            holds: Box::new(|[x, y, z]| x * x + y * y <= 1.0 && (0.0..=1.0).contains(&z)),
        }
    }

    /// The barrel with its walls across `x` drawn out along `y` and leaning
    /// `lean` a unit of height that way: the chart of each is as oblique.
    fn leaning(lean: f64, t: Tol) -> Self {
        let wide = 1.0 + 0.5 * lean;
        let half = |z: f64| 1.0 + 1.2 * z * (1.0 - z);
        let sections: Vec<sweep::Section> = [0.0, 0.5, 1.0]
            .map(|z| {
                let h = half(z);
                let corners = [(-h, -wide), (h, -wide), (h, wide), (-h, wide)]
                    .map(|(x, y)| Point2::new(x, y + lean * z));
                vec![<profile::ProfileLoop<f64> as profile::RawLoop<f64>>::polygon(corners)]
            })
            .into();
        let lofted = sweep::loft_body::<f64>(
            &sections,
            &stacked_at(&[0.0, 0.5, 1.0]),
            &sweep::LoftMatch::InOrder,
            2,
            t,
        )
        .expect("the leaning loft builds");
        Self {
            body: finished("the leaning loft", lofted.body.into_body(), t),
            volume: 4.8 * wide,
            holds: Box::new(move |[x, y, z]| {
                (0.0..=1.0).contains(&z) && x.abs() <= half(z) && (y - lean * z).abs() <= wide
            }),
        }
    }

    /// How far along `path` from its start, which the solid holds, it
    /// leaves the solid, no further than `end`.
    fn leaves(&self, path: impl Fn(f64) -> P3, end: f64) -> f64 {
        assert!((self.holds)(path(0.0)), "the path starts inside the loft");
        if (self.holds)(path(end)) {
            return end;
        }
        let (mut inside, mut outside) = (0.0, end);
        for _ in 0..60 {
            let m = 0.5 * (inside + outside);
            if (self.holds)(path(m)) {
                inside = m
            } else {
                outside = m
            }
        }
        inside
    }
}

/// `∫ f(ρ, φ) ρ dρ dφ` over the disc of radius `r`: the midpoint rule on
/// `ρ²`, extrapolated once, by the trapezoid rule on the angle.
fn over_disc(r: f64, f: impl Fn(f64, f64) -> f64) -> f64 {
    let ring = |rho: f64| {
        let n = 48;
        (0..n)
            .map(|k| f(rho, TAU * (f64::from(k) + 0.5) / f64::from(n)))
            .sum::<f64>()
            * TAU
            / f64::from(n)
    };
    let rule = |n: i32| {
        (0..n)
            .map(|k| ring(r * ((f64::from(k) + 0.5) / f64::from(n)).sqrt()))
            .sum::<f64>()
            * r
            * r
            / (2.0 * f64::from(n))
    };
    (4.0 * rule(32) - rule(16)) / 3.0
}

/// **A rod**: a round prism of radius `r` from `from` along the unit `along`,
/// `length` long, its two seams at `±across`.
#[derive(Clone, Copy)]
struct Rod {
    from: P3,
    along: P3,
    across: P3,
    r: f64,
    length: f64,
}

fn cross(a: P3, b: P3) -> P3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn vec3([x, y, z]: P3) -> Vec3<f64> {
    Vec3::new(x, y, z)
}

impl Rod {
    /// The rod along `x`, turned `turn` about `z` and raised by `tilt`,
    /// through `mid`, 3 each way.
    fn through(mid: P3, r: f64, turn: f64, tilt: f64) -> Self {
        let ((s, c), (st, ct)) = (turn.sin_cos(), tilt.sin_cos());
        let along = [c * ct, s * ct, st];
        Self {
            from: core::array::from_fn(|i| mid[i] - 3.0 * along[i]),
            along,
            across: [-s, c, 0.0],
            r,
            length: 6.0,
        }
    }

    fn body(self, t: Tol) -> AtRestBody<f64> {
        let [x, y, z] = self.from;
        let up = cross(self.along, self.across);
        let plane = sketch_from_axes(Point3::new(x, y, z), vec3(self.across), vec3(up), t);
        let profile = arc_polygon(2, self.r, Point2::new(0.0, 0.0));
        finished("the rod", prism_on(plane, profile, self.length, t), t)
    }

    fn volume(self) -> f64 {
        PI * self.r * self.r * self.length
    }

    /// What the rod shares with `host`, which holds the rod's cross-section
    /// at `mid` along it: along each line of the rod, both ways.
    fn shared(self, host: &Host, mid: f64) -> f64 {
        let up = cross(self.along, self.across);
        over_disc(self.r, |rho, phi| {
            let (s, c) = phi.sin_cos();
            let at = |t: f64| -> P3 {
                core::array::from_fn(|i| {
                    self.from[i] + t * self.along[i] + rho * (c * self.across[i] + s * up[i])
                })
            };
            host.leaves(|t| at(mid + t), self.length - mid) + host.leaves(|t| at(mid - t), mid)
        })
    }

    fn partner(self, host: &Host, t: Tol) -> Partner {
        Partner {
            body: self.body(t),
            volume: self.volume(),
            shared: self.shared(host, 3.0),
        }
    }
}

/// What is driven through a wall: its body, its volume, and the volume it
/// shares with the host.
struct Partner {
    body: AtRestBody<f64>,
    volume: f64,
    shared: f64,
}

/// A profile revolved about `y`, turned `spin` about it, the axis then laid
/// along `x` (`up` false) or `z`, and moved to `at`.
fn revolved(
    profile: Vec<(Point2<f64>, f64)>,
    spin: f64,
    up: bool,
    at: P3,
    t: Tol,
) -> AtRestBody<f64> {
    let origin = Point3::origin();
    let lay = if up {
        Affine3::rotation_about_axis(origin, Vec3::unit_x(), PI / 2.0)
    } else {
        Affine3::rotation_about_axis(origin, Vec3::unit_z(), -PI / 2.0)
    };
    let pose = Affine3::translation(vec3(at))
        * lay
        * Affine3::rotation_about_axis(origin, Vec3::unit_y(), spin);
    let body = revolved_about_y(profile, sweep::Revolution::Full, t);
    let placed = topo::transform_rigid(&body, &geom_core::test_support::rigid(&pose, t)).unwrap();
    finished("the partner", placed, t)
}

/// A frustum about the line along `x` through `(0, 0.03, ½)`, of radius 0.1
/// at `x = −3` and 0.3 at `x = 3`.
fn frustum(host: &Host, t: Tol) -> Partner {
    let (r0, r1) = (0.1, 0.3);
    let r = |x: f64| r0 + (r1 - r0) * (x + 3.0) / 6.0;
    // `∫ r²` from `x = 0`.
    let k = (r1 - r0) / 6.0;
    let square = |x: f64| (r(x).powi(3) - r(0.0).powi(3)) / (3.0 * k);
    let shared = over_disc(1.0, |s, phi| {
        let (sin, cos) = phi.sin_cos();
        let at = |x: f64| [x, 0.03 + s * r(x) * cos, 0.5 + s * r(x) * sin];
        square(host.leaves(at, 3.0)) - square(-host.leaves(|x| at(-x), 3.0))
    });
    let p = |x, y| (Point2::new(x, y), 0.0);
    let profile = vec![p(0.0, 0.0), p(r0, 0.0), p(r1, 6.0), p(0.0, 6.0)];
    Partner {
        body: revolved(profile, 0.37, false, [-3.0, 0.03, 0.5], t),
        volume: square(3.0) * PI - square(-3.0) * PI,
        shared,
    }
}

/// The donut of radii 0.6 and 0.15 about the vertical through `about`, the
/// side of it toward the angle `inward` inside `host`.
fn donut(host: &Host, about: P3, inward: f64, t: Tol) -> Partner {
    let (big, small) = (0.6, 0.15);
    let shared = over_disc(small, |rho, v| {
        let (sin, cos) = v.sin_cos();
        let reach = big + rho * cos;
        let at = |u: f64| {
            let (s, c) = (inward + u).sin_cos();
            [
                about[0] + reach * c,
                about[1] + reach * s,
                about[2] + rho * sin,
            ]
        };
        reach * (host.leaves(at, PI) + host.leaves(|u| at(-u), PI))
    });
    let profile = arc_polygon(2, small, Point2::new(big, 0.0));
    Partner {
        body: revolved(profile, 0.37, true, about, t),
        volume: 2.0 * PI * PI * big * small * small,
        shared,
    }
}

/// The part of the ball of radius `r` about `c` inside the wall
/// `x = b − 4(b − 1)(z − ½)²` of the barrel of half-widths 1, `b`, 1, clear
/// of its other faces: its slice at a height is a disc cut by a line,
/// integrated by the midpoint rule.
fn ball_inside_the_barrel(b: f64, c: P3, r: f64) -> f64 {
    let n = 200_000;
    (0..n)
        .map(|k| {
            let theta = PI * ((f64::from(k) + 0.5) / f64::from(n) - 0.5);
            let rho = r * theta.cos();
            let height = c[2] + r * theta.sin() - 0.5;
            let d = b - 4.0 * (b - 1.0) * height * height - c[0];
            let area = if d >= rho {
                PI * rho * rho
            } else if d <= -rho {
                0.0
            } else {
                rho * rho * (-d / rho).acos() + d * (rho * rho - d * d).sqrt()
            };
            area * rho
        })
        .sum::<f64>()
        * PI
        / f64::from(n)
}

fn ball(c: P3, r: f64, pole: P3, t: Tol) -> Partner {
    Partner {
        body: finished("the ball", ball_poled(r, vec3(c), vec3(pole), t), t),
        volume: 4.0 / 3.0 * PI * r.powi(3),
        shared: ball_inside_the_barrel(1.3, c, r),
    }
}

/// An upright rod of radius `r` outside the barrel's wall but for `depth`
/// at the wall's bulge, which it meets in a thin loop; its seam faces the
/// wall. What it shares: over `x` from its near side, a slot of the rod's
/// chord by the bulge's height there.
fn grazing(r: f64, depth: f64, t: Tol) -> Partner {
    grazing_from(-1.0, r, depth, t)
}

/// [`grazing`], the rod's foot at the height `foot`, where its cylinder's
/// origin is stored.
fn grazing_from(foot: f64, r: f64, depth: f64, t: Tol) -> Partner {
    let axis = 1.3 + r - depth;
    let rod = Rod {
        from: [axis, 0.03, foot],
        along: [0.0, 0.0, 1.0],
        across: [1.0, 0.0, 0.0],
        r,
        length: 2.0 - foot,
    };
    // `x = axis − r + depth·sin²θ`: both roots are smooth in `θ`.
    let n = 20_000;
    let shared = (0..n)
        .map(|k| {
            let theta = PI / 2.0 * (f64::from(k) + 0.5) / f64::from(n);
            let (s, c) = theta.sin_cos();
            let into = depth * s * s;
            let chord = 2.0 * (into * (2.0 * r - into)).sqrt();
            let height = 2.0 * (depth * c * c / 1.2).sqrt();
            chord * height * 2.0 * depth * s * c
        })
        .sum::<f64>()
        * PI
        / 2.0
        / f64::from(n);
    Partner {
        body: rod.body(t),
        volume: rod.volume(),
        shared,
    }
}

fn run(
    op: BooleanOp,
    (a, b): (&AtRestBody<f64>, &AtRestBody<f64>),
    t: Tol,
) -> Result<BooleanResult<f64>, BooleanError> {
    match op {
        BooleanOp::Union => topo::union(a, b, t),
        BooleanOp::Intersect => topo::intersect(a, b, t),
        BooleanOp::Subtract => topo::subtract(a, b, t),
    }
}

/// `op` on `a` and `b` builds at the volume `want`, and its mesh encloses
/// the volume it measures.
fn builds(
    what: &str,
    op: BooleanOp,
    operands: (&AtRestBody<f64>, &AtRestBody<f64>),
    want: f64,
    t: Tol,
) -> AtRestBody<f64> {
    builds_at((VOLUME_WIDTH, 2e-3), what, op, operands, want, t)
}

/// [`builds`], the volume asked at `width`, which a body thinner than
/// [`VOLUME_WIDTH`] serves needs narrower, and its bracket held to `share`
/// of the volume.
fn builds_at(
    (width, share): (f64, f64),
    what: &str,
    op: BooleanOp,
    operands: (&AtRestBody<f64>, &AtRestBody<f64>),
    want: f64,
    t: Tol,
) -> AtRestBody<f64> {
    let what = format!("{what}, {op:?}");
    let ran = run(op, operands, t);
    let built = ran.unwrap_or_else(|e| panic!("{what}: builds: {e:?}"));
    let body = &built.body().expect("never empty here").body;
    let measured = topo::mass_properties(body, t, topo::test_support::resolution(width))
        .expect("the body measures")
        .enclosure;
    let (volume, pad) = (measured.volume, measured.volume_pad);
    topo::test_support::assert_volume_near(&what, volume, pad, want, 1e-9);
    // Met or stopped short, the bracket is read at its own width, which
    // has to be narrow for the row to say anything.
    assert!(pad < share * want, "{what}: {volume} ± {pad}");
    let mesh = mesh::tessellate(body, DELTA, t).unwrap_or_else(|e| panic!("{what}: meshes: {e:?}"));
    mesh::validate::check_mesh(&mesh).unwrap_or_else(|e| panic!("{what}: {e:?}"));
    mesh::validate::check_volume(&mesh, volume, measured.surface_area, DELTA)
        .unwrap_or_else(|e| panic!("{what}: {e:?}"));
    body.clone()
}

fn every_operation_builds(what: &str, host: &Host, partner: &Partner, t: Tol) {
    for (op, want) in [
        (
            BooleanOp::Union,
            host.volume + partner.volume - partner.shared,
        ),
        (BooleanOp::Intersect, partner.shared),
        (BooleanOp::Subtract, host.volume - partner.shared),
    ] {
        builds(what, op, (&host.body, &partner.body), want, t);
    }
}

/// The middle of the rods, off the lofts' planes of symmetry.
const MID: P3 = [0.0, 0.03, 0.5];

/// **A level rod through a barrel builds every operation.**
///
/// Red against: a closed branch on a spline chart given no carrier; a
/// spline face's volume read off one loop.
#[test]
fn a_rod_through_a_barrel_builds() {
    let t = Tol::witness();
    let host = BARREL.host(t);
    let rod = Rod::through(MID, 0.2, 0.0, 0.0).partner(&host, t);
    every_operation_builds("barrel, level rod", &host, &rod, t);
}

/// The part above `z0` of the barrel drilled by the level rod of radius
/// `r`: its slice at a height, less a strip of the rod's chord there, by the
/// midpoint rule (on the rod's angle for the strip).
fn drilled_above(z0: f64, r: f64) -> f64 {
    let half = |z: f64| 1.0 + 1.2 * z * (1.0 - z);
    let n = 20_000;
    let rule = |from: f64, to: f64, f: &dyn Fn(f64) -> f64| {
        let step = (to - from) / f64::from(n);
        (0..n)
            .map(|k| f(from + step * (f64::from(k) + 0.5)))
            .sum::<f64>()
            * step
    };
    let barrel = rule(z0, 1.0, &|z| 4.0 * half(z).powi(2));
    let from = ((z0 - MID[2]) / r).asin();
    let hole = rule(from, PI / 2.0, &|a| {
        4.0 * (r * a.cos()).powi(2) * half(MID[2] + r * a.sin())
    });
    barrel - hole
}

/// **The drilled body is cut again across its hole**, by a level plane that
/// crosses the rim on each wall twice, so an edge of each rim is split
/// twice. Both parts build.
///
/// Red against: a split that leaves each part of a loop's edge the image of
/// the whole edge, which the part's own view of the loop does not pair with.
#[test]
fn a_drilled_barrel_is_cut_again_across_its_hole() {
    let t = Tol::witness();
    let host = BARREL.host(t);
    let rod = Rod::through(MID, 0.2, 0.0, 0.0).partner(&host, t);
    let drilled = builds(
        "barrel, level rod",
        BooleanOp::Subtract,
        (&host.body, &rod.body),
        host.volume - rod.shared,
        t,
    );
    let z0 = 0.55;
    let block = topo::test_support::brick::<f64>((-2.0, 2.0), (-2.0, 2.0), (-1.0, z0), t);
    let block = finished("the block", block, t);
    let cut = (&drilled, &block);
    builds(
        "drilled, upper part",
        BooleanOp::Subtract,
        cut,
        drilled_above(z0, 0.2),
        t,
    );
    builds(
        "drilled, lower part",
        BooleanOp::Intersect,
        cut,
        host.volume - rod.shared - drilled_above(z0, 0.2),
        t,
    );
}

/// Splits every edge of `body` that is a span of a loop twice, the second
/// time in the part the first left it, and reads what the splits owe: both
/// halves of each part hold a row over the part's own interval, and tier
/// 3's pcurve phase finds nothing.
fn loop_edges_split_twice(what: &str, body: &AtRestBody<f64>, t: Tol) {
    let certified = |body: &Body<f64>, edge| match body
        .get_curve_geom(body.get_edge(edge).expect("the edge").curve)
    {
        Some(topo::CurveGeom::Certified(c)) => c.clone(),
        _ => panic!("{what}: a certified edge"),
    };
    let mut body = body.clone().into_body();
    let on_a_loop: Vec<_> = (body.edges().map(|(edge, _)| edge))
        .filter(|&edge| {
            matches!(
                **certified(&body, edge).stored_carrier(),
                geom::Curve3::Periodic(_)
            )
        })
        .collect();
    assert!(!on_a_loop.is_empty(), "{what}: an edge on a loop");
    let mut parts = on_a_loop.clone();
    for edge in on_a_loop {
        for share in [0.6, 0.4] {
            let (t0, t1) = certified(&body, edge).params();
            let at = t0 + share * (t1 - t0);
            let made = body
                .split_edge(edge, at, t)
                .unwrap_or_else(|e| panic!("{what}: {edge:?} splits at {at}: {e:?}"));
            parts.push(made.new_edge);
        }
    }
    for edge in parts {
        let span = certified(&body, edge).params();
        let e = body.get_edge(edge).expect("the edge");
        for half in [e.he_plus, e.he_minus] {
            let row = body.pcurve(half).map(topo::PcurveCache::params);
            assert_eq!(row, Some(span), "{what}: {half:?}'s row");
        }
    }
    let band = geom_core::Band::linear(t).expect("the band");
    let findings = topo::pcurves::validate_pcurves(&body, band);
    assert!(findings.is_empty(), "{what}: {findings:?}");
}

/// **An edge on a loop splits, and its part splits again**: on a lofted
/// wall, whose image of it is a fit, and on a cylinder's, whose image is
/// projected, as the rod's is on both.
///
/// Red against: a split that leaves each part the image of the whole edge
/// (or one made on the whole edge's view), which no reader of the part
/// pairs with the part's own view of the loop.
#[test]
fn an_edge_on_a_drilled_rim_splits_twice() {
    let t = Tol::witness();
    let rod = Rod::through(MID, 0.2, 0.0, 0.0).body(t);
    let post = Rod {
        from: [0.0, 0.0, 0.0],
        along: [0.0, 0.0, 1.0],
        across: [0.6, 0.8, 0.0],
        r: 1.0,
        length: 1.0,
    };
    for (what, host) in [("a cylinder", post.body(t)), ("a barrel", BARREL.body(t))] {
        let drilled = run(BooleanOp::Subtract, (&host, &rod), t).expect("it builds");
        loop_edges_split_twice(what, &drilled.body().expect("never empty here").body, t);
    }
}

/// **A rod that stops inside the barrel** drills a blind hole, through one
/// wall.
#[test]
fn a_rod_into_a_barrel_builds() {
    let t = Tol::witness();
    let host = BARREL.host(t);
    let rod = Rod {
        from: [0.1, 0.03, 0.5],
        along: [1.0, 0.0, 0.0],
        across: [0.0, 1.0, 0.0],
        r: 0.2,
        length: 3.0,
    };
    let partner = Partner {
        body: rod.body(t),
        volume: rod.volume(),
        shared: rod.shared(&host, 0.0),
    };
    every_operation_builds("barrel, blind rod", &host, &partner, t);
}

/// **And through a twisted prism**, whose walls turn along the loop.
#[test]
fn a_rod_through_a_twisted_prism_builds() {
    let t = Tol::witness();
    let host = TWISTED.host(t);
    let rod = Rod::through(MID, 0.2, 0.0, 0.0).partner(&host, t);
    every_operation_builds("twisted, level rod", &host, &rod, t);
}

/// **And turned and tilted**, so no symmetry of the wall is the loop's.
#[test]
fn a_turned_and_tilted_rod_builds() {
    let t = Tol::witness();
    let host = BARREL.host(t);
    let rod = Rod::through(MID, 0.2, 0.2, 0.1).partner(&host, t);
    every_operation_builds("barrel, askew rod", &host, &rod, t);
    let steep = Rod::through(MID, 0.1, 0.6, 0.2).partner(&host, t);
    builds(
        "barrel, steep rod",
        BooleanOp::Intersect,
        (&host.body, &steep.body),
        steep.shared,
        t,
    );
}

#[test]
fn a_frustum_through_a_barrel_builds() {
    let t = Tol::witness();
    let host = BARREL.host(t);
    every_operation_builds("barrel, frustum", &host, &frustum(&host, t), t);
}

#[test]
fn a_donut_through_two_walls_builds() {
    let t = Tol::witness();
    let host = BARREL.host(t);
    // The barrel's own edge at mid-height: one loop on each wall there.
    let donut = donut(&host, [1.3, 1.3, 0.5], -0.75 * PI, t);
    every_operation_builds("barrel, donut round its corner", &host, &donut, t);
}

/// **A donut that crosses one wall twice builds**: two loops on one pair of
/// faces, each winding round the tube, which neither half of the donut
/// holds a whole turn of.
///
/// Red against: a listing that claims no winding for a loop its carrier
/// winds, which leaves the section certificate two loops it can clear by
/// nothing (`topo::boolean::section_cert`, W2).
#[test]
fn a_donut_twice_through_one_wall_builds() {
    let t = Tol::witness();
    let host = BARREL.host(t);
    let donut = donut(&host, [1.25, 0.03, 0.5], PI, t);
    every_operation_builds("barrel, donut across a wall", &host, &donut, t);
}

/// **A ball whose own meridians cross the loop**, its pole inside the wall.
#[test]
fn a_ball_across_a_wall_builds() {
    let t = Tol::witness();
    let host = BARREL.host(t);
    let ball = ball([1.25, 0.03, 0.55], 0.25, [1.0, 0.0, 0.0], t);
    every_operation_builds("barrel, ball", &host, &ball, t);
}

/// **A rational wall**, a quarter turn of a cylinder's.
#[test]
fn a_rod_through_a_rational_wall_builds() {
    let t = Tol::witness();
    let host = Host::round(t);
    let rod = Rod::through(MID, 0.2, 0.7, 0.0).partner(&host, t);
    every_operation_builds("lofted cylinder, rod", &host, &rod, t);
}

/// **A rod through a wall whose chart is oblique**, as a loft that leans
/// along its own walls has, drills it: each loop on it is once round.
///
/// Red against: a trace that reads its return to its start by a distance
/// taken through the chart's scales, which goes round several times, so
/// that its edges' ring winds wrong and the boolean refuses.
///
/// Leaning 8, at the coarsest ε, the section's tube may instead hold zero
/// over one of the long steps
/// (`work/sectarms/a-loop-on-an-oblique-chart-refuses-its-tube-at-a-coarse-eps.md`).
#[test]
fn a_rod_through_a_leaning_loft_builds() {
    let t = Tol::witness();
    for (lean, y, z) in [(2.0, 0.0, 0.0), (4.0, 0.2, -0.13), (8.0, 0.03, 0.07)] {
        let host = Host::leaning(lean, t);
        let rod = Rod::through([0.0, 0.5 * lean + y, 0.5 + z], 0.2, 0.0, 0.0).partner(&host, t);
        if lean == 8.0 && t.eps() >= 1e-6 {
            let ran = run(BooleanOp::Subtract, (&host.body, &rod.body), t);
            if let Err(BooleanError::Escalated(asked)) = &ran
                && asked.decided() == Some(geom_brep::SectionLimbRead::TubeTransversalityStraddle)
            {
                continue;
            }
        }
        builds(
            &format!("a loft leaning {lean}, a rod"),
            BooleanOp::Subtract,
            (&host.body, &rod.body),
            host.volume - rod.shared,
            t,
        );
    }
}

/// **Two rods through one wall**: the second meets a wall that already has
/// a hole.
#[test]
fn two_rods_through_one_wall_build() {
    let t = Tol::witness();
    let host = BARREL.host(t);
    let [one, two] =
        [-0.5, 0.45].map(|y| Rod::through([0.0, y, 0.5], 0.2, 0.0, 0.0).partner(&host, t));
    let less = host.volume - one.shared;
    let more = host.volume + one.volume - one.shared;
    for (op, first, both) in [
        (BooleanOp::Union, more, more + two.volume - two.shared),
        (BooleanOp::Subtract, less, less - two.shared),
    ] {
        let built = builds("barrel, a rod", op, (&host.body, &one.body), first, t);
        builds("barrel, a second rod", op, (&built, &two.body), both, t);
    }
}

/// **A loop beside the wall's own side**: a rod whose top runs under the
/// rim by 100 ε builds, and by 3 ε, inside the band, refuses undecided.
#[test]
fn a_loop_beside_the_walls_side_builds_or_is_undecided() {
    let t = Tol::witness();
    let host = BARREL.host(t);
    let under =
        |gap: f64| Rod::through([0.0, 0.03, 0.8 - gap * t.eps()], 0.2, 0.0, 0.0).partner(&host, t);
    let clear = under(100.0);
    builds(
        "barrel, a rod 100 eps under the rim",
        BooleanOp::Subtract,
        (&host.body, &clear.body),
        host.volume - clear.shared,
        t,
    );
    let ran = run(BooleanOp::Subtract, (&host.body, &under(3.0).body), t);
    assert!(
        matches!(ran, Err(BooleanError::Escalated(..))),
        "3 eps under the rim: {:?}",
        ran.map(|_| "it builds")
    );
}

/// **A loop 3 ε from the partner's own pole**, where its chart ends, is
/// undecided.
#[test]
fn a_loop_beside_the_balls_pole_is_undecided() {
    let t = Tol::witness();
    let host = BARREL.host(t);
    let wall = 1.3 - 1.2 * 0.3 * 0.3;
    let at = [wall + 3.0 * t.eps(), 0.03, 0.55];
    let ball = ball(at, 0.25, [0.0, 0.0, 1.0], t);
    let ran = run(BooleanOp::Intersect, (&host.body, &ball.body), t);
    assert!(
        matches!(ran, Err(BooleanError::Escalated(..))),
        "{:?}",
        ran.map(|_| "it builds")
    );
}

/// What an operation answers on a rod a few ε into the barrel's bulge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ThinGraze {
    /// It builds, at its volume.
    Builds,
    /// The result's volume is under what its quadrature reads, and nothing
    /// else is found.
    SignUnresolved,
    /// The rod's seam crosses the wall under the crossing search's floor.
    CrossingUnsettled,
    /// Where the rod's seam crosses the wall is read in band.
    Escalated,
}

impl ThinGraze {
    /// Whether the operation answered this. `Builds` is `builds_at`'s to
    /// hold, with the volume.
    fn is<B>(self, got: &Result<B, BooleanError>) -> bool {
        match (self, got) {
            (Self::Builds, Ok(_))
            | (Self::CrossingUnsettled, Err(BooleanError::SplineCrossingUnsettled { .. }))
            | (Self::Escalated, Err(BooleanError::Escalated(_))) => true,
            (Self::SignUnresolved, Err(BooleanError::ResultInvalid { findings })) => matches!(
                findings.as_slice(),
                [topo::ValidationError::VolumeSignUnresolved { .. }]
            ),
            _ => false,
        }
    }
}

/// **A thin loop**: a rod that grazes the barrel's bulge to a depth of
/// 0.01 builds in every operation. ∩ and ∖ lose the rod's seam between the
/// loop's two arcs, so each keeps a corner that the join reads and drops.
/// What the two share is a lens about half as thick as the graze is deep, so
/// its volume is asked at a width of 1e-4 of the depth: about 4e-4 of the
/// volume, which is a quarter of the depth by the lens's area.
///
/// At 30 ε deep the row states what each operation answers at each ε
/// ([`ThinGraze`]). At 1e-6 all build. The lens is asked there at ε, the
/// finest width there is, and the budget runs out short of it
/// (`work/quad/a-thin-lens-of-a-lofted-wall-misses-its-resolution.md`),
/// so its bracket is held only to exclude an empty body. That bar is a pin,
/// and no evidence for the lens's volume. At 1e-9 the union and the
/// difference build, and the lens, of 8e-16 m³, is too thin for the finish to
/// decide its volume's sign (the same row). At the least ε, 30 ε is under the crossing
/// search's own floor, and each refuses at the rod's seam crossing the wall.
#[test]
fn a_rod_grazing_the_bulge_builds() {
    let t = Tol::witness();
    let host = BARREL.host(t);
    for (depth, thin) in [(1e-2, (1e-6, 4e-4)), (30.0 * t.eps(), (t.eps(), 1.0))] {
        let rod = grazing(0.2, depth, t);
        let thick = (VOLUME_WIDTH, 2e-3);
        let operands = (&host.body, &rod.body);
        for (op, want, asked) in [
            (
                BooleanOp::Union,
                host.volume + rod.volume - rod.shared,
                thick,
            ),
            (BooleanOp::Intersect, rod.shared, thin),
            (BooleanOp::Subtract, host.volume - rod.shared, thick),
        ] {
            if depth < 1e-2 {
                let answers = match test_utils::eps_row(t.eps()).as_str() {
                    "1e-6" => ThinGraze::Builds,
                    "1e-9" if op == BooleanOp::Intersect => ThinGraze::SignUnresolved,
                    "1e-9" => ThinGraze::Builds,
                    "least" => ThinGraze::CrossingUnsettled,
                    _ => {
                        test_utils::vacuity::clause_not_asked(
                            "a_rod_grazing_the_bulge_builds",
                            "what a graze 30 ε deep answers",
                            "its answers are stated at 1e-6, 1e-9 and the least ε",
                        );
                        continue;
                    }
                };
                if answers != ThinGraze::Builds {
                    let got = run(op, operands, t).map(|_| "it builds");
                    assert!(
                        answers.is(&got),
                        "a rod {depth} deep, {op:?}: {answers:?} is stated, got {got:?}"
                    );
                    continue;
                }
            }
            let what = format!("barrel, a rod {depth} deep");
            builds_at(asked, &what, op, operands, want, t);
        }
    }
}

/// The volume the ball of radius `r` shares with the unit cylinder about
/// `y` on whose wall its centre is: over its slices square to `y`, two
/// circles' common area.
fn ball_inside_the_post(r: f64) -> f64 {
    let n = 200_000;
    (0..n)
        .map(|k| {
            let theta = PI * ((f64::from(k) + 0.5) / f64::from(n) - 0.5);
            let q = r * theta.cos();
            let area = q * q * (q / 2.0).acos() + (1.0 - q * q / 2.0).acos()
                - 0.5 * q * (4.0 - q * q).sqrt();
            area * q
        })
        .sum::<f64>()
        * PI
        / f64::from(n)
}

/// A host and a ball about a point of its wall: the two bodies, their
/// volumes and what they share, and the host's region near the ball.
struct OnTheWall<'a> {
    host: &'a AtRestBody<f64>,
    host_volume: f64,
    region: &'a dyn Fn(Point3<f64>) -> f64,
    centre: P3,
    r: f64,
    shared: f64,
}

impl OnTheWall<'_> {
    /// Each operation in both orders, with `ball` the ball as the pose turns
    /// it: `refused` says whether an outcome that is no body is one the pose
    /// may have. A body holds its volume and its points round the ball, and
    /// meshes on its boundary there. Answers how many of the six built.
    fn every_order(
        &self,
        what: &str,
        ball: Body<f64>,
        refused: impl Fn(&BooleanError) -> bool,
        t: Tol,
    ) -> usize {
        let (c, r) = (self.centre, self.r);
        let ball = finished("the ball", ball, t);
        let volume = 4.0 / 3.0 * PI * r.powi(3);
        let [x, y, z] = c;
        let within = membership::ball(Point3::new(x, y, z), r);
        let reach = 1.3 * r;
        let lattice = (
            Point3::new(x - reach, y - reach, z - reach),
            Point3::new(x + reach, y + reach, z + reach),
        );
        let mut built = 0;
        for host_first in [true, false] {
            let operands = if host_first {
                (self.host, &ball)
            } else {
                (&ball, self.host)
            };
            for op in [BooleanOp::Union, BooleanOp::Intersect, BooleanOp::Subtract] {
                let what = format!("{what}, host first {host_first}, {op:?}");
                if let Err(e) = run(op, operands, t) {
                    assert!(refused(&e), "{what}: {e:?}");
                    continue;
                }
                let first = if host_first { self.host_volume } else { volume };
                let want = match op {
                    BooleanOp::Union => self.host_volume + volume - self.shared,
                    BooleanOp::Intersect => self.shared,
                    BooleanOp::Subtract => first - self.shared,
                };
                let body = builds(&what, op, operands, want, t);
                let region = |p| {
                    let (h, b) = ((self.region)(p), within(p));
                    match op {
                        BooleanOp::Union => h.max(b),
                        BooleanOp::Intersect => h.min(b),
                        BooleanOp::Subtract if host_first => h.min(-b),
                        BooleanOp::Subtract => b.min(-h),
                    }
                };
                let left = membership::holds_the_points(&what, &body, &region, lattice, 6);
                assert!(left.is_empty(), "{what}: unplaced: {:?}", left[0]);
                let mesh = mesh::tessellate(&body, DELTA, t)
                    .unwrap_or_else(|e| panic!("{what}: meshes: {e:?}"));
                let (off, at) = furthest_off(&mesh, &region, (c, r));
                assert!(
                    off <= 2.0 * DELTA,
                    "{what}: the mesh is {off:e} off at {at:?}"
                );
                built += 1;
            }
        }
        built
    }
}

/// How far `mesh` stands off the boundary of `region` at most, and where,
/// over points of its triangles in the box about the ball `(c, r)` closer
/// together than an eighth of `r`. A mesh's volume is held to [`DELTA`]
/// times its area, more than the whole ball in the larger bodies here;
/// this sees a ball left out.
///
/// `region` reads up to √2 of a distance (a barrel's, along `x` where its
/// wall leans by 1), so a mesh within [`DELTA`] reads under twice that.
fn furthest_off(
    mesh: &mesh::Mesh,
    region: &impl Fn(Point3<f64>) -> f64,
    (c, r): (P3, f64),
) -> (f64, Point3<f64>) {
    let near = |p: Point3<f64>| {
        let off = p - Point3::new(c[0], c[1], c[2]);
        off.x.abs().max(off.y.abs()).max(off.z.abs()) <= 1.3 * r
    };
    let mut worst: Option<(f64, Point3<f64>)> = None;
    for corners in mesh.patches.iter().flat_map(|p| &p.triangles) {
        let [a, b, c] = corners.map(|i| mesh.positions[i as usize]);
        let (u, v) = (b - a, c - a);
        let longest = u.norm().max(v.norm()).max((v - u).norm());
        let n = (longest / (r / 8.0)).ceil().max(1.0);
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let cells = n as u32;
        for i in 0..=cells {
            for j in 0..=cells - i {
                let p = a + u * (f64::from(i) / n) + v * (f64::from(j) / n);
                let off = region(p).abs();
                if near(p) && worst.is_none_or(|(w, _)| w < off) {
                    worst = Some((off, p));
                }
            }
        }
    }
    worst.expect("a mesh has points by the ball")
}

fn never(_: &BooleanError) -> bool {
    false
}

/// A round post of radius 1 about `y`, from `-1` to `1`.
fn the_post() -> Rod {
    Rod {
        from: [0.0, -1.0, 0.0],
        along: [0.0, 1.0, 0.0],
        across: [-0.6, 0.0, 0.8],
        r: 1.0,
        length: 2.0,
    }
}

/// How far `p` is into [`the_post`].
fn in_the_post(p: Point3<f64>) -> f64 {
    (1.0 - p.x.hypot(p.z)).min(1.0 - p.y.abs())
}

/// The post's rows: [`the_post`], and a ball of radius `r` about a
/// point of its wall with its pole `tilt` off the ruling there, toward the
/// wall's normal. Answers as [`OnTheWall::every_order`].
fn ball_on_a_post(r: f64, tilt: f64, refused: impl Fn(&BooleanError) -> bool) -> usize {
    let t = Tol::witness();
    let post = the_post();
    let pose = OnTheWall {
        host: &post.body(t),
        host_volume: post.volume(),
        region: &in_the_post,
        centre: [1.0, 0.0, 0.0],
        r,
        shared: ball_inside_the_post(r),
    };
    let what = format!("post, ball {r}, pole {tilt:e} off the ruling");
    let pole = [tilt.sin(), tilt.cos(), 0.0];
    let ball = ball_poled(r, vec3(pose.centre), vec3(pole), t);
    pose.every_order(&what, ball, refused, t)
}

/// **A pole a hair off `y` is that far off it**, at `10⁻¹²` as at any tilt,
/// and a pole of any length turns the ball by its direction. The rows below
/// tilt a ball by a few ε.
#[test]
fn a_poled_ball_is_turned_by_the_tilt_it_is_given() {
    let t = Tol::witness();
    for (tilt, length) in [(1e-12, 1.0), (1e-9, 1.0), (1e-9, 3.0), (0.3, 0.5)] {
        let (s, c) = f64::sin_cos(tilt);
        let pole = vec3([length * s, length * c, 0.0]);
        let ball = ball_poled(1.0, vec3([0.0; 3]), pole, t);
        let top = (ball.vertex_points())
            .map(|(_, p)| p)
            .max_by(|a, b| a.y.total_cmp(&b.y))
            .unwrap();
        assert!(
            (top.x - s).abs() < 1e-3 * s,
            "{tilt:e}: the pole is at {top:?}"
        );
    }
}

/// **A ball about a point of a round post's wall, its poles on the ruling
/// there**, so that each arc of the section ends on a pole of the ball's
/// chart, builds in every operation and order, as the ball turned away does.
///
/// Red where an arc that ends on the pole has no image on the sphere's chart
/// (geom-brep's `pcurve_cache::projected`, "An end on the pole").
#[test]
fn a_ball_with_its_poles_on_a_posts_wall_builds() {
    for r in [0.2, 0.3] {
        assert_eq!(ball_on_a_post(r, 0.0, never), 6);
    }
}

/// **And with the poles off the wall by less than half of ε**, where the arc
/// ends on the pole all the same.
#[test]
fn a_ball_with_its_poles_within_eps_of_a_posts_wall_builds() {
    let eps = Tol::witness().eps();
    for tilt in [0.5, -0.5, 2.0] {
        assert_eq!(ball_on_a_post(0.2, tilt * eps, never), 6, "{tilt} eps");
    }
}

/// **And with the arc past the pole**, `2·10⁻⁴` from it.
#[test]
fn a_ball_with_its_poles_beside_a_posts_wall_builds() {
    assert_eq!(ball_on_a_post(0.2, 1e-3, never), 6);
}

/// **Between the two the pose is undecided, in every operation and order.**
/// The ball has a vertex at its pole, `0.2` of the tilt off the wall. Within
/// ε of the wall it is on it, and the arc that ends there runs up to ε from
/// the pole itself: the certificate charges its image `0.4` of the tilt
/// for that, so past a tilt of 2.5 ε it is in the band's gap. From 5 ε to 50 ε the vertex is, between ε and
/// 10 ε off the wall.
#[test]
fn a_ball_with_its_poles_in_the_gap_off_a_posts_wall_is_undecided() {
    let eps = Tol::witness().eps();
    let image = |e: &BooleanError| {
        let said = format!("{e:?}");
        matches!(e, BooleanError::ResultInvalid { .. })
            && said.contains("finding: Certify")
            && said.contains("error: Escalated")
    };
    let vertex = |e: &BooleanError| {
        matches!(e, BooleanError::Escalated { .. })
            && format!("{e:?}").contains("Coincidence(VertexOnCurvedFace")
    };
    for tilt in [3.0, 4.0] {
        assert_eq!(ball_on_a_post(0.2, tilt * eps, image), 0, "{tilt} eps");
    }
    // On the vertex gap's own edge, where rounding may leave either.
    let either = |e: &BooleanError| image(e) || vertex(e);
    assert_eq!(ball_on_a_post(0.2, 5.0 * eps, either), 0, "5 eps");
    for tilt in [6.0, 20.0, 49.0] {
        assert_eq!(ball_on_a_post(0.2, tilt * eps, vertex), 0, "{tilt} eps");
    }
}

/// Each operation in both orders of a barrel that bulges to `bulge` and a
/// ball of radius `r` about a point of its bulge, `y` off the barrel's plane
/// of symmetry, the poles along the wall's own edge. Answers as
/// [`OnTheWall::every_order`].
fn ball_on_a_barrel(bulge: f64, r: f64, y: f64, refused: impl Fn(&BooleanError) -> bool) -> usize {
    let t = Tol::witness();
    let host = Loft([(1.0, 0.0), (bulge, 0.0), (1.0, 0.0)]).host(t);
    let half = |z: f64| 1.0 + 4.0 * (bulge - 1.0) * z * (1.0 - z);
    let centre = [bulge, y, 0.5];
    let pose = OnTheWall {
        host: &host.body,
        host_volume: host.volume,
        region: &|p| {
            (half(p.z) - p.x.abs().max(p.y.abs()))
                .min(p.z)
                .min(1.0 - p.z)
        },
        centre,
        r,
        shared: ball_inside_the_barrel(bulge, centre, r),
    };
    let what = format!("barrel to {bulge}, ball {r} at y = {y}");
    let ball = ball_poled(r, vec3(centre), vec3([0.0, 1.0, 0.0]), t);
    pose.every_order(&what, ball, refused, t)
}

/// **And on a spline wall**, a barrel's at its bulge.
///
/// The ball's meridian touches the wall, and the side it leaves on is zero,
/// read off a chart point that a march settled. The wall leans by `8(b − 1)`
/// of that point's error, on the ball's diameter as the arm: at most `0.8` of
/// the error on the first barrel, and `4.8` on the second.
///
/// The second is red where the point is good to ε only: its side then reads
/// some 3 ε, in the band's gap.
#[test]
fn a_ball_with_its_poles_on_a_barrels_wall_builds() {
    for (bulge, r, y) in [(1.25, 0.2, 0.0), (1.25, 0.2, -0.3), (2.0, 0.3, 0.0)] {
        assert_eq!(
            ball_on_a_barrel(bulge, r, y, never),
            6,
            "to {bulge}, ball {r} at y = {y}"
        );
    }
}

/// **The mesh check sees a ball that is missing**: the post's own mesh does
/// not stand on the boundary of the post joined with a ball at its wall.
#[test]
fn a_mesh_with_the_ball_left_out_is_off_the_boundary() {
    let t = Tol::witness();
    let post = the_post();
    let mesh = mesh::tessellate(&post.body(t), DELTA, t).unwrap();
    let within = membership::ball(Point3::new(1.0, 0.0, 0.0), 0.2);
    let near = ([1.0, 0.0, 0.0], 0.2);
    let joined = |p: Point3<f64>| in_the_post(p).max(within(p));
    let cut = |p: Point3<f64>| in_the_post(p).min(-within(p));
    assert!(furthest_off(&mesh, &in_the_post, near).0 <= 2.0 * DELTA);
    assert!(furthest_off(&mesh, &joined, near).0 > 5.0 * DELTA);
    assert!(furthest_off(&mesh, &cut, near).0 > 5.0 * DELTA);
}

/// A ball of radius `¼` about `centre`, at the flat wall `y = 1` of a prism,
/// stored as a spline, its poles along `pole`. Answers as [`OnTheWall::every_order`].
fn ball_by_a_flat_wall(centre: P3, pole: P3, refused: impl Fn(&BooleanError) -> bool) -> usize {
    let t = Tol::witness();
    let r = 0.25;
    let past = r - (1.0 - centre[1]);
    let pose = OnTheWall {
        host: &finished("the prism", sweep::test_support::loft_prism(t), t),
        host_volume: 9.0,
        region: &|p| 1.0 - p.y,
        centre,
        r,
        shared: 4.0 / 3.0 * PI * r.powi(3) - PI * past * past * (3.0 * r - past) / 3.0,
    };
    let ball = ball_poled(r, vec3(centre), vec3(pole), t);
    pose.every_order("flat wall", ball, refused, t)
}

/// **And on a flat wall stored as a spline.**
#[test]
fn a_ball_with_its_poles_on_a_flat_spline_wall_builds() {
    assert_eq!(
        ball_by_a_flat_wall([0.0, 1.0, 1.0], [1.0, 0.0, 0.0], never),
        6
    );
}

/// **And with one pole on the wall and the other inside it.** What is kept of
/// the ball in three of the six reaches the inner pole along the ball's seam,
/// so its one loop passes both poles.
#[test]
fn a_ball_with_one_pole_on_a_flat_spline_wall_builds() {
    assert_eq!(
        ball_by_a_flat_wall([-0.15, 0.8, 1.0], [0.6, 0.8, 0.0], never),
        6
    );
}

/// **A rod far thinner than the wall it grazes**: 1000 ε into the bulge, of a
/// radius of 0.01 and 0.02, where the bulge bends to a radius of 0.42. The
/// march's settles start beside a touch of unlike curvatures and zigzag across
/// the flatter direction for many corrections before they land. Red with the
/// settle ended at a correction that finds no new lowest
/// (`SSI_MARCH_MUTANT=settle-ends-at-a-rise`), at 1e-9.
///
/// The row states what each operation answers at each ε ([`ThinGraze`]). All
/// build at 1e-6 and 1e-9. What the two share is asked at 1e-9 only that its
/// bracket excludes an empty body: the bracket is over half the volume wide,
/// though its middle is the lens's own
/// (`work/quad/a-thin-lens-of-a-lofted-wall-misses-its-resolution.md`).
/// At the least ε each refuses in band, by where the rod's seam crosses the
/// wall.
#[test]
fn a_thin_rod_grazing_the_bulge_builds() {
    let t = Tol::witness();
    let host = BARREL.host(t);
    let row = test_utils::eps_row(t.eps());
    let share = if row == "1e-9" { 1.0 } else { 1e-2 };
    for r in [0.01, 0.02] {
        let rod = grazing(r, 1e3 * t.eps(), t);
        let what = format!("barrel, a rod of radius {r}, 1000 ε deep");
        let operands = (&host.body, &rod.body);
        let thick = (VOLUME_WIDTH, 2e-3);
        for (op, want, asked) in [
            (
                BooleanOp::Union,
                host.volume + rod.volume - rod.shared,
                thick,
            ),
            (BooleanOp::Intersect, rod.shared, (1e-6, share)),
            (BooleanOp::Subtract, host.volume - rod.shared, thick),
        ] {
            if row != "least" {
                builds_at(asked, &what, op, operands, want, t);
                continue;
            }
            let got = run(op, operands, t).map(|_| "it builds");
            assert!(
                ThinGraze::Escalated.is(&got),
                "{what}, {op:?}: it escalates at the least ε, got {got:?}"
            );
        }
    }
}

/// **Where a rod's record is anchored on its axis is no width of its lens**
/// (`[geom-brep.face-anchored]`): of a rod whose foot, its cylinder's origin,
/// is a kilometre below the wall it grazes, the lens's cap reads a flux no
/// wider than its area's own width at the rod's size. Red with the origin's
/// distance along the axis kept in the lever of the cap's chart term
/// (`topo::props`' `ChartArea`).
#[test]
fn a_rod_rooted_a_kilometre_down_reads_its_cap_at_the_cap() {
    let t = Tol::witness();
    let host = BARREL.host(t);
    let r = 0.2;
    let rod = grazing_from(-1e3, r, 1e-2, t);
    let built = run(BooleanOp::Intersect, (&host.body, &rod.body), t)
        .unwrap_or_else(|e| panic!("the lens builds: {e:?}"));
    let body = &built.body().expect("never empty here").body;
    let caps: Vec<_> = body
        .faces()
        .filter(|&(_, face)| {
            matches!(
                body.get_surface(face.surface),
                Ok(geom::Surface::Cylinder { .. })
            )
        })
        .map(|(key, _)| topo::test_support::face_reading(body, key, t, 1e-3).expect("it reads"))
        .collect();
    let [cap] = caps.as_slice() else {
        panic!("one cap of the rod: {caps:?}");
    };
    assert!(
        cap.flux_pad <= 10.0 * r * cap.area_pad,
        "a flux of {} ± {} beside an area of {} ± {}",
        cap.flux,
        cap.flux_pad,
        cap.area,
        cap.area_pad
    );
}
