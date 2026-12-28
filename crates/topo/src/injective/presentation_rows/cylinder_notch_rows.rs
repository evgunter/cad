//! **A cylinder's reflex corner of two conics' arcs, one shared, read in two
//! pieces** ([`present_notch`], [`notch_apart`]).
//!
//! Every row is of two unit cylinders through the conic `y = z`: the wall `A`
//! about `z` and its partner `B` about `y`. Their faces meet at the vertex `V`
//! at `(cos φ, sin φ, sin φ)`, share an arc of that conic there, and each has
//! one more edge, an arc of an ellipse of its own that leaves `V` at a chosen
//! angle. The two cylinders meet in that conic and in `y = −z`, which passes
//! `V` at `φ = 0` alone, where the two are tangent. So what the two faces
//! share about `V` is known in closed form ([`Pose::meet`]): off the shared
//! arc, they meet along the parts of those two conics that both faces hold.

use core::f64::consts::{FRAC_PI_2, PI};

use super::*;

/// Which of the two cylinders.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Rod {
    A,
    B,
}

/// The axes `(e₁, e₂, axis)` of a cylinder's chart: `(cos u, sin u, v)`.
fn axes(on: Rod) -> [Vec3<f64>; 3] {
    let v = Vec3::new;
    let (x, y, z) = (v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0), v(0.0, 0.0, 1.0));
    match on {
        Rod::A => [x, y, z],
        Rod::B => [x, z, -y],
    }
}

/// A face's sector about `V`, in its chart from `u` toward `v`: from the
/// angle `from` round by `sweep`, each of its two edges leaving along one.
#[derive(Clone, Copy, Debug)]
struct Sector {
    from: f64,
    sweep: f64,
}

impl Sector {
    /// Whether the direction `a` is inside the sector, or on its far edge.
    fn holds(self, a: f64) -> bool {
        let off = (a - self.from).rem_euclid(TURN);
        off > 1e-9 && off < self.sweep + 1e-9
    }

    fn end(self) -> f64 {
        self.from + self.sweep
    }
}

/// Two faces about `V`.
#[derive(Clone, Copy, Debug)]
struct Pose {
    /// `V`'s place on the shared conic.
    phi: f64,
    /// Whether the shared arc runs from `V` toward greater `φ`.
    onward: bool,
    /// `A`'s sector's sweep from the shared arc, and which way round it is.
    a: (f64, bool),
    /// `B`'s, likewise.
    b: (f64, bool),
    /// The whole turns the cell of `A`, its shared edge's row and its own
    /// edge's are stored off one another.
    lifts: [f64; 3],
}

impl Pose {
    /// `A` leaning `a` degrees round from the shared arc, `B` `b` degrees,
    /// each to the left where it is positive.
    fn of(phi: f64, onward: bool, a: f64, b: f64) -> Self {
        let sweep = |d: f64| (d.abs().to_radians(), d > 0.0);
        Self {
            phi,
            onward,
            a: sweep(a),
            b: sweep(b),
            lifts: [0.0; 3],
        }
    }

    /// The angle the shared conic leaves `V` at in the chart of `on`, the way
    /// its arc runs.
    fn arc_angle(self, on: Rod) -> f64 {
        let slope = match on {
            Rod::A => self.phi.cos(),
            Rod::B => -self.phi.cos(),
        };
        slope.atan() + if self.onward { 0.0 } else { PI }
    }

    fn sector(self, on: Rod) -> Sector {
        let (sweep, left) = match on {
            Rod::A => self.a,
            Rod::B => self.b,
        };
        let e = self.arc_angle(on);
        Sector {
            from: if left { e } else { e - sweep },
            sweep,
        }
    }

