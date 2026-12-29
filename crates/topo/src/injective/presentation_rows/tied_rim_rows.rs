//! **Two walls whose rims are tangent at a vertex they share alone, each a
//! corner there of its rim's arc and a ruling** ([`tied_rims`],
//! [`tied_rim`]). The wall of [`cylinder`] and one of a second upright
//! cylinder, tangent to it along the ruling through `(1, 0)`; both rims lie in
//! the plane `z = m·y`, so they are ellipses tangent at `(1, 0, 0)`.
//!
//! The rims' carriers in space are stand-ins, but in the rows that say they
//! are true ([`Pair::with_true_curves`]).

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
    /// Whether the first wall is on both sides of the vertex.
    both_sides: bool,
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
        both_sides: false,
        along,
    }
}

/// An edge of the unit cylinder's wall along the level `v = height`, over
/// `u ∈ [0, 1]`, the wall above it.
fn level(n: u64, height: f64, ends: [u64; 2]) -> Rim {
    let centre = Point3::new(iv0(0.0), iv0(0.0), iv0(height));
    Rim {
        key: edge(n),
        arc: Some(RunEdge::new(
            Curve3::circle(centre, ez(), geom_core::Size::fixture(iv0(1.0)), ex()),
            (iv0(0.0), iv0(1.0)),
        )),
        ends: ends.map(vertex),
        uses: vec![Use {
            plus: true,
            image: Some([p2((0.0, height)), p2((1.0, height))]),
            iso: Some(Iso {
                held: Axis::V,
                at: iv0(height),
                full: false,
            }),
            curve: None,
        }],
        ..Rim::bare()
    }
}

/// `p` with `local` for what its cell reaches.
fn reaching<'a>(p: &Piece<'a>, local: &'a Local) -> Piece<'a> {
    Piece {
        toward: None,
        local,
        ..*p
    }
}

const APART: [Stands; 2] = [Stands::Above, Stands::Below];

impl Pair {
    /// This pair with the first wall's ruling a rim cut flat, `v = 0` on the
    /// other side of the vertex from its slanted one, and that one
    /// `v = slope·sin u + bend·(1 − cos u)`.
    fn with_flat(mut self, slope: f64, bend: f64) -> Self {
        let forward = self.to[0] > 0.0;
        let span = |onto: bool| if onto { (0.0, 1.0) } else { (-1.0, 0.0) };
        let ends = |onto: bool, key: u64| if onto { [V, key] } else { [key, V] };
        let plus = self.walls[0].edges[0].uses[0].plus;
        let image = harmonic([0.0, bend], 1.0, (-bend, slope, 0.0));
        let mut rim = harmonic_rim(10, ends(forward, 10), image, span(forward));
        rim.uses[0].plus = plus;
        let (lo, hi) = span(!forward);
        let flat = Rim {
            key: edge(11),
            arc: Some(RunEdge::new(
                Curve3::circle(origin(), ez(), geom_core::Size::fixture(iv0(1.0)), ex()),
                (iv0(lo), iv0(hi)),
            )),
            ends: ends(!forward, 11).map(vertex),
            uses: vec![Use {
                plus,
                image: Some([p2((lo, 0.0)), p2((hi, 0.0))]),
                iso: Some(Iso {
                    held: Axis::V,
                    at: iv0(0.0),
                    full: false,
                }),
                curve: None,
            }],
            ..Rim::bare()
        };
        self.walls[0].edges = vec![rim, flat];
        self.both_sides = true;
        self
    }

    /// This pair with the walls' carriers in space the true ones, the rims'
    /// ellipses and the rulings, the parameters as they are.
    fn with_true_curves(mut self) -> Self {
        for (surface, wall) in self.surfaces.iter().zip(&mut self.walls) {
            let Surface::Cylinder { frame, radius } = surface else {
                panic!("a wall is a cylinder's");
            };
            let along = (1.0 + M * M).sqrt();
            let rim = Curve3::ellipse(
                frame.origin(),
                Vec3::new(iv0(0.0), iv0(-M / along), iv0(1.0 / along)),
                geom_core::Size::fixture(radius.get()),
                geom_core::Size::fixture(radius.get() * iv0(along)),
                frame.u_ref(),
            )
            .expect("the rim's ellipse");
            let at_v = Point3::new(iv0(1.0), iv0(0.0), iv0(0.0));
            let line = Curve3::line(at_v, geom_core::UnitVec3::exact_z());
            for (edge, carrier) in wall.edges.iter_mut().zip([rim, line]) {
                let (_, &span) = edge.over().expect("a carrier");
                edge.arc = Some(RunEdge::new(carrier, span));
            }
        }
        self
    }

