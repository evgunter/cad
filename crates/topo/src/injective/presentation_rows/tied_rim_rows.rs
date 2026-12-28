//! **Two walls whose rims are tangent at a vertex they share alone, each a
//! corner there of its rim's arc and a ruling** ([`tied_rims`],
//! [`tied_rim`]). The wall of [`cylinder`] and one of a second upright
//! cylinder, tangent to it along the ruling through `(1, 0)`; both rims lie in
//! the plane `z = m·y`, so they are ellipses tangent at `(1, 0, 0)`.

use super::*;

/// The rims' plane's slope.
const M: f64 = 0.3;
/// The vertex the two share.
const V: u64 = 1;

/// Which side of its rim's plane a wall stands on.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Stands {
    Above,
    Below,
}

impl Stands {
    fn sign(self) -> f64 {
        match self {
            Stands::Above => 1.0,
            Stands::Below => -1.0,
        }
    }
}

/// Which way a corner's ruling runs from the vertex.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Ruling {
    /// Into the side of the rim the wall stands on: a corner under a
    /// straight angle.
    Onto,
    /// Off it: the wall runs round the ruling, a reflex corner.
    Off,
}

/// The second cylinder: its radius, and whether its axis stands past the
/// ruling from the first's (`+1`, the rims bending apart) or on the first's
/// side of it (`−1`, both bending one way).
#[derive(Clone, Copy, Debug)]
struct Second {
    radius: f64,
    past: f64,
}

const OUTSIDE: Second = Second {
    radius: 1.0 / 3.0,
    past: 1.0,
};
const ROUND: Second = Second {
    radius: 3.0,
    past: -1.0,
};
const INSIDE: Second = Second {
    radius: 0.4,
    past: -1.0,
};

impl Second {
    fn surface(self) -> Surface<Interval> {
        Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::new(iv0(1.0 + self.past * self.radius), iv0(0.0), iv0(0.0)),
                ez(),
                Vec3::new(iv0(-self.past), iv0(0.0), iv0(0.0)),
            ),
            radius: geom::Radius::fixture(iv0(self.radius), Tol::witness()),
        }
    }

    /// How far its rim's curvature at the vertex stands along `x` past the
    /// first's.
    fn parting(self) -> f64 {
        self.past / self.radius + 1.0
    }
}

/// A wall's corner at `(0, 0)` of its chart, its rim `v = b·sin u` (edge
/// `n`) and the ruling `u = 0` (edge `n + 1`), over `u`'s side `to`.
fn wall(n: u64, b: f64, to: f64, stands: Stands, ruling: Ruling) -> Boundary {
    let up = stands.sign() * if ruling == Ruling::Onto { 1.0 } else { -1.0 };
    let span = if to > 0.0 { (0.0, 1.0) } else { (-1.0, 0.0) };
    let far = |forward: bool, key: u64| if forward { [V, key] } else { [key, V] };
    let mut rim = harmonic_rim(
        n,
        far(to > 0.0, n),
        harmonic([0.0; 2], 1.0, (0.0, b, 0.0)),
        span,
    );
    rim.uses[0].plus = stands == Stands::Above;
    let (lo, hi) = if up > 0.0 { (0.0, 1.0) } else { (-1.0, 0.0) };
    let line = Rim {
        key: edge(n + 1),
        arc: Some(RunEdge::new(
            Curve3::line(origin(), geom_core::UnitVec3::exact_z()),
            (iv0(lo), iv0(hi)),
        )),
        ends: far(up > 0.0, n + 1).map(vertex),
        uses: vec![Use {
            plus: (to < 0.0) != (ruling == Ruling::Off),
            image: Some([p2((0.0, lo)), p2((0.0, hi))]),
            iso: Some(Iso {
                held: Axis::U,
                at: iv0(0.0),
                full: false,
            }),
            curve: None,
        }],
        ..Rim::bare()
    };
    Boundary {
        sense: geom_brep::FaceSense::ALONG,
        edges: vec![rim, line],
        vertices: BTreeMap::from([(vertex(V), Point3::new(iv0(1.0), iv0(0.0), iv0(0.0)))]),
        ..Boundary::default()
    }
}

/// The pair, both walls on the side `along` of the ruling in `y`.
struct Pair {
    surfaces: [Surface<Interval>; 2],
    walls: [Boundary; 2],
    /// The side of its ruling each wall's chart runs to.
    to: [f64; 2],
    /// Whether the first's corner is of two arcs, its wall on both sides of
    /// the vertex.
    arcs: bool,
    along: f64,
}