    /// **Where an edge of `on` leaving `V` at `angle` stands `r` from `V` in
    /// the chart**: the angle round `V` of its point there. `shared` for
    /// `y = z`'s arc, which is `v = ±(sin(φ + u) − sin φ)` from `V`; the
    /// face's own is `v = tan(angle)·sin u`.
    fn edge_at(self, on: Rod, angle: f64, shared: bool, r: f64) -> f64 {
        let ahead = angle.cos().signum();
        let height = |u: f64| {
            if shared {
                let up = (self.phi + u).sin() - self.phi.sin();
                if on == Rod::A { up } else { -up }
            } else {
                angle.tan() * u.sin()
            }
        };
        let (mut lo, mut hi) = (0.0, r);
        for _ in 0..50 {
            let m = 0.5 * (lo + hi);
            if m.hypot(height(ahead * m)) < r {
                lo = m;
            } else {
                hi = m;
            }
        }
        height(ahead * lo).atan2(ahead * lo)
    }

    /// Whether the face of `on` holds the chart point `q` from `V`, clear of
    /// both its edges by `clear` metres.
    fn holds(self, on: Rod, q: [f64; 2], clear: f64) -> bool {
        let r = q[0].hypot(q[1]);
        let (sector, left) = match on {
            Rod::A => (self.sector(on), self.a.1),
            Rod::B => (self.sector(on), self.b.1),
        };
        let from = self.edge_at(on, sector.from, left, r);
        let end = self.edge_at(on, sector.end(), !left, r);
        let turned = |a: f64| (a - from).rem_euclid(TURN);
        let (at, sweep) = (turned(q[1].atan2(q[0])), turned(end));
        r * at > clear && r * (sweep - at) > clear
    }

    /// **Whether the two faces meet off the shared arc in the cells reaching
    /// `d` about `V`**, ten bands clear of every edge: whether some point of
    /// `y = z` or `y = −z`, which hold all that the two cylinders share, is in
    /// both faces and both cells. Each conic is walked through `A`'s cell in 120 steps.
    fn meet(self, d: f64) -> bool {
        let clear = 10.0 * band().escalate();
        [1.0, -1.0].into_iter().any(|sign| {
            (-60..=60).any(|k| {
                let y_at = self.phi + d * f64::from(k) / 60.0;
                let on_a = [y_at - self.phi, sign * y_at.sin() - self.phi.sin()];
                let on_b = [sign * y_at - self.phi, self.phi.sin() - y_at.sin()];
                let in_cell = |q: [f64; 2]| q[0].abs().max(q[1].abs()) <= d;
                in_cell(on_a)
                    && in_cell(on_b)
                    && on_a[0].hypot(on_a[1]) > clear
                    && self.holds(Rod::A, on_a, clear)
                    && self.holds(Rod::B, on_b, clear)
            })
        })
    }

    /// **How far the two faces stand apart at order one, where the cylinders
    /// are tangent** (`φ = 0`): the angle the two sectors leave open between
    /// their own edges in the tangent plane, less than zero where they
    /// overlap.
    fn room(self) -> f64 {
        if self.a.1 == self.b.1 {
            -1.0
        } else {
            TURN - self.a.0 - self.b.0
        }
    }

    fn surface(self, on: Rod) -> Surface<Interval> {
        let [e1, e2, axis] = axes(on);
        let u = self.phi - PI;
        Surface::Cylinder {
            frame: geom::Frame::new(
                origin(),
                axis.map(at),
                (e1 * u.cos() + e2 * u.sin()).map(at),
            ),
            radius: geom::Radius::fixture(iv0(1.0), Tol::witness()),
        }
    }

    /// `V`'s chart point on `on`: its `u` is a half turn, where the chart's
    /// azimuth comes round.
    fn at_v(self, on: Rod) -> (f64, f64) {
        let v = match on {
            Rod::A => self.phi.sin(),
            Rod::B => -self.phi.sin(),
        };
        (PI, v)
    }

