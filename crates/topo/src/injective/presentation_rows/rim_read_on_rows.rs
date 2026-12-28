//! **A cap's corner of a straight edge and a rim tangent to the other face's
//! wall, read as the rim run on past the corner** ([`rim_read_on`]).
//!
//! Every row is of a cylinder and a flat cap whose boundaries share the vertex
//! `V = (1, 0, 0)` and no edge, and the rows that must refuse are of two that
//! meet elsewhere too. The cap is a piece of a unit disc: its rim leaves `V`
//! along `z`, and its straight edge at a chosen angle from the rim, into the
//! disc. Against the unit cylinder about `z`, whose ruling at `V` is the rim's
//! tangent, a point of the disc `s` in from that tangent stands at
//! `s·(s − 2 sin ω)` of `x² + y² − 1`, for `ω` the disc's angle off the
//! tangent plane: so the two meet at `V` alone for `s < 2 sin ω`.

use core::f64::consts::{FRAC_PI_2, PI};

use super::stuck_at_a_vertex_rows::ellipse;
use super::*;

const V: [f64; 3] = [1.0, 0.0, 0.0];

/// A cylinder: its axis' direction, and the point of its axis square across
/// from `V`. It goes through `V` but for `off`, by which its radius is more.
#[derive(Clone, Copy, Debug)]
struct Wall {
    centre: [f64; 3],
    axis: [f64; 3],
    off: f64,
}

const UNIT: Wall = Wall {
    centre: [0.0; 3],
    axis: [0.0, 0.0, 1.0],
    off: 0.0,
};

fn v3([x, y, z]: [f64; 3]) -> Vec3<f64> {
    Vec3::new(x, y, z)
}

/// The cylinder through `V` about the line along `y` through `(x, 0, z)`: with
/// `z = 0`, it holds the line through `V` along `y` and bends from the rim's
/// tangent there.
const fn across(x: f64, z: f64) -> Wall {
    Wall {
        centre: [x, 0.0, z],
        axis: [0.0, 1.0, 0.0],
        off: 0.0,
    }
}

impl Wall {
    /// The chart's axes and the radius: `V` at `u = π`.
    fn chart(self) -> (Vec3<f64>, Vec3<f64>, Vec3<f64>, f64) {
        let (axis, back) = (v3(self.axis), v3(self.centre) - v3(V));
        let r = back.norm();
        let u = back * (1.0 / r);
        (u, axis.cross(u), axis, r)
    }

    fn surface(self) -> Surface<Interval> {
        let (u, _, axis, r) = self.chart();
        Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::origin() + v3(self.centre).map(at),
                axis.map(at),
                u.map(at),
            ),
            radius: geom::Radius::fixture(iv0(r + self.off), Tol::witness()),
        }
    }

    /// A face of it that turns 270° at `V`, between two arcs that leave at
    /// `±135°` from the way round.
    fn face(self) -> Boundary {
        let (u, w, axis, r) = self.chart();
        let rim = |n: u64, up: f64| {
            // The section `v = up·sin(u − π)`, in to `V` as `u` grows.
            let carrier = ellipse(v3(self.centre), w * -r + axis * up, u * -r);
            let t = -FRAC_PI_2;
            Rim {
                key: edge(n),
                arc: Some(geom_brep::RunEdge::new(carrier, (iv0(t - 0.5), iv0(t)))),
                ends: [vertex(n + 10), vertex(1)],
                uses: vec![Use {
                    plus: up < 0.0,
                    image: None,
                    iso: None,
                    curve: Some(ChartCurve::harmonic_for_tests(harmonic(
                        [PI - t, 0.0],
                        1.0,
                        (up, 0.0, 0.0),
                    ))),
                }],
                ..Rim::bare()
            }
        };
        cornered_at_v(vec![rim(2, 1.0), rim(3, -1.0)])
    }
}