fn pair(second: Second, along: f64, stands: [Stands; 2], ruling: Ruling) -> Pair {
    let to = [along, -second.past * along];
    Pair {
        surfaces: [cylinder(), second.surface()],
        walls: [
            wall(10, M, to[0], stands[0], ruling),
            wall(
                20,
                -M * second.past * second.radius,
                to[1],
                stands[1],
                Ruling::Onto,
            ),
        ],
        to,
        arcs: false,
        along,
    }
}

const APART: [Stands; 2] = [Stands::Above, Stands::Below];

impl Pair {
    /// This pair with the tie of the edges `edges` kept on both walls, the
    /// second's side parting from the first's by `parting` along `x`.
    fn tied(mut self, edges: [u64; 2], parting: f64) -> Self {
        let ray = Vec3::new(iv0(0.0), iv0(self.along), iv0(self.along * M));
        let ray = ray * (at(1.0) / ray.norm());
        let parting = Vec3::new(iv0(parting), iv0(0.0), iv0(0.0));
        self.walls = self.walls.map(|w| {
            Boundary {
                facts: Some(Facts::default()),
                ..w
            }
            .with_tie_between(vertex(V), edges.map(edge), ray, parting)
        });
        self
    }

    /// This pair with the first wall's ruling a second arc,
    /// `v = slope·sin u + bend·(1 − cos u)` on the rim's other side of the
    /// vertex. The wall lies past both arcs, the way it stands: `slope` past
    /// the rim's own puts the arc onto the wall's side of the rim run on.
    fn with_arc(mut self, slope: f64, bend: f64) -> Self {
        let up = self.to[0] > 0.0;
        let (ends, span) = if up {
            ([11, V], (-1.0, 0.0))
        } else {
            ([V, 11], (0.0, 1.0))
        };
        let image = harmonic([0.0, bend], 1.0, (-bend, slope, 0.0));
        let mut arc = harmonic_rim(11, ends, image, span);
        arc.uses[0].plus = self.walls[0].edges[0].uses[0].plus;
        self.walls[0].edges[1] = arc;
        // The far ends, whose chords a corner of two curves is read over.
        let (u, w) = (self.to[0], -self.to[0]);
        let at_w = slope * w.sin() + bend * (1.0 - w.cos());
        for (key, p) in [(10, on_cyl(u, M * u.sin())), (11, on_cyl(w, at_w))] {
            self.walls[0].vertices.insert(vertex(key), p);
        }
        self.arcs = true;
        self
    }

    /// `f` of the two walls' cells reaching `s` from the vertex.
    fn cells<R>(&self, s: f64, f: impl Fn(&Piece<'_>, &Piece<'_>) -> R) -> R {
        let local = Local {
            edges: vec![0, 1],
            vertices: vec![vertex(V)],
        };
        let [x, y] = [0, 1].map(|i| {
            let u = if i == 0 && self.arcs {
                (-s, s)
            } else if self.to[i] > 0.0 {
                (0.0, s)
            } else {
                (-s, 0.0)
            };
            let v = (-s, s);
            Piece {
                toward: None,
                face: face(1 + i as u64),
                surface: &self.surfaces[i],
                whole: false,
                boundary: &self.walls[i],
                u,
                v,
                local: &local,
                ball: chart_ball(&self.surfaces[i], u, v),
            }
        });
        f(&x, &y)
    }

    /// Whether the pair's cells reaching `s` are certified, in both orders.
    fn certified(&self, s: f64) -> [bool; 2] {
        let near = Near {
            edges: Vec::new(),
            vertices: vec![vertex(V)],
        };
        let ask = |x: &Piece<'_>, y: &Piece<'_>| {
            matches!(certify_pair(x, y, &near, band()), Outcome::Certified { .. })
        };
        self.cells(s, |x, y| [ask(x, y), ask(y, x)])
    }
}

const RIMS: [u64; 2] = [10, 20];
const SIZES: [f64; 2] = [1e-2, 1e-6];

/// **Two walls on the two sides of their rims' plane are parted at the rims'
/// tie**: the second outside the first, round it, and inside it, over either
/// side of the ruling. Red if a corner of an arc and a ruling is read by the
/// ruling alone ([`tied_rims`]).
#[test]
fn two_corners_of_a_rim_and_a_ruling_are_parted_at_their_rims_tie() {
    for (second, along) in [
        (OUTSIDE, 1.0),
        (OUTSIDE, -1.0),
        (ROUND, 1.0),
        (INSIDE, -1.0),
    ] {
        let p = pair(second, along, APART, Ruling::Onto).tied(RIMS, second.parting());
        for s in SIZES {
            assert_eq!(p.certified(s), [true; 2], "{second:?}, {along}, {s}");
        }
    }
}