    /// The face's edge that leaves `V` at `angle`, out along the loop or in
    /// along it, half a radian long: `y = z`'s arc, or its own ellipse's.
    fn rim(self, on: Rod, n: u64, far: u64, angle: f64, out: bool) -> Rim {
        let [e1, e2, axis] = axes(on);
        let (u_v, v_v) = self.at_v(on);
        // The section `v = v_V + m·sin(u − u_V)`, an ellipse with an end of
        // its minor axis at `V`; the shared one is `y = z` itself.
        // In the chart it is `(u₀ + t, v₀ + m·cos t)`.
        let (carrier, t_v, (v0, m)) = if n == 1 {
            let [x, y, z] = axes(Rod::A);
            let sign = if on == Rod::A { 1.0 } else { -1.0 };
            (
                ellipse(Vec3::new(0.0, 0.0, 0.0), y + z, x),
                self.phi - FRAC_PI_2,
                (0.0, sign),
            )
        } else {
            let p = e1 * self.phi.cos() + e2 * self.phi.sin();
            let q = e2 * self.phi.cos() - e1 * self.phi.sin();
            (
                ellipse(axis * v_v, q + axis * angle.tan(), p),
                -FRAC_PI_2,
                (v_v, angle.tan()),
            )
        };
        let lift = match (on, n) {
            (Rod::B, _) => 0.0,
            (Rod::A, 1) => self.lifts[1] * TURN,
            (Rod::A, _) => self.lifts[2] * TURN,
        };
        let ahead = angle.cos() > 0.0;
        let span = if ahead {
            (t_v, t_v + 0.5)
        } else {
            (t_v - 0.5, t_v)
        };
        Rim {
            key: edge(n),
            arc: Some(RunEdge::new(carrier, (iv0(span.0), iv0(span.1)))),
            ends: if ahead { [1, far] } else { [far, 1] }.map(vertex),
            uses: vec![Use {
                plus: ahead == out,
                image: None,
                iso: None,
                curve: Some(ChartCurve::harmonic_for_tests(harmonic(
                    [u_v - t_v + lift, v0],
                    1.0,
                    (m, 0.0, 0.0),
                ))),
            }],
            ..Rim::bare()
        }
    }

    fn face(self, on: Rod) -> Boundary {
        let sector = self.sector(on);
        let left = match on {
            Rod::A => self.a.1,
            Rod::B => self.b.1,
        };
        let own = if on == Rod::A { 2 } else { 3 };
        // The loop leaves `V` along the sector's first angle.
        let other = if left { sector.end() } else { sector.from };
        let rims = vec![
            self.rim(on, 1, 4, self.arc_angle(on), left),
            self.rim(on, own, own + 3, other, !left),
        ];
        let point = |r: &Rim, v: u64| {
            let (c, (t0, t1)) = r.over().expect("an arc");
            c.eval(if r.ends[0] == vertex(v) { *t0 } else { *t1 })
        };
        let points = [
            (1, point(&rims[0], 1)),
            (4, point(&rims[0], 4)),
            (own + 3, point(&rims[1], own + 3)),
        ];
        walled(rims, &points, geom_brep::FaceSense::ALONG).with_tier_3_read()
    }

    /// The pair asked over cells reaching `d` about `V`.
    fn asked<R>(self, d: f64, ask: impl FnOnce(&Piece<'_>, &Piece<'_>, &Near) -> R) -> R {
        let (sa, sb) = (self.surface(Rod::A), self.surface(Rod::B));
        let (fa, fb) = (self.face(Rod::A), self.face(Rod::B));
        let local = at_the_corner();
        let piece = |n, surface, boundary, on| {
            let (u, v) = self.at_v(on);
            let u = u + if on == Rod::A {
                self.lifts[0] * TURN
            } else {
                0.0
            };
            Piece {
                toward: None,
                folded: false,
                face: face(n),
                surface,
                whole: false,
                boundary,
                u: (u - d, u + d),
                v: (v - d, v + d),
                local: &local,
                ball: chart_ball(surface, (u - d, u + d), (v - d, v + d)),
            }
        };
        let near = Near {
            edges: vec![(0, 0)],
            vertices: vec![vertex(1)],
        };
        ask(
            &piece(1, &sa, &fa, Rod::A),
            &piece(2, &sb, &fb, Rod::B),
            &near,
        )
    }