/// The face of `rims` at `V`, vertex 1.
fn cornered_at_v(rims: Vec<Rim>) -> Boundary {
    let points: Vec<_> = rims
        .iter()
        .map(|r| {
            let (c, (t0, t1)) = r.arc.as_ref().expect("an edge").parts();
            let far = usize::from(r.ends[0] == vertex(1));
            (r.ends[far], c.eval([*t0, *t1][far]))
        })
        .collect();
    let mut b = walled(rims, &[(1, pmid_at(V))], geom_brep::FaceSense::ALONG);
    b.vertices.extend(points);
    b.with_runs().with_vertex_runs(&[vertex(1)])
}

fn pmid_at([x, y, z]: [f64; 3]) -> Point3<Interval> {
    Point3::new(iv0(x), iv0(y), iv0(z))
}

/// The cap: its plane `ω` off the unit cylinder's tangent plane at `V`, its
/// straight edge `line` from the rim's way out, its rim `reach` long and
/// bending `into` the cap or away, and the side of the wall tier 3 keeps of
/// the rim, and of the straight edge where that is tangent to the wall too.
/// Its rim is the unit circle, or the ellipse `slant`.
#[derive(Clone, Copy, Debug)]
struct Cap {
    omega: f64,
    line: f64,
    reach: f64,
    into: bool,
    outward: Option<bool>,
    line_outward: Option<bool>,
    slant: Option<Slant>,
}

/// An ellipse of the half-axes `a` and `b`, `V` at its parameter `at` from the
/// end of `a`, that leaves `V` as the parameter grows.
#[derive(Clone, Copy, Debug)]
struct Slant {
    a: f64,
    b: f64,
    at: f64,
}

/// The ellipse whose half-axis along the rim's tangent at `V` is `along`, and
/// `across` square to it.
const fn square_on(along: f64, across: f64) -> Option<Slant> {
    Some(Slant {
        a: along,
        b: across,
        at: -FRAC_PI_2,
    })
}

const HALF: Cap = Cap {
    omega: FRAC_PI_2,
    line: FRAC_PI_2,
    reach: 1.0,
    into: true,
    outward: Some(false),
    line_outward: None,
    slant: None,
};

impl Cap {
    fn inward(self) -> Vec3<f64> {
        Vec3::new(-self.omega.sin(), self.omega.cos(), 0.0)
    }

    /// Its chart: `V` at the origin, `u` in from the rim and `v` along it.
    fn surface(self) -> Surface<Interval> {
        let (inward, up) = (self.inward(), Vec3::unit_z());
        Surface::Plane {
            frame: geom::Frame::new(pmid_at(V), inward.cross(up).map(at), inward.map(at)),
        }
    }

    fn face(self) -> Boundary {
        let (inward, up) = (self.inward(), Vec3::unit_z());
        let back = if self.into { -inward } else { inward };
        let (carrier, from) = match self.slant {
            None => {
                let circle = geom::Circle::new(
                    geom::Frame::new(Point3::origin() + (v3(V) - back), back.cross(up), back),
                    geom_core::Size::fixture(1.0),
                );
                let circle = Curve3::Circle(circle).fixture_at(geom_core::lift::Embed);
                (circle, 0.0)
            }
            Some(Slant { a, b, at }) => {
                // The ellipse's own axes `x` and `y`, by its tangent at `V`
                // along `up` and its centre on the side it bends to.
                let (tx, ty) = (-a * at.sin(), b * at.cos());
                let (l, k) = (tx.hypot(ty), if self.into { -1.0 } else { 1.0 });
                let x = up * (tx / l) + inward * (k * ty / l);
                let y = up * (ty / l) - inward * (k * tx / l);
                let centre = v3(V) - x * (a * at.cos()) - y * (b * at.sin());
                // The point `−π/2` on is `minor`'s end.
                (ellipse(centre, y * b, x * a), at - FRAC_PI_2)
            }
        };
        let rim = Rim {
            key: edge(5),
            arc: Some(geom_brep::RunEdge::new(
                carrier,
                (iv0(from), iv0(from + self.reach)),
            )),
            ends: [vertex(1), vertex(15)],
            uses: vec![in_plane(false)],
            ..Rim::bare()
        };
        let d = up * self.line.cos() + inward * self.line.sin();
        let d = geom_core::UnitVec3::checked(d.map(at));
        let line = Rim {
            key: edge(6),
            arc: Some(geom_brep::RunEdge::new(
                Curve3::line(pmid_at(V), d),
                (iv0(0.0), iv0(1.0)),
            )),
            ends: [vertex(1), vertex(16)],
            uses: vec![in_plane(true)],
            ..Rim::bare()
        };
        let mut b = cornered_at_v(vec![rim, line]);
        let along = [(5, self.outward), (6, self.line_outward)]
            .into_iter()
            .filter_map(|(n, outward)| {
                Some(KeptAlong {
                    edge: edge(n),
                    end: End::Start,
                    face: face(1),
                    outward: outward?,
                })
            })
            .collect();
        b.facts.as_mut().expect("facts").along = BTreeMap::from([(vertex(1), along)]);
        b
    }

