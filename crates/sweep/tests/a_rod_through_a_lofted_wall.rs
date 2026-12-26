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

/// The part of the ball of radius `r` about `c` inside the barrel's wall
/// `x = 1.3 − 1.2(z − ½)²`, clear of its other faces: its slice at a height
/// is a disc cut by a line, integrated by the midpoint rule.
fn ball_inside_the_barrel(c: P3, r: f64) -> f64 {
    let n = 200_000;
    (0..n)
        .map(|k| {
            let theta = PI * ((f64::from(k) + 0.5) / f64::from(n) - 0.5);
            let rho = r * theta.cos();
            let d = 1.3 - 1.2 * (c[2] + r * theta.sin() - 0.5).powi(2) - c[0];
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
        shared: ball_inside_the_barrel(c, r),
    }
}

/// An upright rod of radius 0.2 outside the barrel's wall but for `depth`
/// at the wall's bulge, which it meets in a thin loop; its seam faces the
/// wall. What it shares: over `x` from its near side, a slot of the rod's
/// chord by the bulge's height there.
fn grazing(depth: f64, t: Tol) -> Partner {
    let r = 0.2;
    let axis = 1.3 + r - depth;
    let rod = Rod {
        from: [axis, 0.03, -1.0],
        along: [0.0, 0.0, 1.0],
        across: [1.0, 0.0, 0.0],
        r,
        length: 3.0,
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

/// **A thin loop**: a rod that grazes the barrel's bulge to a depth of
/// 0.01 builds in every operation. ∩ and ∖ lose the rod's seam between the
/// loop's two arcs, so each keeps a corner that the join reads and drops.
/// What the two share is a lens about half as thick as the graze is deep, so
/// its volume is asked at a width of 1e-4 of the depth: about 4e-4 of the
/// volume, which is a quarter of the depth by the lens's area.
///
/// At 30 ε deep each builds, or refuses at the section, whose search cannot
/// part so small a loop from a touch, or, where 30 ε is under the crossing
/// search's own floor (at 1e-12), at the rod's seam crossing the wall. The
/// lens is asked there at ε, the finest width there is, and the budget runs
/// out short of it
/// (`work/quad/a-spline-walls-half-width-grows-with-its-distance-from-the-shells-reference.md`),
/// so its bracket is held only to exclude an empty body. That bar is a pin,
/// and no evidence for the lens's volume, and it is read at 1e-6 alone: at
/// 1e-9 and 1e-12 a graze so shallow refuses.
#[test]
fn a_rod_grazing_the_bulge_builds() {
    let t = Tol::witness();
    let host = BARREL.host(t);
    for (depth, thin) in [(1e-2, (1e-6, 4e-4)), (30.0 * t.eps(), (t.eps(), 1.0))] {
        let rod = grazing(depth, t);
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
                let refused = match run(op, operands, t) {
                    // The section's whole reading, which accounts for every
                    // cell or refuses.
                    Err(BooleanError::GermSectionUnbuilt { why, .. }) => {
                        format!("{why:?}").starts_with("Refused(Unaccounted")
                    }
                    Err(BooleanError::SplineCrossingUnsettled { .. }) => true,
                    _ => false,
                };
                if refused {
                    continue;
                }
            }
            let what = format!("barrel, a rod {depth} deep");
            builds_at(asked, &what, op, operands, want, t);
        }
    }
}

fn probe_body(name: &str, body: &Body<f64>, res: f64, t: Tol) {
    use topo::test_support as ts;
    println!("== {name} res {res:e}");
    let band = geom_core::Band::linear(t).unwrap();
    for (s, regions) in ts::region_carries_of(body, band) {
        for (faces, c) in regions {
            println!("  {s:?} region {faces:?} carried {:?}", c.map(|c| c.0));
        }
    }
    let refs = ts::shell_references(body);
    println!("  refs {refs:?}");
    match ts::mass_properties_with_face_terms(body, t, ts::resolution(res)) {
        Ok((m, terms)) => {
            println!(
                "  mp {:?} V {:e} pad {:e} S {:e}",
                m.stop, m.enclosure.volume, m.enclosure.volume_pad, m.enclosure.surface_area
            );
            for (f, x, p) in terms {
                println!("   {f:?} flux {x:e} pad {p:e}");
            }
        }
        Err(e) => println!("  mp {e:?}"),
    }
    let pts: Vec<Point3<f64>> = body
        .vertices()
        .map(|(k, _)| body.vertex_points().find(|v| v.0 == k).unwrap().1)
        .collect();
    let n = pts.len() as f64;
    let mean = pts
        .iter()
        .fold(Vec3::zero(), |a, p| a + (*p - Point3::origin()))
        / n;
    let mut about: Vec<(String, Point3<f64>)> = vec![
        ("ref".into(), refs[0].1),
        ("mean".into(), Point3::origin() + mean),
        ("origin".into(), Point3::origin()),
    ];
    for (i, p) in pts.iter().take(8).enumerate() {
        about.push((format!("v{i}"), *p));
    }
    for (f, face) in body.faces() {
        let kind = body.face_surface(f).map(|s| s.kind());
        println!("  face {f:?} {kind:?} rings {}", face.rings.len());
        for (who, c) in &about {
            for round in [Some(0), Some(1), Some(2), None] {
                match ts::face_flux_at(body, f, t, res, *c, round) {
                    Ok((x, p, a, ap, next)) => println!(
                        "   {who} ({:.4},{:.4},{:.4}) r{round:?}: flux {x:.4e} pad {p:.4e} area {a:.4e} ± {ap:.1e} next {next:?}",
                        c.x, c.y, c.z
                    ),
                    Err(e) => println!("   {who} {round:?} {e:?}"),
                }
            }
        }
    }
}

#[test]
fn zz_probe() {
    let t = Tol::witness();
    let host = TWISTED.host(t);
    let env = |k: &str, d: f64| std::env::var(k).ok().map_or(d, |v| v.parse().unwrap());
    let (s, c) = 0.15f64.sin_cos();
    let y = env("Y", 0.3);
    let at = [c - y * s, s + y * c, env("Z", 0.5)];
    for (name, pole) in [("z", [0.0, 0.0, 1.0]), ("x", [1.0, 0.0, 0.0])] {
        let b = finished("ball", ball_poled(0.2, vec3(at), vec3(pole), t), t);
        match run(BooleanOp::Intersect, (&host.body, &b), t) {
            Ok(got) => probe_body(name, &got.body().unwrap().body, ts_res(t), t),
            Err(e) => println!("{name}: {:.300}", format!("{e:?}")),
        }
    }
}

fn ts_res(t: Tol) -> f64 {
    topo::test_support::pinned_len(t)
}

#[test]
fn zz_lens() {
    let t = Tol::witness();
    let host = BARREL.host(t);
    let env = |k: &str, d: f64| std::env::var(k).ok().map_or(d, |v| v.parse().unwrap());
    let depth = env("D", 30.0) * t.eps();
    let r = 0.2;
    let (s, c) = env("SEAM", 0.0).sin_cos();
    let rod = Rod {
        from: [1.3 + r - depth, 0.03, -1.0],
        along: [0.0, 0.0, 1.0],
        across: [c, s, 0.0],
        r,
        length: 3.0,
    };
    println!("shared {:e}", grazing(depth, t).shared);
    match run(BooleanOp::Intersect, (&host.body, &rod.body(t)), t) {
        Ok(got) => probe_body(
            "lens",
            &got.body().unwrap().body,
            env("RES", 1.0) * t.eps(),
            t,
        ),
        Err(e) => println!("{:.300}", format!("{e:?}")),
    }
}

/// Over each rotation of the stored faces: stop, pad, and the least power
/// of two of the kernel's budget that meets.
fn zz_rot(name: &str, body: &Body<f64>, t: Tol) {
    use topo::test_support as ts;
    let n = *ts::rotate_shell_faces(&mut body.clone(), 0)
        .iter()
        .max()
        .unwrap();
    for k in 0..n {
        let mut b = body.clone();
        ts::rotate_shell_faces(&mut b, k);
        let refs = ts::shell_references(&b);
        let c = refs[0].1;
        let clock = std::time::Instant::now();
        let m = ts::mass_properties_with_face_terms(&b, t, ts::pinned_resolution(t)).map(|m| m.0);
        let took = clock.elapsed().as_secs_f64();
        let mut need = None;
        for p in -12..4 {
            let w = (geom_brep::props::quad::KERNEL_QUESTION_WORK as f64 * 2f64.powi(p)) as usize;
            let q = ts::pinned_resolution::<f64>(t)
                .settle
                .within(topo::Budget::work(w));
            if let Ok((m, _)) = ts::mass_properties_with_face_terms(&b, t, q) {
                if format!("{:?}", m.stop).starts_with("Met") {
                    need = Some(p);
                    break;
                }
            }
        }
        match m {
            Ok(m) => println!(
                "{name} k{k} ref ({:.3},{:.3},{:.3}) {:?} V {:.12e} pad {:.3e} need 2^{need:?} {took:.2}s",
                c.x, c.y, c.z, m.stop, m.enclosure.volume, m.enclosure.volume_pad
            ),
            Err(e) => println!("{name} k{k} {:.200}", format!("{e:?}")),
        }
    }
}

#[test]
fn zz_rotations() {
    let t = Tol::witness();
    let host = TWISTED.host(t);
    let (s, c) = 0.15f64.sin_cos();
    let ops = [BooleanOp::Intersect, BooleanOp::Subtract];
    for y in [-0.4f64, -0.2, 0.1, 0.2, 0.3, 0.5] {
        let at = [c - y * s, s + y * c, 0.5];
        for (pn, pole) in [
            ("z", [0.0, 0.0, 1.0]),
            ("x", [1.0, 0.0, 0.0]),
            ("y", [0.0, 1.0, 0.0]),
            ("d", [0.6, 0.0, 0.8]),
        ] {
            let b = finished("ball", ball_poled(0.2, vec3(at), vec3(pole), t), t);
            for op in ops {
                let name = format!("ball y{y} pole {pn} {op:?}");
                match run(op, (&host.body, &b), t) {
                    Ok(got) => zz_rot(&name, &got.body().unwrap().body, t),
                    Err(e) => println!("{name}: {:.160}", format!("{e:?}")),
                }
            }
        }
    }
    for (hn, h) in [("barrel", BARREL), ("twisted", TWISTED)] {
        let host = h.host(t);
        let rod = Rod::through(MID, 0.2, 0.0, 0.0).body(t);
        for op in ops {
            let name = format!("{hn} rod {op:?}");
            match run(op, (&host.body, &rod), t) {
                Ok(got) => zz_rot(&name, &got.body().unwrap().body, t),
                Err(e) => println!("{name}: {:.160}", format!("{e:?}")),
            }
        }
    }
}

#[test]
fn zz_lever() {
    use topo::test_support as ts;
    let t = Tol::witness();
    let host = TWISTED.host(t);
    let y = 0.3;
    let (s, c) = 0.15f64.sin_cos();
    let at = [c - y * s, s + y * c, 0.5];
    let b = finished("ball", ball_poled(0.2, vec3(at), Vec3::unit_z(), t), t);
    let got = run(BooleanOp::Intersect, (&host.body, &b), t).unwrap();
    let body = &got.body().unwrap().body;
    let n = Vec3::new(c, s, 0.0);
    let u = Vec3::new(-s, c, 0.0);
    for (f, _) in body.faces() {
        println!("{f:?} {:?}", body.face_surface(f).map(|s| s.kind()));
        for (dn, d) in [("n", n), ("u", u), ("z", Vec3::unit_z())] {
            for k in [0.0, 1.0, 2.0, 4.0, 8.0, 16.0, 64.0] {
                let p = Point3::new(at[0], at[1], at[2]) + d * (0.2 * k);
                let row: Vec<String> = [0, 1, 2, 3, 5]
                    .iter()
                    .map(|&r| match ts::face_flux_at(body, f, t, 1e-9, p, Some(r)) {
                        Ok(x) => format!("{:.2e}", x.1),
                        Err(_) => "-".into(),
                    })
                    .collect();
                println!("  {dn} {k}: {row:?}");
            }
        }
    }
}

#[test]
fn zz_far() {
    let t = Tol::witness();
    let env = |k: &str, d: f64| std::env::var(k).ok().map_or(d, |v| v.parse().unwrap());
    let l = env("L", 6.0);
    let h = env("H", 0.3);
    let r = env("R", 0.1);
    let post = Loft([(h, 0.0), (h, 0.15), (h, 0.3)]);
    let slab = topo::test_support::brick::<f64>(
        (-l - 1.0, l + 1.0),
        (-env("W", 1.0), env("W", 1.0)),
        (-env("DEEP", 0.5), 0.0),
        t,
    );
    let mut body = finished("slab", slab, t);
    let (s, c) = 0.15f64.sin_cos();
    for x in [-l, l] {
        let y = env("Y", 0.05);
        let at = [h * c - y * s, h * s + y * c, 0.5];
        let ball = finished("ball", ball_poled(r, vec3(at), Vec3::unit_z(), t), t);
        let dented = run(BooleanOp::Subtract, (&post.body(t), &ball), t);
        let dented = match dented {
            Ok(d) => d.body().unwrap().body.clone(),
            Err(e) => return println!("dent {:.200}", format!("{e:?}")),
        };
        let m = geom_core::test_support::rigid(&Affine3::translation(Vec3::new(x, 0.0, 0.0)), t);
        let dented = finished("moved", topo::transform_rigid(&dented, &m).unwrap(), t);
        body = match run(BooleanOp::Union, (&body, &dented), t) {
            Ok(d) => d.body().unwrap().body.clone(),
            Err(e) => return println!("union {:.200}", format!("{e:?}")),
        };
    }
    for (_, regions) in
        topo::test_support::region_carries_of(&body, geom_core::Band::linear(t).unwrap())
    {
        for (f, c) in &regions {
            use geom_core::test_support::RawEnds as _;
            println!(
                "  {f:?} {:?} {:?}",
                body.face_surface(f[0]).map(|s| s.kind()).ok(),
                c.map(|(p, c)| (p, c.lo(), c.hi() - c.lo()))
            );
        }
    }
    zz_rot(&format!("far {l}"), &body, t);
}

#[test]
fn zz_scan() {
    use topo::test_support as ts;
    let t = Tol::witness();
    let host = TWISTED.host(t);
    let (s, c) = 0.15f64.sin_cos();
    for i in 0..26 {
        let y = -0.25 + 0.015 * f64::from(i);
        let at = [c - y * s, s + y * c, 0.5];
        for (name, pole) in [("z", [0.0, 0.0, 1.0]), ("x", [1.0, 0.0, 0.0])] {
            let b = finished("ball", ball_poled(0.2, vec3(at), vec3(pole), t), t);
            let got = match run(BooleanOp::Intersect, (&host.body, &b), t) {
                Ok(got) => got,
                Err(e) => {
                    println!("{name} y{y:.3}: {:.120}", format!("{e:?}"));
                    continue;
                }
            };
            let body = &got.body().unwrap().body;
            let spans: Vec<usize> = body
                .curves()
                .map(|(_, c)| c)
                .map(|c| match c {
                    topo::CurveGeom::Certified(c) => match &**c.stored_carrier() {
                        geom::Curve3::Periodic(p) => format!("{p:?}").len(),
                        geom::Curve3::Nurbs(p) => format!("{p:?}").len(),
                        _ => 0,
                    },
                    _ => 0,
                })
                .collect();
            let (m, terms) =
                ts::mass_properties_with_face_terms(body, t, ts::pinned_resolution(t)).unwrap();
            println!(
                "{name} y{y:.3} {:?} V {:e} pad {:e} {:?} chars {spans:?}",
                m.stop,
                m.enclosure.volume,
                m.enclosure.volume_pad,
                terms.iter().map(|x| (x.1, x.2)).collect::<Vec<_>>()
            );
            if format!("{:?}", m.stop).starts_with("Met") {
                continue;
            }
            let q = ts::pinned_resolution::<f64>(t)
                .settle
                .within(topo::Budget::work(
                    geom_brep::props::quad::KERNEL_QUESTION_WORK * 2,
                ));
            let (m, _) = ts::mass_properties_with_face_terms(body, t, q).unwrap();
            println!("   twice: {:?} pad {:e}", m.stop, m.enclosure.volume_pad);
            let refs = ts::shell_references(body);
            for (f, _) in body.faces() {
                for (who, p) in [
                    ("ref", refs[0].1),
                    ("centre", Point3::new(at[0], at[1], at[2])),
                ] {
                    println!(
                        "   {f:?} {who} {:?}",
                        ts::face_flux_at(body, f, t, 2.0 * t.eps(), p, None)
                    );
                }
            }
        }
    }
}

#[test]
fn zz_work() {
    use topo::test_support as ts;
    let t = Tol::witness();
    let host = TWISTED.host(t);
    let (s, c) = 0.15f64.sin_cos();
    for y in [-0.055, -0.04, -0.025, 0.05, 0.3] {
        let at = [c - y * s, s + y * c, 0.5];
        for (name, pole) in [("z", [0.0, 0.0, 1.0]), ("x", [1.0, 0.0, 0.0])] {
            let b = finished("ball", ball_poled(0.2, vec3(at), vec3(pole), t), t);
            let got = run(BooleanOp::Intersect, (&host.body, &b), t).unwrap();
            let body = &got.body().unwrap().body;
            println!("{name} y{y:.3}");
            let (m, terms) =
                ts::mass_properties_with_face_terms(body, t, ts::pinned_resolution(t)).unwrap();
            println!(
                "   {:?} pad {:e} {:?}",
                m.stop,
                m.enclosure.volume_pad,
                terms.iter().map(|x| x.2).collect::<Vec<_>>()
            );
            if std::env::var("REACH").is_ok() {
                continue;
            }
            for (f, _) in body.faces() {
                println!("   {f:?} {:?}", body.face_surface(f).map(|s| s.kind()));
                let p = Point3::new(at[0], at[1], at[2]);
                for r in [0, 1, 4, 8, 9, 10] {
                    let x = ts::face_flux_at(body, f, t, t.eps(), p, Some(r));
                    println!("     r{r} pad {:?}", x.map(|x| x.1).ok());
                }
            }
            for (_, c) in body.curves() {
                if let topo::CurveGeom::Certified(c) = c {
                    println!(
                        "   edge {:?} {:.100}",
                        c.params(),
                        format!("{:?}", c.stored_carrier())
                    );
                }
            }
        }
    }
}