    /// Whether [`departure`] certifies the pair, `A` first or second.
    fn certified(self, d: f64, a_first: bool) -> bool {
        let none = FacePoses::default();
        self.asked(d, |x, y, near| {
            let (x, y) = if a_first { (x, y) } else { (y, x) };
            matches!(
                departure(x, y, near, band(), true, (&none, &none)),
                Outcome::Certified { .. }
            )
        })
    }
}

/// The ellipse about `c` with half-axes `major` and `minor`, square to one
/// another, at `c + minor` at the parameter `−π/2` and going on toward
/// `major`.
fn ellipse(c: Vec3<f64>, major: Vec3<f64>, minor: Vec3<f64>) -> Curve3<Interval> {
    let (a, b) = (major.norm(), minor.norm());
    let u = major * (1.0 / a);
    let e = geom::Ellipse::new(
        geom::Frame::new(Point3::origin() + c, -u.cross(minor * (1.0 / b)), u),
        geom_core::Size::fixture(a),
        geom_core::Size::fixture(b),
    );
    Curve3::Ellipse(e).fixture_at(geom_core::lift::Embed)
}

/// Whether [`present_notch`] reads `A`'s corner, in a cell reaching `d`.
fn in_two(p: Pose, d: f64) -> bool {
    p.asked(d, |x, _, near| {
        present_notch(x, &[0], &near.vertices, band()).is_some()
    })
}

/// **Each edge is one curve, as stated in space and as stated in its face's
/// chart**: the surface at each edge's chart point is its carrier's point, all
/// along both edges of both faces, wherever `V` stands. A
/// fixture whose two statements part would pose no pair of faces.
#[test]
fn a_poses_edges_are_one_curve_in_space_and_in_the_chart() {
    for phi in [0.0, 1e-3, -0.5] {
        for (a, b) in [(270.0, 80.0), (-215.0, -140.0)] {
            for onward in [true, false] {
                let p = Pose::of(phi, onward, a, b);
                for on in [Rod::A, Rod::B] {
                    let (s, f) = (p.surface(on), p.face(on));
                    for e in &f.edges {
                        let (c, (t0, t1)) = e.over().expect("an arc");
                        let row = e.uses[0].curve.as_ref().expect("a row");
                        for k in 0..=8 {
                            let t = iv0(mid(*t0) + (mid(*t1) - mid(*t0)) * f64::from(k) / 8.0);
                            let [u, v] = row.at(t);
                            let off = (pmid(s.eval(u, v)) - pmid(c.eval(t))).norm();
                            assert!(off < 1e-13, "{p:?}, {on:?}, {:?}: {off}", e.key);
                        }
                    }
                }
            }
        }
    }
}