    /// The wall and the cap, over cells reaching `d` about `V`.
    fn asked<R>(
        self,
        wall: Wall,
        d: f64,
        ask: impl FnOnce(&Piece<'_>, &Piece<'_>, &Near) -> R,
    ) -> R {
        let (sw, bw) = (wall.surface(), wall.face());
        let (sc, bc) = (self.surface(), self.face());
        let local = at_the_corner();
        let piece = |n, surface, boundary, u: f64| {
            let (u, v) = ((u - d, u + d), (-d, d));
            Piece {
                toward: None,
                face: face(n),
                surface,
                whole: false,
                boundary,
                u,
                v,
                local: &local,
                ball: chart_ball(surface, u, v),
            }
        };
        ask(
            &piece(1, &sw, &bw, PI),
            &piece(2, &sc, &bc, 0.0),
            &vertex_1_alone(),
        )
    }

    fn certified(self, wall: Wall, d: f64, wall_first: bool) -> bool {
        let none = FacePoses::default();
        self.asked(wall, d, |x, y, near| {
            let (x, y) = if wall_first { (x, y) } else { (y, x) };
            matches!(
                departure(x, y, near, band(), true, (&none, &none)),
                Outcome::Certified { .. }
            )
        })
    }
}

fn in_plane(plus: bool) -> Use {
    Use {
        plus,
        image: None,
        iso: None,
        curve: None,
    }
}

/// **The cap is parted from the wall its rim is tangent to**
/// ([`rim_read_on`]): square to the wall and 5° off its tangent plane, its
/// straight edge 30°, 90° and 150° round from the rim, over cells of a
/// hundredth and a tenth, either face first. Red if the rim is not read on.
#[test]
fn a_cap_whose_rim_is_tangent_to_a_wall_is_parted_from_it() {
    for (omega, line, d, wall_first) in [
        (90.0_f64, 90.0_f64, 0.1, true),
        (90.0, 30.0, 0.01, false),
        (90.0, 150.0, 0.01, true),
        (5.0, 90.0, 0.01, false),
    ] {
        let cap = Cap {
            omega: omega.to_radians(),
            line: line.to_radians(),
            ..HALF
        };
        assert!(cap.certified(UNIT, d, wall_first), "{cap:?}, {d}");
    }
}