    /// This pair with the tie of the edges `edges` kept on both walls, the
    /// second's side parting from the first's by `parting` along `x`.
    fn tied(mut self, edges: [u64; 2], parting: f64) -> Self {
        let ray = Vec3::new(iv0(0.0), iv0(self.along), iv0(self.along * M));
        let ray = ray * (at(1.0) / ray.norm());
        let parting = Vec3::new(iv0(parting), iv0(0.0), iv0(0.0));
        self.walls = self.walls.map(|w| {
            Boundary {
                facts: Some(w.facts.clone().unwrap_or_default()),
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
        self.both_sides = true;
        self
    }

    /// `f` of the two walls' cells reaching `s` from the vertex.
    fn cells<R>(&self, s: f64, f: impl Fn(&Piece<'_>, &Piece<'_>) -> R) -> R {
        let local = Local {
            edges: vec![0, 1],
            vertices: vec![vertex(V)],
        };
        let [x, y] = [0, 1].map(|i| {
            let u = if i == 0 && self.both_sides {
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

    /// Whether the first wall's corner is read from its rim ([`tied_rim`]) in
    /// its cells reaching each of [`SIZES`].
    fn rim_read(&self) -> [bool; 2] {
        SIZES.map(|s| {
            self.cells(s, |x, _| {
                let tie = &x.boundary.facts.as_ref().expect("a tie").ties[&vertex(V)][0];
                tied_rim(x, vertex(V), tie, band()).is_some()
            })
        })
    }

    /// `read` of the first wall over the cell `u × v`, its edges and the
    /// vertex in reach.
    fn first_in<R>(
        &self,
        (u, v): ((f64, f64), (f64, f64)),
        read: impl FnOnce(&Piece<'_>) -> R,
    ) -> R {
        let local = Local {
            edges: vec![0, 1],
            vertices: vec![vertex(V)],
        };
        read(&Piece {
            toward: None,
            face: face(1),
            surface: &self.surfaces[0],
            whole: false,
            boundary: &self.walls[0],
            u,
            v,
            local: &local,
            ball: chart_ball(&self.surfaces[0], u, v),
        })
    }

    /// This pair with the first wall's ruling a second arc on the rim's own
    /// side of the vertex, `v = slip.1 + slope·sin(u − slip.0)`, its start a
    /// slip off the vertex, which tier 3 admits within ε: the wall is the rest
    /// of the cylinder about the corner where the arc is under the rim from the
    /// wall, and the wedge between the two where it is over it.
    fn with_arc_beside(mut self, slope: f64, slip: (f64, f64)) -> Self {
        let forward = self.to[0] > 0.0;
        let (ends, span) = if forward {
            ([V, 11], (0.0, 1.0))
        } else {
            ([11, V], (-1.0, 0.0))
        };
        let image = harmonic([slip.0, slip.1], 1.0, (0.0, slope, 0.0));
        let mut arc = harmonic_rim(11, ends, image, span);
        arc.uses[0].plus = !self.walls[0].edges[0].uses[0].plus;
        self.walls[0].edges[1] = arc;
        let (u, w) = (self.to[0], self.to[0] + slip.0);
        for (key, p) in [
            (10, on_cyl(u, M * u.sin())),
            (11, on_cyl(w, slip.1 + slope * self.to[0].sin())),
        ] {
            self.walls[0].vertices.insert(vertex(key), p);
        }
        self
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
        // Two ties between the walls: the one stored first is read.
        let both = turned.tied(RIMS, second.parting());
        assert_eq!(both.certified(s), [false; 2], "{second:?}, {s}: two ties");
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
/// the curve's side is taken wrongly, or another curve is read.
#[test]
fn the_region_read_from_a_rim_holds_the_walls_part_of_the_cell() {
    for along in [1.0, -1.0] {
        let p = pair(OUTSIDE, along, APART, Ruling::Onto).tied(RIMS, OUTSIDE.parting());
        for s in SIZES {
            p.cells(s, |x, _| {
                let tie = &x.boundary.facts.as_ref().expect("a tie").ties[&vertex(V)][0];
                let Some(TiedRim(Presentation::Of(q))) = tied_rim(x, vertex(V), tie, band()) else {
                    panic!("{along}, {s}: read from the rim");
                };
                let Zero::Curve(side, read) = &q.zero else {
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
                        // The curve read, at the point's own column: the rim
                        // rises with `u`, and `u` is its parameter.
                        let t = match side.axis() {
                            Axis::V => u,
                            Axis::U => (v / M).asin(),
                        };
                        let [cu, cv] = read.form.chart().at(iv0(t));
                        let past = match side.axis() {
                            Axis::V => v - mid(cv),
                            Axis::U => u - mid(cu),
                        };
                        let past = if side.low() { past } else { -past };
                        assert!(
                            past >= -1e-15,
                            "{along}, {s}: ({u}, {v}) stands {past} off the curve read"
                        );
                    }
                }
            });
        }
    }
}

/// **A rim cut flat on the vertex's other side is an other edge as a ruling
/// is**: the crossing rims' corner, a slanted section and the wall's own flat
/// rim. It is parted at the section's tie, and not from a wall on its side of
/// the rims' plane. Red if the other edge must be a ruling.
#[test]
fn a_corner_of_a_slanted_and_a_flat_rim_is_parted_at_the_slanted_ones_tie() {
    for (second, along) in [(OUTSIDE, 1.0), (ROUND, 1.0)] {
        for (stands, parted) in [(APART, true), ([Stands::Above; 2], false)] {
            let p = pair(second, along, stands, Ruling::Onto)
                .with_flat(M, 0.0)
                .tied(RIMS, second.parting());
            for s in SIZES {
                let got = p.certified(s);
                assert_eq!(got, [parted; 2], "{second:?}, {stands:?}, {s}");
            }
        }
    }
}

/// **The other edge is placed on the wall's side strictly, at first order**:
/// a flat rim that leaves on along the slanted one's own tangent, which bends
/// off it, is not. Red if it is read at order two ([`Through::strict`]).
#[test]
fn an_edge_that_leaves_along_the_rims_tangent_is_not_read_off_it() {
    let read = |slope: f64, bend: f64| {
        let p = pair(OUTSIDE, 1.0, APART, Ruling::Onto)
            .with_flat(slope, bend)
            .tied(RIMS, OUTSIDE.parting());
        SIZES.map(|s| {
            p.cells(s, |x, _| {
                let tie = &x.boundary.facts.as_ref().expect("a tie").ties[&vertex(V)][0];
                tied_rim(x, vertex(V), tie, band()).is_some()
            })
        })
    };
    assert_eq!(read(M, 0.0), [true; 2], "at an angle");
    assert_eq!(read(0.0, -0.5), [false; 2], "along the tangent");
}

/// **With the walls' true curves in space, over what is in reach of the
/// cells**: parted as with the stand-ins, and not where a third edge of the
/// wall ends at the vertex or another edge crosses the cell. Red if such an
/// edge is not cleared by what presents the corner.
#[test]
fn a_rims_corner_is_read_over_what_the_cell_reaches() {
    let near = Near {
        edges: Vec::new(),
        vertices: vec![vertex(V)],
    };
    let made = || pair(OUTSIDE, 1.0, APART, Ruling::Onto).with_true_curves();
    let read = |p: &Pair, s: f64| {
        p.cells(s, |x, y| {
            let [lx, ly] = [x, y].map(|p| Local::of(p.boundary, p.ball, band()));
            let (x, y) = (reaching(x, &lx), reaching(y, &ly));
            matches!(
                certify_pair(&x, &y, &near, band()),
                Outcome::Certified { .. }
            )
        })
    };
    for s in SIZES {
        assert!(read(&made().tied(RIMS, OUTSIDE.parting()), s), "{s}: alone");
        for (height, ends) in [(0.0, [V, 12]), (0.5 * s, [13, 12])] {
            let mut p = made();
            p.walls[0].edges.push(level(12, height, ends));
            let p = p.tied(RIMS, OUTSIDE.parting());
            assert!(!read(&p, s), "{s}: beside an edge at {height}");
        }
    }
}

/// The slopes of a second arc that leaves the vertex onto the first wall's
/// side of the rim run on, and of one that leaves it off that side: the wall
/// stands above the rim.
fn slopes(along: f64, stands: Stands) -> (f64, f64) {
    // On the rim's other side `u` has the sign of `-along`, and the wall's
    // side of the rim run on is past `M*sin(u)` the way it stands.
    let lean = along * stands.sign() * 0.4;
    (M - lean, M + lean)
}

/// The first wall below its rim, the second above.
const TURNED: [Stands; 2] = [Stands::Below, Stands::Above];

/// **A wall's corner of two arcs is parted at the tie of the one**, the other
/// arc decided onto the wall's side of the rim run on: the second cylinder
/// outside the first, round it and inside it, the first wall over its rim and
/// under it. Red if a curved second edge is read on only as one run with the
/// rim ([`Through::strict`]).
#[test]
fn a_corner_of_two_arcs_is_parted_at_the_tie_of_one() {
    for (second, along) in [
        (OUTSIDE, 1.0),
        (OUTSIDE, -1.0),
        (ROUND, 1.0),
        (INSIDE, -1.0),
    ] {
        for stands in [APART, TURNED] {
            let p = pair(second, along, stands, Ruling::Onto)
                .with_arc(slopes(along, stands[0]).0, 0.0)
                .tied(RIMS, second.parting());
            for s in SIZES {
                let got = p.certified(s);
                assert_eq!(got, [true; 2], "{second:?}, {along}, {stands:?}, {s}");
            }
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
        let made = |stands: [Stands; 2]| {
            pair(second, along, stands, Ruling::Onto).with_arc(slopes(along, stands[0]).0, 0.0)
        };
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
/// onto the wall's side past it. The pair is not certified with the arc off
/// the wall's side. Red if its side is not asked, or is read at order two
/// ([`Through::strict`]).
#[test]
fn a_second_arc_is_read_off_the_rim_only_where_it_leaves_onto_the_walls_side() {
    for along in [1.0, -1.0] {
        for stands in [APART, TURNED] {
            let made = |slope: f64, bend: f64| {
                pair(OUTSIDE, along, stands, Ruling::Onto)
                    .with_arc(slope, bend)
                    .tied(RIMS, OUTSIDE.parting())
            };
            let what = format!("{along}, {stands:?}");
            let (onto, off) = slopes(along, stands[0]);
            assert_eq!(made(onto, 0.0).rim_read(), [true; 2], "{what}: onto");
            assert_eq!(made(off, 0.0).rim_read(), [false; 2], "{what}: off");
            for s in SIZES {
                assert_eq!(made(off, 0.0).certified(s), [false; 2], "{what}, {s}: off");
            }
            let tangent = made(M, 0.5 * stands[0].sign()).rim_read();
            assert_eq!(tangent, [false; 2], "{what}: along the rim's tangent");
        }
    }
}

/// Whether `read` holds the chart point `(u, v)`: in a rectangle, and on its
/// side of a curve zero, a graph over `u` whose parameter is `u`, or over `v`
/// whose parameter at `v` is `over_v(v)`.
fn holds(read: &Presentation<'_>, (u, v): (f64, f64), over_v: impl Fn(f64) -> f64) -> bool {
    let pieces: Vec<&Presented<'_>> = match read {
        Presentation::Of(q) => vec![&**q],
        Presentation::Pair(a, b) => vec![&**a, &**b],
        _ => Vec::new(),
    };
    pieces.iter().any(|q| {
        let side = |past: f64, low: bool| (if low { past } else { -past }) >= -1e-15;
        within(iv0(u), q.x)
            && within(iv0(v), q.y)
            && match &q.zero {
                Zero::Curve(s, c) if s.axis() == Axis::V => {
                    let [_, cv] = c.form.chart().at(iv0(u));
                    side(v - mid(cv), s.low())
                }
                Zero::Curve(s, c) => {
                    let [cu, _] = c.form.chart().at(iv0(over_v(v)));
                    side(u - mid(cu), s.low())
                }
                _ => true,
            }
    })
}

/// **A corner whose second arc starts a hair off the vertex and meets the cell
/// nowhere is read by nothing, or holds the face**: the second arc on the rim's
/// own side under it, so that the wall is the rest of the cylinder about the
/// corner, in cells on the rim's far side whose edge is at the vertex or a
/// hair short of it. The arc's start is slipped along `u` toward the rim's
/// side or along `v`, by nothing, a rounding, or 0.3 to 0.95 ε, as tier 3 admits.
/// Every point of such a cell is the face's, and is in the region read from
/// the rim ([`tied_rim`]) and in the corner presented with the rim shared
/// ([`present`]). Red if a walk that reads no piece of the arc holds
/// ([`walk_from_vertex`]).
#[test]
fn a_second_arc_that_meets_the_cell_nowhere_is_read_by_nothing() {
    let eps = band().zero();
    let unposed = FacePoses::default();
    let unposed = Poses::none(&unposed);
    for along in [1.0, -1.0] {
        for stands in [APART, TURNED] {
            // Under the rim from the wall.
            let slope = M - along * stands[0].sign() * 0.4;
            for slip in [0.0, 1e-16, 0.3 * eps, 0.6 * eps, 0.95 * eps] {
                for slip in [(along * slip, 0.0), (0.0, slip), (0.0, -slip)] {
                    let p = pair(OUTSIDE, along, stands, Ruling::Onto)
                        .with_arc_beside(slope, slip)
                        .tied(RIMS, OUTSIDE.parting());
                    for s in SIZES {
                        for short in [0.0, 1e-15, 1e-3 * s] {
                            let u = if along > 0.0 {
                                (-s, -short)
                            } else {
                                (short, s)
                            };
                            let what = format!("{along}, {stands:?}, {slip:?}, {s}, {short}");
                            p.first_in((u, (-s, s)), |x| {
                                let tie =
                                    &x.boundary.facts.as_ref().expect("a tie").ties[&vertex(V)][0];
                                let read = [
                                    tied_rim(x, vertex(V), tie, band()).map(|r| r.0),
                                    present(x, &[0], &[vertex(V)], band(), &unposed).ok(),
                                ];
                                for (at, read) in ["tied_rim", "present"].iter().zip(&read) {
                                    let Some(read) = read else { continue };
                                    for i in 0..=8 {
                                        for j in 0..=8 {
                                            let pu = u.0 + (u.1 - u.0) * f64::from(i) / 8.0;
                                            let pv = s * (f64::from(j) / 4.0 - 1.0);
                                            if pu.hypot(pv) < 2.0 * eps {
                                                continue;
                                            }
                                            assert!(
                                                holds(read, (pu, pv), |v| (v / M).asin()),
                                                "{what}, {at}: ({pu}, {pv})"
                                            );
                                        }
                                    }
                                }
                            });
                        }
                    }
                }
            }
        }
    }
}

/// **A plane face's corner of a circle and a second edge is read from the
/// circle, as a wall's is**: [`quarter`]'s arc on [`floor`], tied at `(1, 0)`,
/// its other edge a unit circle or a spline section leaving the vertex up and
/// to the left, at 45° into the arc's face side. The corner is read from the arc
/// run on past the vertex, and every face point of the cell is in the region,
/// with the vertex inside the cell or on its edge. A circle that leaves up and
/// to the right, off the face's side, is not read. Red if the region drops the
/// face, or a corner whose other edge leaves off the face's side is read.
///
/// An edge leaving square to the arc, along `±x`, is not read either: the arc
/// is a graph over `v` there, and such an edge has no advance along `v` at the
/// vertex that the strict reading can sign ([`leaves_curve`]). That is a
/// refusal, which a cell of the pair leaves to the separators after it.
#[test]
fn a_plane_faces_corner_of_a_circle_is_read_from_it_as_a_walls_is() {
    let eps = band().zero();
    let surface = floor();
    let z = Vec3::new(iv0(0.0), iv0(0.0), iv0(1.0));
    let x = Vec3::new(iv0(1.0), iv0(0.0), iv0(0.0));
    let bare = Use {
        plus: false,
        image: None,
        iso: None,
        curve: None,
    };
    let h = core::f64::consts::FRAC_1_SQRT_2;
    // A unit circle about `centre` through the vertex, over `span`.
    let circle = |centre: (f64, f64), ends: [u64; 2], span: (f64, f64), plus: bool| Rim {
        key: edge(11),
        arc: Some(RunEdge::new(
            Curve3::circle(
                Point3::new(iv0(centre.0), iv0(centre.1), iv0(0.0)),
                z,
                geom_core::Size::fixture(iv0(1.0)),
                x,
            ),
            (iv0(span.0), iv0(span.1)),
        )),
        ends: ends.map(vertex),
        uses: vec![Use {
            plus,
            ..bare.clone()
        }],
        ..Rim::bare()
    };
    use core::f64::consts::{FRAC_PI_2, FRAC_PI_4};
    // About `(1 − h, −h)` from the vertex at 45°, and about `(1 + h, −h)` into it
    // at 135°: leaving it up and to the left, and up and to the right.
    let left_at = (1.0 - h, -h);
    let left = circle(left_at, [1, 3], (FRAC_PI_4, FRAC_PI_2), false);
    let right = circle((1.0 + h, -h), [3, 1], (FRAC_PI_2, 3.0 * FRAC_PI_4), true);
    // A quadratic Bézier from `(0.4, 0.9)` into the vertex along `(1, −1)`.
    let ctrl = [(0.4, 0.9), (0.7, 0.3), (1.0, 0.0)];
    let net = geom::NurbsCurve3::new(
        geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2)
            .expect("knots"),
        ctrl.iter().map(|&(x, y)| Point3::new(x, y, 0.0)).collect(),
        vec![1.0; 3],
    )
    .expect("the curve");
    let carrier = Curve3::Nurbs(std::sync::Arc::new(net)).fixture_at(geom_core::lift::Embed);
    let spline = Rim {
        key: edge(11),
        arc: Some(RunEdge::new(carrier, (iv0(0.0), iv0(1.0)))),
        ends: [vertex(3), vertex(1)],
        uses: vec![Use {
            plus: true,
            ..bare.clone()
        }],
        ..Rim::bare()
    };
    // Over the second edge, where it is there: its height at `x` against the
    // face's least height.
    let over_circle = |x: f64, y: f64| {
        (x - left_at.0).powi(2) + (y - left_at.1).powi(2) >= (1.0 + 2.0 * eps).powi(2)
    };
    let over_spline = |x: f64, y: f64| {
        // `x(t) = 0.4 + 0.6·t`, `y(t) = 0.9 − 1.2·t + 0.3·t²`.
        let t = (x - 0.4) / 0.6;
        y >= 0.9 - 1.2 * t + 0.3 * t * t + 2.0 * eps
    };
    let tied = |other: Rim| {
        let b = quarter(other, Vec::new());
        Boundary {
            facts: Some(Facts::default()),
            ..b
        }
        .with_tie_between(
            vertex(1),
            [edge(10), edge(20)],
            Vec3::new(iv0(0.0), iv0(1.0), iv0(0.0)),
            x,
        )
    };
    // `None` where the corner is not read from the arc; else whether every
    // face point of the cell off the boundary is in the region.
    let read = |b: &Boundary, cell: ((f64, f64), (f64, f64)), over: &dyn Fn(f64, f64) -> bool| {
        let ((u0, u1), (v0, v1)) = cell;
        let local = Local {
            edges: vec![0, 1],
            vertices: vec![vertex(1)],
        };
        let piece = Piece {
            toward: None,
            face: face(1),
            surface: &surface,
            whole: false,
            boundary: b,
            u: (u0, u1),
            v: (v0, v1),
            local: &local,
            ball: chart_ball(&surface, (u0, u1), (v0, v1)),
        };
        let tie = &b.facts.as_ref().expect("a tie").ties[&vertex(1)][0];
        let got = tied_rim(&piece, vertex(1), tie, band())?;
        let mut held = true;
        for i in 0..=8 {
            for j in 0..=8 {
                let pu = u0 + (u1 - u0) * f64::from(i) / 8.0;
                let pv = v0 + (v1 - v0) * f64::from(j) / 8.0;
                let face = pu.hypot(pv) <= 1.0 - 2.0 * eps && over(pu, pv);
                if face && (pu - 1.0).hypot(pv) > 2.0 * eps {
                    held &= holds(&got.0, (pu, pv), f64::asin);
                }
            }
        }
        Some(held)
    };
    for s in SIZES {
        for cell in [((1.0 - s, 1.0 + s), (-s, s)), ((1.0 - s, 1.0), (0.0, s))] {
            let circle_over = |x: f64, y: f64| over_circle(x, y);
            for (what, b, over) in [
                (
                    "a circle",
                    tied(left.clone()),
                    &circle_over as &dyn Fn(f64, f64) -> bool,
                ),
                ("a spline", tied(spline.clone()), &over_spline),
            ] {
                let got = read(&b, cell, over);
                assert_eq!(
                    got,
                    Some(true),
                    "{what}, {s}, {cell:?}: read, holding the face"
                );
            }
            let off = read(&tied(right.clone()), cell, &over_circle);
            assert_eq!(off, None, "{s}, {cell:?}: off");
        }
    }
}