/// **The two pieces hold the face about its corner** ([`present_notch`]):
/// each point of a cell that stands in the face, clear of its two edges by
/// more than they bend over the cell, is in the first piece, on the face's
/// side of the shared conic run on past `V`, or in the second, the quadrant.
/// At three places of `V`, at corners from just past a straight angle to near
/// a full turn, with the rows stored turns off one another. Red if either
/// piece is left out, or a corner is not read.
#[test]
fn a_cylinders_notch_is_held_by_its_two_pieces() {
    let d = 0.01;
    for (i, (phi, onward)) in [(0.0, true), (0.3, false), (-0.5, true)]
        .into_iter()
        .enumerate()
    {
        for a in [185.0, 200.0, -270.0, 340.0, -350.0] {
            let p = Pose {
                lifts: [[0.0; 3], [1.0, 0.0, -1.0], [0.0, 2.0, 1.0]][i],
                ..Pose::of(phi, onward, a, 30.0)
            };
            let sector = p.sector(Rod::A);
            let (u, v) = p.at_v(Rod::A);
            let u = u + p.lifts[0] * TURN;
            p.asked(d, |x, _, near| {
                let (first, second) = present_notch(x, &[0], &near.vertices, band())
                    .unwrap_or_else(|| panic!("{p:?}: not read as a notch"));
                let Zero::Curve(side, c) = &first.zero else {
                    panic!("{p:?}: the first piece's zero is the curve");
                };
                assert_eq!(c.past, Some(vertex(1)), "{p:?}: read past the vertex");
                assert!(matches!(second.zero, Zero::Point(_, _, w) if w == vertex(1)));
                let rising = phi.cos() > 0.0;
                let mut seen = [0_usize; 2];
                for k in 0..240 {
                    let angle = f64::from(k) * TURN / 240.0;
                    let in_face = [-0.02, 0.02].into_iter().all(|e| sector.holds(angle + e));
                    for r in [0.1 * d, 0.5 * d, 0.95 * d] {
                        let q = [u + r * angle.cos(), v + r * angle.sin()];
                        if !in_face {
                            continue;
                        }
                        let over = q[1] - (q[0] - u + phi).sin();
                        let own = match side {
                            Side::YLo => over >= 0.0,
                            Side::YHi => over <= 0.0,
                            Side::XLo => (over <= 0.0) == rising,
                            Side::XHi => (over >= 0.0) == rising,
                        };
                        let inside = |(lo, hi): (f64, f64), t: f64| lo <= t && t <= hi;
                        let own = own && inside(first.x, q[0]) && inside(first.y, q[1]);
                        let w = in_frame(&second, q);
                        let wedge = inside(second.x, w[0]) && inside(second.y, w[1]);
                        assert!(own || wedge, "{p:?}: the face's point {q:?} is in neither");
                        seen[0] += usize::from(!wedge);
                        seen[1] += usize::from(!own);
                    }
                }
                assert!(
                    seen.iter().all(|&n| n > 0),
                    "{p:?}: each is needed: {seen:?}"
                );
            });
        }
    }
}