/// **The half caps that two operations leave are parted from the wall they
/// touch at one vertex** ([`rim_read_on`]), each a straight edge square to a rim
/// of radius 1, the wall as it stands to that rim in the body:
/// - two unit rods, both cut off flat at the point where their axes meet, one
///   less the other: the rim leaves along the wall's ruling where they cross
///   square, and 30° off it where they cross at 60°. The cap is inside the wall;
/// - a rod of radius 2 less one of radius 1 tangent to it inside, each cut off by
///   a plane through the tangent point: the rim leaves round the wall, or half a
///   radian off that where the planes are tilted, and bends in from it because
///   its radius is the less.
///
/// A rod's rim on a plane that is not square to it is an ellipse, and so is each
/// tilted one here, the tilt towards the rim's tangent or towards the wall's
/// axis.
///
/// Over cells of a hundredth and a tenth, either face first. Red if the rim is
/// not read on.
#[test]
fn the_half_caps_that_two_rods_leave_are_parted_from_their_walls() {
    // The wall of radius `r` whose ruling leaves `V` at `off` from the rim.
    let wall = |r: f64, off: f64| Wall {
        centre: [1.0 - r, 0.0, 0.0],
        axis: [0.0, off.sin(), off.cos()],
        off: 0.0,
    };
    let tilt = 0.5_f64;
    let round = wall(2.0, FRAC_PI_2);
    for (what, wall, cap) in [
        ("capped rods, square", wall(1.0, 0.0), HALF),
        ("capped rods at 60°", wall(1.0, PI / 6.0), HALF),
        ("tangent rods, flat", round, HALF),
        (
            "tangent rods, tilted along the rim",
            wall(2.0, FRAC_PI_2 - tilt),
            Cap {
                slant: square_on(1.0 / tilt.cos(), 1.0),
                ..HALF
            },
        ),
        (
            "tangent rods, tilted over the wall",
            round,
            Cap {
                omega: FRAC_PI_2 - tilt,
                slant: square_on(1.0, 1.0 / tilt.cos()),
                ..HALF
            },
        ),
    ] {
        for (d, wall_first) in [(0.01, true), (0.1, false)] {
            assert!(cap.certified(wall, d, wall_first), "{what}, {d}");
        }
    }
}

/// **A cap that crosses the wall is not parted from it** ([`rim_read_on`]):
/// - its rim bends away from it, out through the wall;
/// - its rim is an ellipse at the end of its short axis, that bends the
///   wall's way and less than the wall, so it goes out through it, whichever
///   side tier 3 is said to have kept;
/// - its rim is an ellipse at a point past which, run on, it bends less than
///   the wall does, and goes out through it inside the cell; the straight edge
///   lets the cap out after it. The rim's own side of `V` stands clear;
/// - its straight edge starts 3° to the face's side of the rim run on, comes
///   back over it farther out, and there leaves a rod a quarter wider than the
///   rim, the rod's wall between the two at `V`;
/// - its straight edge leaves past the rim run on, out through the wall. That
///   corner turns past a straight angle, and is not read so at all;
/// - the wall is a narrow rod square to the cap's plane, tangent to the rim at
///   `V` and coming into the cap from it;
/// - the wall is a narrower one that comes in over the part of the disc the
///   cap does not hold, and through the straight edge into the cap.
///
/// Red if the bend is not read or is read over the rim's own side of `V` alone,
/// or the straight edge's side is not. Two are red under neither, and pin what
/// stops them before: past the rim run on, the corner is not read so
/// ([`Leaves::Face`]), and the narrower rod's surface has no one sine across the
/// rim over the cell.
#[test]
fn a_cap_that_crosses_the_wall_is_not_parted_from_it() {
    for (what, cap, wall, d) in [
        (
            "a rim bending away",
            Cap {
                into: false,
                ..HALF
            },
            UNIT,
            0.1,
        ),
        (
            "an edge out over the rim run on",
            Cap {
                line: 177.0_f64.to_radians(),
                ..HALF
            },
            across(-0.25, 0.0),
            0.2,
        ),
        (
            "an edge past the rim",
            Cap {
                line: 200.0_f64.to_radians(),
                ..HALF
            },
            UNIT,
            0.01,
        ),
        (
            "an ellipse's rim flatter than the wall",
            Cap {
                slant: square_on(2.0, 1.0),
                ..HALF
            },
            across(-1.0, 0.0),
            0.1,
        ),
        (
            "an ellipse's rim flatter than the wall, kept outside it",
            Cap {
                slant: square_on(2.0, 1.0),
                outward: Some(true),
                ..HALF
            },
            across(-1.0, 0.0),
            0.1,
        ),
        (
            "an ellipse flatter past the vertex",
            Cap {
                line: 3.10689,
                slant: Some(Slant {
                    a: 1.0,
                    b: 0.10855,
                    at: -0.57645,
                }),
                ..HALF
            },
            across(1.0 - 1.64514, 0.0),
            0.03885,
        ),
        ("a rod into the cap", HALF, across(0.7, 0.0), 0.1),
        (
            "a rod in by the missing side",
            HALF,
            across(0.95, 0.05),
            0.15,
        ),
    ] {
        for wall_first in [true, false] {
            assert!(!cap.certified(wall, d, wall_first), "{what}: {cap:?}");
        }
    }
}