/// **Two walls on one side of the rims' plane are never parted**: they touch
/// along the whole ruling above the vertex, which neither shares. Red if the
/// rims' parting stands for the walls'.
#[test]
fn two_walls_touching_along_the_ruling_are_never_parted_at_the_tie() {
    for (second, stands) in [
        (OUTSIDE, Stands::Above),
        (OUTSIDE, Stands::Below),
        (ROUND, Stands::Above),
        (INSIDE, Stands::Below),
    ] {
        let p = pair(second, 1.0, [stands; 2], Ruling::Onto).tied(RIMS, second.parting());
        for s in SIZES {
            assert_eq!(p.certified(s), [false; 2], "{second:?}, {stands:?}, {s}");
        }
    }
}

/// **With no tie, with a tie that puts the rims the other way, and with rims
/// that bend alike, nothing is parted.** Red if the rims' bends are read
/// against no fact, or a bend of no sign is taken for one.
///
/// How little the rims bend apart is no matter: their bends' difference is
/// read for its sign alone ([`sides_parted`]). Rims a ten-thousandth apart in
/// radius are parted under the tie that has their way and not under the other,
/// and rims half of ε apart are not parted under the other either. Rims whose
/// radii differ by a rounding have no sign to read, and are parted under
/// neither.
#[test]
fn a_rim_corner_is_parted_by_no_tie_but_its_own() {
    let [wide, small] = SIZES;
    for (second, s) in [(OUTSIDE, wide), (ROUND, small), (INSIDE, wide)] {
        let made = || pair(second, 1.0, APART, Ruling::Onto);
        assert_eq!(made().certified(s), [false; 2], "{second:?}, {s}: untied");
        let turned = made().tied(RIMS, -second.parting());
        assert_eq!(turned.certified(s), [false; 2], "{second:?}, {s}: turned");
    }
    // The first's own radius but for `by`: past it the second's rim stands
    // along `+x` of the first's, and short of it along `−x`.
    let by = |by: f64, tie: f64| {
        let second = Second {
            radius: 1.0 + by,
            past: -1.0,
        };
        let p = pair(second, 1.0, APART, Ruling::Onto).tied(RIMS, tie);
        SIZES.map(|s| p.certified(s))
    };
    for way in [1.0, -1.0] {
        assert_eq!(by(way * 1e-4, way)[1], [true; 2], "{way}: its own way");
        for apart in [1e-4, 0.5 * band().zero()] {
            let read = by(way * apart, -way);
            assert_eq!(read, [[false; 2]; 2], "{way}, {apart}: the other way");
        }
        for alike in [0.0, 4.0 * f64::EPSILON, -4.0 * f64::EPSILON] {
            let read = by(alike, way);
            assert_eq!(read, [[false; 2]; 2], "{way}, {alike}: alike");
        }
    }
}

/// **A corner is read from its rim only where the ruling leaves onto the
/// rim's face side**: the wall that runs round its ruling is not, since the
/// rim run on past the vertex has face on both sides, nor is a corner whose
/// tie is on the ruling. Red if the other edge's side is not asked, or if the
/// curve is read whichever edge is tied.
#[test]
fn a_corner_is_read_from_its_rim_only_where_the_other_edge_leaves_onto_its_side() {
    let read = |p: &Pair| {
        SIZES.map(|s| {
            p.cells(s, |x, _| {
                let tie = &x.boundary.facts.as_ref().expect("a tie").ties[&vertex(V)][0];
                tied_rim(x, vertex(V), tie, band()).is_some()
            })
        })
    };
    let parting = OUTSIDE.parting();
    let onto = pair(OUTSIDE, 1.0, APART, Ruling::Onto);
    assert_eq!(read(&onto.tied(RIMS, parting)), [true; 2], "onto");
    let off = pair(OUTSIDE, 1.0, APART, Ruling::Off).tied(RIMS, parting);
    assert_eq!(read(&off), [false; 2], "off");
    for s in SIZES {
        assert_eq!(off.certified(s), [false; 2], "{s}: off");
    }
    let ruling = pair(OUTSIDE, 1.0, APART, Ruling::Onto).tied([11, 20], parting);
    assert_eq!(read(&ruling), [false; 2], "the ruling's tie");
}