/// **A corner that is no notch is not cut in two** ([`is_notch`],
/// [`present_curved_as`]), each beside the notch it is made from, which is:
/// - a face under a straight angle;
/// - a shared edge whose carrier is no conic, though its row has a form past
///   `V`: nothing then says the curve read past `V` passes no point twice;
/// - a shared edge whose row has no form past `V`, so nothing continues it;
/// - an own edge that runs on along the shared conic, one curve through `V`;
/// - an own edge along a circle of the chart's own, which is read straight.
///
/// An own edge that is no conic is cut as any other: it is read over its own
/// span and never past `V`.
#[test]
fn a_cylinders_corner_that_is_no_notch_is_not_cut() {
    let notch = Pose::of(0.3, true, 270.0, 30.0);
    assert!(in_two(notch, 0.01), "the notch");
    assert!(!in_two(Pose::of(0.3, true, 170.0, 30.0), 0.01), "convex");
    let read = |change: &dyn Fn(&mut Boundary)| {
        let s = notch.surface(Rod::A);
        let mut b = notch.face(Rod::A);
        change(&mut b);
        let (u, v) = notch.at_v(Rod::A);
        let cell = ((u - 0.01, u + 0.01), (v - 0.01, v + 0.01));
        let local = at_the_corner();
        let piece = Piece {
            toward: None,
            folded: false,
            face: face(1),
            surface: &s,
            whole: false,
            boundary: &b,
            u: cell.0,
            v: cell.1,
            local: &local,
            ball: chart_ball(&s, cell.0, cell.1),
        };
        present_notch(&piece, &[0], &[vertex(1)], band()).is_some()
    };
    assert!(read(&|_| {}), "the notch as built here");
    // A spline drawn through the edge's chart points.
    let drawn = |b: &mut Boundary, i: usize| {
        let (_, (t0, t1)) = b.edges[i].over().expect("an arc");
        let span = (mid(*t0), mid(*t1));
        let c = b.edges[i].uses[0].curve.clone().expect("a row");
        let points: Vec<(f64, f64)> = (0..4)
            .map(|k| {
                let [x, y] = c.at(iv0(span.0 + (span.1 - span.0) * f64::from(k) / 3.0));
                (mid(x), mid(y))
            })
            .collect();
        ChartCurve::of(general_net(&points, span).0, span, false)
    };
    let no_conic = |b: &mut Boundary, i: usize| {
        b.edges[i].recut(|c, _| {
            *c = Curve3::line(on_cyl(0.3, 0.3_f64.sin()), geom_core::UnitVec3::exact_z());
        });
    };
    assert!(!read(&|b| no_conic(b, 0)), "a shared edge that is no conic");
    assert!(
        !read(&|b| b.edges[0].uses[0].curve = drawn(b, 0)),
        "a shared row with no form past the vertex"
    );
    assert!(
        !read(&|b| {
            let (shared, on) = (b.edges[0].clone(), &mut b.edges[1]);
            on.uses[0].curve = shared.uses[0].curve.clone();
            let t_v = notch.phi - FRAC_PI_2;
            on.arc = shared
                .over()
                .map(|(c, _)| RunEdge::new(c.clone(), (iv0(t_v - 0.5), iv0(t_v))));
            on.ends = [vertex(5), vertex(1)];
        }),
        "an own edge along the shared conic"
    );
    assert!(
        !read(&|b| {
            let v = 0.3_f64.sin();
            let e = &mut b.edges[1];
            let circle = geom::Circle::new(
                geom::Frame::new(
                    Point3::new(0.0, 0.0, v),
                    Vec3::unit_z(),
                    Vec3::new((0.3 - PI).cos(), (0.3 - PI).sin(), 0.0),
                ),
                geom_core::Size::fixture(1.0),
            );
            let c = Curve3::Circle(circle).fixture_at(geom_core::lift::Embed);
            e.arc = Some(RunEdge::new(c, (iv0(PI - 0.5), iv0(PI))));
            e.ends = [vertex(5), vertex(1)];
            e.uses[0].curve = None;
            e.uses[0].image = Some([p2((PI - 0.5, v)), p2((PI, v))]);
            e.uses[0].iso = Some(Iso {
                held: Axis::V,
                at: iv0(v),
                full: false,
            });
        }),
        "an own edge along a circle of the chart's own"
    );
    assert!(
        read(&|b| {
            b.edges[1].uses[0].curve = drawn(b, 1);
            no_conic(b, 1);
        }),
        "an own edge that is no conic"
    );
}

/// **A cylinder's notch is never parted from a partner that crosses it**
/// ([`notch_apart`] under [`departure`]), each pair meeting off the shared arc
/// ([`Pose::meet`]):
/// - along the cylinders' other conic: one the first piece's check alone
///   refuses, one the second's alone;
/// - along the shared conic run on past `V`, both faces turning past a
///   straight angle. No presentation reads the partner, itself a notch, so no
///   piece is asked against it.
///
/// Red if either piece goes unread.
#[test]
fn a_cylinders_notch_is_not_parted_from_a_partner_that_crosses_it() {
    for (what, p) in [
        ("the first piece", Pose::of(0.0, true, 250.0, 100.0)),
        ("the second", Pose::of(0.0, true, 290.0, -135.0)),
        (
            "the second, its rows turns apart",
            Pose {
                lifts: [1.0, 0.0, 2.0],
                ..Pose::of(0.0, true, 290.0, -135.0)
            },
        ),
        ("the conic run on", Pose::of(0.3, true, 270.0, -190.0)),
    ] {
        assert!(p.meet(0.01), "{what}: the fixture");
        assert!(!p.certified(0.01, true), "{what}: {p:?}");
    }
}