/// **A cap tangent to the wall over its whole corner is not parted from it**
/// ([`rim_read_on`]): it leaves the wall's tangent plane by a tenth of the
/// band, outside a rod that both its edges bend clear of, tier 3 keeping both
/// on that side. The two part at order two over the corner, which a reading
/// of its rim alone does not show. Beside the same cap 5° off, which is
/// parted. Red if the sine across the rim is not asked.
#[test]
fn a_cap_tangent_to_a_wall_over_its_corner_is_not_parted_from_it() {
    let off = |omega: f64| Cap {
        omega: -omega,
        line: FRAC_PI_2 / 3.0,
        outward: Some(true),
        line_outward: Some(true),
        ..HALF
    };
    assert!(off(5.0_f64.to_radians()).certified(across(0.0, 0.0), 0.01, true));
    assert!(!off(0.1 * band().escalate()).certified(across(0.0, 0.0), 0.01, true));
}

/// **A cap is parted from no wall its vertex is off** ([`curve_bends_to`]): the
/// wall's radius less by ten of the band's escalations, so the vertex and what
/// is beside it stand outside the wall and the rest of the cap inside. Beside
/// the same cap with its vertex on the wall. Red if the vertex is not asked to
/// be on the surface.
#[test]
fn a_cap_whose_vertex_is_off_the_wall_is_not_parted_from_it() {
    let off = |by: f64| Wall { off: by, ..UNIT };
    assert!(HALF.certified(off(0.0), 0.01, true));
    for wall_first in [true, false] {
        let wall = off(-10.0 * band().escalate());
        assert!(!HALF.certified(wall, 0.01, wall_first), "{wall:?}");
    }
}

/// **The straight edge has to leave the rim run on at order one**
/// ([`rim_read_on`], [`Through`]'s `strict`): a rim that bends away from the
/// cap and a straight edge that goes on along its tangent, as a slot's end does
/// into its side, round a narrower rod. The two stand clear, and what would read
/// them so concedes a depth at the edge beside the rim's own. Beside the same
/// edge 1° short of the tangent, which is parted. Red if the edge is read at
/// order two there.
#[test]
fn a_cap_whose_straight_edge_runs_on_along_its_rim_is_not_read_off_the_rim() {
    let round_a_rod = |line: f64| {
        let cap = Cap {
            line: line.to_radians(),
            into: false,
            outward: Some(true),
            line_outward: Some(true),
            ..HALF
        };
        cap.asked(across(1.5, 0.0), 0.01, |_, cap, _| {
            rim_read_on(cap, vertex(1), band()).is_some()
        })
    };
    assert!(round_a_rod(179.0));
    assert!(!round_a_rod(180.0));
}

/// **What no reading of the rim proves is not certified** ([`rim_read_on`]):
/// tier 3 keeping no side of the rim, or the other; the cap in the wall's
/// tangent plane; and a rim so short that, run on by its own length, it does
/// not reach across the cell. Red if tier 3's side is not asked.
#[test]
fn a_cap_whose_rim_proves_nothing_is_not_certified() {
    for (what, cap) in [
        ("tangent", Cap { omega: 0.0, ..HALF }),
        (
            "no side kept",
            Cap {
                outward: None,
                ..HALF
            },
        ),
        (
            "the other side kept",
            Cap {
                outward: Some(true),
                ..HALF
            },
        ),
        (
            "a short rim",
            Cap {
                reach: 0.004,
                ..HALF
            },
        ),
    ] {
        assert!(!cap.certified(UNIT, 0.01, true), "{what}: {cap:?}");
    }
}