/// **The region read from the rim holds the wall's part of the cell**: points
/// of the wall drawn over its cell lie in the rectangle, on the face's side
/// of the zero curve. Red if the region is cut at the ruling's far side or
/// the curve's side is taken wrongly.
#[test]
fn the_region_read_from_a_rim_holds_the_walls_part_of_the_cell() {
    for along in [1.0, -1.0] {
        let p = pair(OUTSIDE, along, APART, Ruling::Onto).tied(RIMS, OUTSIDE.parting());
        for s in SIZES {
            p.cells(s, |x, _| {
                let tie = &x.boundary.facts.as_ref().expect("a tie").ties[&vertex(V)][0];
                let Some(Presentation::Of(q)) = tied_rim(x, vertex(V), tie, band()) else {
                    panic!("{along}, {s}: read from the rim");
                };
                let Zero::Curve(side, _) = &q.zero else {
                    panic!("{along}, {s}: the rim is the zero, not {:?}", q.zero);
                };
                for i in 0..=8 {
                    for j in 0..=8 {
                        let u = along * s * f64::from(i) / 8.0;
                        let v = s * (f64::from(j) / 4.0 - 1.0);
                        let over = v - M * u.sin();
                        if over < 0.0 {
                            continue;
                        }
                        assert!(
                            within(iv0(u), q.x) && within(iv0(v), q.y),
                            "{along}, {s}: ({u}, {v})"
                        );
                        // The rim rises with `u`: the wall is over it in `v`,
                        // and short of it in `u`.
                        assert_eq!(
                            side.low(),
                            side.axis() == Axis::V,
                            "{along}, {s}: the face's side"
                        );
                    }
                }
            });
        }
    }
}

/// The slopes of a second arc that leaves the vertex onto the first wall's
/// side of the rim run on, and of one that leaves it off that side: the wall
/// stands above the rim.
fn slopes(along: f64) -> (f64, f64) {
    // On the rim's other side `u` has the sign of `-along`, and over the rim
    // run on is over `M*sin(u)`.
    (M - along * 0.4, M + along * 0.4)
}

/// **A wall's corner of two arcs is parted at the tie of the one**, the other
/// arc decided onto the wall's side of the rim run on: the second cylinder
/// outside the first, round it and inside it. Red if a curved second edge is
/// read on only as one run with the rim ([`Through::strict`]).
#[test]
fn a_corner_of_two_arcs_is_parted_at_the_tie_of_one() {
    for (second, along) in [
        (OUTSIDE, 1.0),
        (OUTSIDE, -1.0),
        (ROUND, 1.0),
        (INSIDE, -1.0),
    ] {
        let p = pair(second, along, APART, Ruling::Onto)
            .with_arc(slopes(along).0, 0.0)
            .tied(RIMS, second.parting());
        for s in SIZES {
            assert_eq!(p.certified(s), [true; 2], "{second:?}, {along}, {s}");
        }
    }
}

/// **A corner of two arcs is never parted where the second wall meets it**:
/// the second wall on the first's side of the rims' plane, which touches it
/// along the ruling through the vertex; nor under a tie turned the other way,
/// or with none. Red if the rims' parting stands for the walls', or is read
/// against no fact.
#[test]
fn a_corner_of_two_arcs_is_never_parted_from_a_wall_that_meets_it() {
    for (second, along) in [(OUTSIDE, 1.0), (ROUND, 1.0), (INSIDE, -1.0)] {
        let made =
            |stands| pair(second, along, stands, Ruling::Onto).with_arc(slopes(along).0, 0.0);
        let parting = second.parting();
        for s in SIZES {
            let meeting = made([Stands::Above; 2]).tied(RIMS, parting);
            assert_eq!(meeting.certified(s), [false; 2], "{second:?}, {s}: meeting");
            let turned = made(APART).tied(RIMS, -parting);
            assert_eq!(turned.certified(s), [false; 2], "{second:?}, {s}: turned");
            assert_eq!(
                made(APART).certified(s),
                [false; 2],
                "{second:?}, {s}: untied"
            );
        }
    }
}

/// **The second arc is asked to leave onto the wall's side strictly, at order
/// one**: not an arc on the rim's far side, where the wall has more than a
/// straight angle, nor one that goes on along the rim's own tangent and bends
/// onto the wall's side past it. Red if its side is not asked, or is read at
/// order two ([`Through::strict`]).
#[test]
fn a_second_arc_is_read_off_the_rim_only_where_it_leaves_onto_the_walls_side() {
    for along in [1.0, -1.0] {
        let read = |slope: f64, bend: f64| {
            let p = pair(OUTSIDE, along, APART, Ruling::Onto)
                .with_arc(slope, bend)
                .tied(RIMS, OUTSIDE.parting());
            SIZES.map(|s| {
                p.cells(s, |x, _| {
                    let tie = &x.boundary.facts.as_ref().expect("a tie").ties[&vertex(V)][0];
                    tied_rim(x, vertex(V), tie, band()).is_some()
                })
            })
        };
        let (onto, off) = slopes(along);
        assert_eq!(read(onto, 0.0), [true; 2], "{along}: onto");
        assert_eq!(read(off, 0.0), [false; 2], "{along}: off");
        assert_eq!(read(M, 0.5), [false; 2], "{along}: along the rim's tangent");
    }
}