/// **A cylinder's notch is parted from a partner in the sector it leaves
/// open** ([`notch_apart`] under [`departure`]). Refused, though valid:
/// - two that lie over one another in one tangent plane, across the notch's
///   own edge or on its own side of the shared arc: they part at order two
///   alone, which no notch reads;
/// - a partner 5° clear of the notch's own edge at the tangent place: the
///   second piece's axis leans about 4° past that edge ([`LEANS`]), and the
///   plane between has no room.
///
/// Red if the notch is not read.
#[test]
fn a_cylinders_notch_parts_the_partner_it_leaves_room_for() {
    for (what, p, want) in [
        ("across", Pose::of(0.3, true, 270.0, 80.0), true),
        ("tangent", Pose::of(0.0, true, 270.0, -80.0), true),
        (
            "tangent, its rows turns apart",
            Pose {
                lifts: [0.0, 1.0, -1.0],
                ..Pose::of(0.0, false, -270.0, 45.0)
            },
            true,
        ),
        (
            "over its own edge",
            Pose::of(0.0, true, 235.0, -135.0),
            false,
        ),
        ("on its own side", Pose::of(0.0, true, 270.0, 45.0), false),
        ("5° clear", Pose::of(0.0, true, 270.0, -85.0), false),
    ] {
        assert!(!p.meet(0.01), "{what}: the fixture");
        assert_eq!(p.certified(0.01, true), want, "{what}: {p:?}");
    }
}

/// **A cylinder's notch is certified wherever its partner has room, and
/// never where the two faces meet** ([`Pose::meet`]): corners from 185° to
/// 350°, partners from 5° to 350° on either side, each way along the conic,
/// either face asked first, the rows stored turns off one another; `V` where
/// the cylinders cross at an angle, where they are tangent, and beside that
/// place, at angles down to a millionth.
///
/// Room is a partner under a straight angle and clear of the notch where the
/// cylinders cross, and 10° clear of it where they are tangent
/// ([`Pose::room`]). Beside the tangent place no room is claimed: there the
/// surfaces open too slowly for the angle between them to say what parts.
#[test]
fn a_cylinders_notch_is_certified_wherever_its_partner_has_room() {
    let mut told = [0_usize; 2];
    let mut beside = 0_usize;
    let places = [0.0, 0.3, -0.5, 1.0, 1e-6, 1e-3, -6e-3];
    for (i, phi) in places.into_iter().enumerate() {
        for a in [185.0, 215.0, 250.0, 290.0, 325.0, 350.0] {
            for b in [5.0, 25.0, 60.0, 100.0, 140.0, 175.0, 185.0, 230.0, 350.0] {
                for (k, (onward, ra, rb)) in [
                    (true, 1.0, 1.0),
                    (true, 1.0, -1.0),
                    (false, 1.0, 1.0),
                    (false, 1.0, -1.0),
                    (true, -1.0, 1.0),
                    (false, -1.0, -1.0),
                ]
                .into_iter()
                .enumerate()
                {
                    let p = Pose {
                        lifts: [[0.0; 3], [1.0, 0.0, -1.0], [0.0, 2.0, 1.0]][(i + k) % 3],
                        ..Pose::of(phi, onward, ra * a, rb * b)
                    };
                    let got = p.certified(0.01, k % 2 == 0);
                    if p.meet(0.01) {
                        assert!(!got, "{p:?}: they meet");
                        told[0] += 1;
                    } else if phi == 0.0 {
                        if p.room() >= 10.0_f64.to_radians() {
                            assert!(got, "{p:?}: there is room, {}", p.room());
                            told[1] += 1;
                        }
                    } else if phi.abs() > 0.1 {
                        assert!(got, "{p:?}: there is room");
                        told[1] += 1;
                    } else {
                        beside += usize::from(got);
                    }
                }
            }
        }
    }
    assert!(told.iter().all(|&n| n > 300), "both told often: {told:?}");
    assert!(
        beside > 100,
        "some certify beside the tangent place: {beside}"
    );
}
