//! **A spline wall's corner of a coordinate line and a chart row, at a vertex
//! the pair shares alone, read as its quadrant** ([`line_quadrant_chart`]).
//!
//! Every wall is a graph over its own chart, `y = f(x, z)` with `x = u − u₀`
//! and `z = v − v₀` about the vertex `(u₀, v₀)`, which is the origin of space.
//! So where two of them meet is where their `f` agree, read off the formula
//! and off nothing of the question's.

use super::*;

test_utils::gated_to![
    "crates/topo/src/injective.rs",
    "crates/topo/src/injective/presentation_rows/spline_quadrant_rows.rs",
];

/// `y = lean·z + slope·x + bend·x²/2 + twist·x·z` about the chart point `at`,
/// and `jump` times the distance past `u = CREASE`, where that is not 0.
#[derive(Clone, Copy, Debug)]
struct Wall {
    at: (f64, f64),
    lean: f64,
    slope: f64,
    bend: f64,
    twist: f64,
    /// The slope's jump at the crease. Of 0, the net has no knot there.
    jump: f64,
    /// The turn about `(1, 2, 2)/3` its net is stored under.
    turn: f64,
}

/// A wall upright on `z = 0` and tangent to `y = 0` there, its vertex in the
/// middle of its chart.
const UPRIGHT: Wall = Wall {
    at: (0.5, 0.5),
    lean: 0.0,
    slope: 0.0,
    bend: 1.0,
    twist: 0.0,
    jump: 0.0,
    turn: 0.0,
};

/// Where a [`Wall`] with a `jump` has a knot of multiplicity its degree.
const CREASE: f64 = 0.501;

impl Wall {
    /// `p` turned by [`Self::turn`].
    fn posed(&self, p: Vec3<f64>) -> Vec3<f64> {
        let axis = Vec3::new(1.0 / 3.0, 2.0 / 3.0, 2.0 / 3.0);
        let (s, c) = self.turn.sin_cos();
        p * c + axis.cross(p) * s + axis * (axis.dot(p) * (1.0 - c))
    }

    fn height(&self, x: f64, z: f64) -> f64 {
        let past = (x + self.at.0 - CREASE).max(0.0);
        self.lean * z
            + self.slope * x
            + self.bend * x * x / 2.0
            + self.twist * x * z
            + self.jump * past
    }

    fn point(&self, (u, v): (f64, f64)) -> Point3<f64> {
        let (x, z) = (u - self.at.0, v - self.at.1);
        let p = self.posed(Vec3::new(x, self.height(x, z), z));
        Point3::new(p.x, p.y, p.z)
    }

    /// The net, quadratic along `u` and linear along `v`, over the unit
    /// square: in two pieces, creased between them, where it has a `jump`.
    fn surface(&self) -> Surface<Interval> {
        use geom_core::spline::{KnotVector, Knots};
        let knots = |inner: &[f64], p: usize| {
            let k = [&vec![0.0; p + 1], inner, &vec![1.0; p + 1]].concat();
            Knots::from(KnotVector::clamped(k, p).expect("knots")).fixture_at(Interval::from_f64)
        };
        // The two knots each column's point stands for, as a blossom's
        // arguments.
        let (inner, columns): (&[f64], &[(f64, f64)]) = if self.jump == 0.0 {
            (&[], &[(0.0, 0.0), (0.0, 1.0), (1.0, 1.0)])
        } else {
            let c = CREASE;
            (
                &[c, c],
                &[(0.0, 0.0), (0.0, c), (c, c), (c, 1.0), (1.0, 1.0)],
            )
        };
        let mut points = Vec::new();
        for &(a, b) in columns {
            for z in [-self.at.1, 1.0 - self.at.1] {
                let x = f64::midpoint(a, b) - self.at.0;
                let square = (a - self.at.0) * (b - self.at.0);
                // `height` with the blossom of `x²` for the square.
                let y = self.height(x, z) + self.bend * (square - x * x) / 2.0;
                let p = self.posed(Vec3::new(x, y, z));
                points.push(pt3(p.x, p.y, p.z));
            }
        }
        let weights = vec![iv0(1.0); points.len()];
        Surface::Nurbs(std::sync::Arc::new(
            geom::NurbsSurface::new(knots(inner, 2), knots(&[], 1), points, weights)
                .expect("a net"),
        ))
    }
}

/// The face's sector at the vertex, counter-clockwise in the chart from
/// `from` round by `sweep`, in degrees: one of its sides the coordinate line
/// and the other the row, whichever `line_first` says. A row that runs along
/// a coordinate line is stated as one.
#[derive(Clone, Copy, Debug)]
struct Sector {
    from: f64,
    sweep: f64,
    line_first: bool,
}

impl Sector {
    fn of(from: f64, sweep: f64, line_first: bool) -> Self {
        Self {
            from,
            sweep,
            line_first,
        }
    }

    /// The face of `wall` over it: the line (edge `n`, to vertex `n`) and the
    /// row (edge `n + 1`), each `0.4` long and leaving vertex 1.
    fn face(self, wall: &Wall, n: u64) -> Boundary {
        let way = |a: f64| (a.to_radians().cos(), a.to_radians().sin());
        let (first, last) = (self.from, self.from + self.sweep);
        let (line, row) = if self.line_first {
            (first, last)
        } else {
            (last, first)
        };
        let to = |a: f64, r: f64| {
            let (c, s) = way(a);
            // A coordinate line's far end is on it exactly.
            let snap = |x: f64| if x.abs() < 1e-12 { 0.0 } else { x };
            (wall.at.0 + snap(r * c), wall.at.1 + snap(r * s))
        };
        let chord = |end: (f64, f64)| {
            let (p, q) = (wall.point(wall.at), wall.point(end));
            let d = q - p;
            let at = |x: f64| iv0(x);
            RunEdge::new(
                Curve3::line(
                    Point3::new(at(p.x), at(p.y), at(p.z)),
                    geom_core::UnitVec3::along(Vec3::new(at(d.x), at(d.y), at(d.z))),
                ),
                (iv0(0.0), iv0(d.norm())),
            )
        };
        let rim = |k: u64, end: (f64, f64), used: Use| Rim {
            stated: None,
            key: edge(k),
            arc: Some(chord(end)),
            ends: [vertex(1), vertex(k)],
            uses: vec![used],
            ..Rim::bare()
        };
        let (end, far) = (to(line, 0.4), to(row, 0.4));
        let straight = |plus: bool, end: (f64, f64)| {
            let (held, at) = if end.0 == wall.at.0 {
                (Axis::U, end.0)
            } else {
                (Axis::V, end.1)
            };
            Use {
                plus,
                image: Some([p2(wall.at), p2(end)]),
                iso: Some(Iso {
                    held,
                    at: iv0(at),
                    full: false,
                }),
                curve: None,
            }
        };
        let points = [wall.at, to(row, 0.2), far];
        let row = if far.0 == wall.at.0 || far.1 == wall.at.1 {
            straight(!self.line_first, far)
        } else {
            Use {
                plus: !self.line_first,
                image: None,
                iso: None,
                curve: ChartCurve::of(
                    super::super::general_net(&points, (0.0, 1.0)).0,
                    (0.0, 1.0),
                    false,
                ),
            }
        };
        let line = straight(self.line_first, end);
        let place = |c: (f64, f64)| {
            let p = wall.point(c);
            pt3(p.x, p.y, p.z)
        };
        Boundary {
            closes: false,
            unmet: None,
            loops: [None; 2],
            corners: Vec::new(),
            sense: geom_brep::FaceSense::ALONG,
            edges: vec![rim(n, end, line), rim(n + 1, far, row)],
            vertices: BTreeMap::from([
                (vertex(1), place(wall.at)),
                (vertex(n), place(end)),
                (vertex(n + 1), place(far)),
            ]),
            extent: Some([(0.0, 1.0), (0.0, 1.0)]),
            walk: None,
            facts: None,
            posed: false,
        }
        .with_tier_3_read()
    }
}

/// The cell `r` about `wall`'s vertex, within the unit square.
fn about(wall: &Wall, r: f64) -> ChartRect {
    let span = |c: f64| ((c - r).max(0.0), (c + r).min(1.0));
    (span(wall.at.0), span(wall.at.1))
}

fn piece<'a>(
    surface: &'a Surface<Interval>,
    boundary: &'a Boundary,
    local: &'a Local,
    n: u64,
    (u, v): ChartRect,
) -> Piece<'a> {
    Piece {
        toward: None,
        face: slotmap::KeyData::from_ffi((1u64 << 32) | n).into(),
        surface,
        whole: false,
        boundary,
        u,
        v,
        local,
        ball: Ball::holding(origin(), origin()),
    }
}

/// **The corner is its quadrant where it is convex, and is read by nothing
/// where it is reflex** ([`vertex_corner_in`]): each coordinate line, each way
/// along it, with the face on each side of it, on a wall bent and turned.
/// Convex, the vertex is the zero, and every sampled point of the face's
/// sector in the cell is in the rectangle; reflex, it is `Structural` at the
/// vertex. Red if a spline has no quadrant, or if the face is read on the
/// line's other side.
#[test]
fn a_splines_corner_at_a_vertex_alone_is_its_quadrant_where_convex() {
    let wall = Wall {
        lean: 0.3,
        twist: 0.4,
        turn: 0.7,
        ..UPRIGHT
    };
    let (s, local) = (wall.surface(), at_the_corner());
    let cell = about(&wall, 0.01);
    for line in [0.0, 90.0, 180.0, 270.0] {
        for sweep in [40.0, 100.0, 140.0, 220.0, 320.0] {
            for line_first in [true, false] {
                let from = if line_first { line } else { line - sweep };
                let sector = Sector::of(from, sweep, line_first);
                let b = sector.face(&wall, 10);
                let x = piece(&s, &b, &local, 1, cell);
                let got = present_chart(&x, &[], &[vertex(1)], band());
                if sweep > 180.0 {
                    assert_eq!(
                        got.err(),
                        Some(Unpresented::Structural(Stuck::at(vertex(1)))),
                        "reflex: {sector:?}"
                    );
                    continue;
                }
                let Ok(Presentation::Of(q)) = got else {
                    panic!("convex, not read: {sector:?}: {:?}", got.err());
                };
                assert!(
                    matches!(q.zero, Zero::Point(Side::XLo, Side::YLo, v) if v == vertex(1)),
                    "{sector:?}: {:?}",
                    q.zero
                );
                let Map::Affine { o, a, b } = q.map else {
                    panic!("a quadrant's map is affine");
                };
                let (o, a, b) = (o.map(mid), a.map(mid), b.map(mid));
                let det = a[0] * b[1] - a[1] * b[0];
                for i in 0..=40 {
                    let way = (from + sweep * f64::from(i) / 40.0).to_radians();
                    // To the cell's side along that ray.
                    let r = 0.01 / way.cos().abs().max(way.sin().abs());
                    let w = [
                        wall.at.0 + r * way.cos() - o[0],
                        wall.at.1 + r * way.sin() - o[1],
                    ];
                    let x = (w[0] * b[1] - w[1] * b[0]) / det;
                    let y = (a[0] * w[1] - a[1] * w[0]) / det;
                    assert!(
                        x >= -1e-12 && x <= q.x.1 + 1e-12 && y >= -1e-12 && y <= q.y.1 + 1e-12,
                        "{sector:?}: the face's ray at {way} reads ({x}, {y}) off {:?} {:?}",
                        q.x,
                        q.y
                    );
                }
            }
        }
    }
}

/// The sizes of cell about the vertex a pair is asked over, the least last.
const CELLS: [f64; 4] = [0.2, 0.05, 0.01, 0.002];

/// The pair's answers in either order, over each of [`CELLS`] about the vertex.
fn asked((a, one): (&Wall, &Boundary), (b, other): (&Wall, &Boundary)) -> [[Outcome; 2]; 4] {
    let (s, t, local) = (a.surface(), b.surface(), at_the_corner());
    let near = Near {
        edges: Vec::new(),
        vertices: vec![vertex(1)],
    };
    CELLS.map(|r| {
        let (x, y) = (
            piece(&s, one, &local, 1, about(a, r)),
            piece(&t, other, &local, 2, about(b, r)),
        );
        [
            certify_pair(&x, &y, &near, band()),
            certify_pair(&y, &x, &near, band()),
        ]
    })
}

/// A pair that is `parted` is certified in the least cell, and one that is not
/// in none. A larger cell of a pair that is may split.
fn assert_parted(what: &str, got: &[[Outcome; 2]; 4], parted: bool) {
    let least = &got[CELLS.len() - 1];
    if parted {
        assert!(least.iter().all(certified), "{what}: {got:?}");
    } else {
        assert!(!got.iter().flatten().any(certified), "{what}: {got:?}");
    }
}

fn certified(o: &Outcome) -> bool {
    matches!(o, Outcome::Certified { .. })
}

/// **Two sectors of one wall are parted only where they are apart**: the
/// sector between a line and a row certifies against the one diagonally
/// opposite. Against one that laps it, one that holds it and a copy of itself
/// it does not, in either order. Red if a quadrant is read on the wrong side
/// of an edge.
#[test]
fn two_corners_of_a_spline_wall_certify_only_where_apart() {
    let one = Sector::of(0.0, 50.0, true).face(&UPRIGHT, 10);
    for (other, parted, what) in [
        (Sector::of(180.0, 50.0, true), true, "diagonally opposite"),
        (Sector::of(-20.0, 110.0, false), false, "lapping it"),
        (Sector::of(-90.0, 160.0, true), false, "holding it"),
        (Sector::of(0.0, 50.0, true), false, "on itself"),
    ] {
        let got = asked((&UPRIGHT, &one), (&UPRIGHT, &other.face(&UPRIGHT, 20)));
        assert_parted(what, &got, parted);
    }
}

/// **Two walls that cross at the vertex are never certified there**, and two
/// that lie apart in it are: over one sector of `x` and `z`, the second wall
/// stands off the first by `0.5·x` on one side of the crossing and by the same
/// the other way past it. The folded one leans back over the first, so the
/// two meet along the ray `z = −x`, inside both corners. Red if a quadrant
/// that holds more or less than the face signs it.
#[test]
fn walls_crossing_at_a_vertex_alone_are_not_certified() {
    let sector = Sector::of(-70.0, 70.0, false);
    for (lean, parted) in [(-0.5, true), (0.5, false)] {
        for turn in [0.0, 0.7] {
            let first = Wall { turn, ..UPRIGHT };
            // `0.5·x + lean·z` off the first, and `z ≤ 0` in the sector.
            let second = Wall {
                slope: 0.5,
                lean,
                turn,
                ..UPRIGHT
            };
            let other = sector.face(&second, 20);
            let got = asked((&first, &sector.face(&first, 10)), (&second, &other));
            assert_parted(&format!("{lean} turned {turn}"), &got, parted);
        }
    }
}

/// Two walls whose lines leave the vertex along `+x`, the second's row bending
/// `0.5` less than the first's, with the tie tier 3 keeps of it at both, the
/// second to part from the first by `parting` along `y`.
fn tied(first: (Wall, Sector), second: (Wall, Sector), parting: f64) -> [Boundary; 2] {
    let vec = |p: Vec3<f64>| Vec3::new(iv0(p.x), iv0(p.y), iv0(p.z));
    let of = |(wall, sector): (Wall, Sector), n: u64| {
        sector.face(&wall, n).with_tie_between(
            vertex(1),
            [edge(10), edge(20)],
            vec(wall.posed(Vec3::new(1.0, 0.0, 0.0))),
            vec(wall.posed(Vec3::new(0.0, parting, 0.0))),
        )
    };
    [of(first, 10), of(second, 20)]
}

/// The wall above the line `z = 0` and the one below it.
const ABOVE: Sector = Sector {
    from: 0.0,
    sweep: 60.0,
    line_first: true,
};
const BELOW: Sector = Sector {
    from: -50.0,
    sweep: 50.0,
    line_first: false,
};

/// **Two walls tied along their lines, one above and one below, are parted by
/// the tie** ([`tied_parted`]), as built and turned. They are not where the
/// tie says the lines part the other way than they bend. And they are not where
/// the second's line leaves back over the first's and crosses it again further
/// out: its slope is `4√ε`, scaled to the band so that at every ε the two lap by
/// `16 ε`, past the one ε that the tie concedes. Red if the tie reads a
/// quadrant's side wide of its line ([`chart_side`]), if it reads the bends
/// against no way to part, or if it reads them and not the rate.
#[test]
fn two_walls_tied_along_their_lines_part_where_the_lines_do() {
    for turn in [0.0, 0.7] {
        let first = Wall { turn, ..UPRIGHT };
        let second = |slope: f64| Wall {
            bend: 0.5,
            slope,
            turn,
            ..UPRIGHT
        };
        // The lap is `slope²/(2·0.5)`, half the bends' difference of 0.5.
        let back = 4.0 * band().zero().sqrt();
        for (slope, parting, parted) in [(0.0, -0.5, true), (0.0, 0.5, false), (back, -0.5, false)]
        {
            let second = second(slope);
            let [a, b] = tied((first, ABOVE), (second, BELOW), parting);
            let got = asked((&first, &a), (&second, &b));
            let what = format!("slope {slope}, parting {parting}, turned {turn}");
            assert_parted(&what, &got, parted);
        }
    }
}

/// **Two walls tied along their lines and both below them are parted by a
/// lean, and refused where they have none** ([`tangent_sheets`]). The second
/// leans off the first and is parted, or back across it and is not. With no
/// lean the two are tangent over the whole sector. Both such pairs have one
/// tie, and one of them crosses: twisted, the second wall passes through the
/// first along the ray `x = −4z`, inside both corners. So the lines' bends do not
/// say, and each is refused at once, naming the second order. Red if the tie is
/// read by its lines alone.
#[test]
fn two_walls_tangent_over_a_sector_are_refused_whether_or_not_they_cross() {
    for turn in [0.0, 0.7] {
        let first = Wall { turn, ..UPRIGHT };
        let refused = |o: &Outcome| {
            matches!(
                o,
                Outcome::Refuse(EngineRefusal::Uncertified {
                    shared: SharedCell::Vertex(v),
                    arm: CertificateArm::SecondOrder,
                    spent: None,
                    ..
                }) if *v == vertex(1)
            )
        };
        for (lean, twist) in [(0.5, 0.0), (-0.5, 0.0), (0.0, 0.0), (0.0, -1.0)] {
            let second = Wall {
                bend: 0.5,
                lean,
                twist,
                turn,
                ..UPRIGHT
            };
            // Where the two meet, but at the vertex.
            let off = |x: f64, z: f64| second.height(x, z) - first.height(x, z);
            let (near, far) = (off(0.01, -0.00001), off(0.01, -0.01));
            assert_eq!(near * far < 0.0, lean < 0.0 || twist < 0.0, "{near} {far}");
            let [a, b] = tied((first, BELOW), (second, BELOW), -0.5);
            let got = asked((&first, &a), (&second, &b));
            let what = format!("lean {lean}, twist {twist}, turned {turn}");
            assert_parted(&what, &got, lean > 0.0);
            let least = &got[CELLS.len() - 1];
            assert!(
                least.iter().all(|o| refused(o) == (lean == 0.0)),
                "{what}: {got:?}"
            );
        }
    }
}

/// **A crease is never read across** ([`chart_c1`]): the second wall's line
/// bends away from the first's, and `0.001` from the vertex its slope jumps, and
/// the line turns back over it. Each piece bends the way the tie says, so
/// the second derivatives' hull over the two shows nothing of the turn. Neither
/// the pair above and below the line nor the pair both below it is certified in
/// any cell, in either order, at a corner of a line and a row or of two lines.
/// With no jump each pair is. Red if the tie does not ask that the chart is C¹
/// ([`tied_flat`]).
#[test]
fn walls_that_turn_back_at_a_crease_are_not_parted_by_the_tie() {
    let square = |s: Sector| Sector {
        from: if s.from < 0.0 { -90.0 } else { 0.0 },
        sweep: 90.0,
        ..s
    };
    for turn in [0.0, 0.7] {
        let first = Wall { turn, ..UPRIGHT };
        for (jump, parted) in [(0.0, true), (0.05, false)] {
            for (above, lean) in [(ABOVE, 0.0), (BELOW, 0.5)] {
                let second = Wall {
                    bend: 0.5,
                    lean,
                    jump,
                    turn,
                    ..UPRIGHT
                };
                // Just past the crease the second is over the first.
                let off = |x: f64| second.height(x, 0.0) - first.height(x, 0.0);
                assert!(off(0.0009) < 0.0 && (off(0.0012) > 0.0) != parted);
                for (above, below) in [(above, BELOW), (square(above), square(BELOW))] {
                    let [a, b] = tied((first, above), (second, below), -0.5);
                    let got = asked((&first, &a), (&second, &b));
                    let what = format!("jump {jump}, lean {lean}, turned {turn}, {above:?}");
                    assert_parted(&what, &got, parted);
                }
            }
        }
    }
}

/// **No quadrant is presented over a reach that holds a crease**
/// ([`chart_c1`], [`quadrant`]), and one is where the reach stops short of it.
#[test]
fn a_splines_quadrant_holds_no_crease() {
    let wall = Wall {
        jump: 0.05,
        ..UPRIGHT
    };
    let (s, local) = (wall.surface(), at_the_corner());
    let b = ABOVE.face(&wall, 10);
    for (r, read) in [(0.01, false), (0.0005, true)] {
        let x = piece(&s, &b, &local, 1, about(&wall, r));
        let got = present_chart(&x, &[], &[vertex(1)], band());
        assert_eq!(got.is_ok(), read, "a cell of {r}: {:?}", got.err());
    }
}

/// **A quadrant's side along its line is read off the line's own net**
/// ([`chart_side`]): `ψ` over it holds every sampled value, and where the line
/// lies in `ψ`'s zero set reads zero to a rounding at a length no centred form
/// does. Each way along each axis, from the chart's corner and its middle. A
/// slanted side is not read so. Red if the net is asked over the frame's own
/// rectangle, or over the line run the other way.
#[test]
fn a_quadrants_side_along_a_coordinate_line_is_read_off_the_lines_net() {
    for (at, run) in [((0.5, 0.5), 0.4), ((0.0, 1.0), 0.9)] {
        let wall = Wall {
            at,
            lean: 0.3,
            twist: 0.4,
            ..UPRIGHT
        };
        let s = wall.surface();
        let inward = (if at.0 == 0.0 { 1.0 } else { -1.0 }, -1.0);
        let ways = [[inward.0, 0.0], [0.0, inward.1]];
        for (k, way) in ways.into_iter().enumerate() {
            let p = Presented {
                surface: &s,
                map: Map::Affine {
                    o: [iv0(at.0), iv0(at.1)],
                    a: way.map(iv0),
                    b: [iv0(0.5 * inward.0), iv0(0.7 * inward.1)],
                },
                x: (0.0, run),
                y: (0.0, 0.1),
                zero: Zero::Point(Side::XLo, Side::YLo, CornerAt::built_at(vertex(1))),
                corner: true,
                dip: iv0(0.0),
                cache: Cache::default(),
                origin: None,
            };
            let plane = |n: [f64; 3]| Psi::Linear {
                n: Vec3::new(iv0(n[0]), iv0(n[1]), iv0(n[2])),
                q: origin(),
            };
            let slanted = ((0.0, 0.0), (0.0, 0.1));
            assert!(chart_side(&p, slanted.0, slanted.1).is_none(), "slanted");
            // The plane the line lies in, square to the other axis, and one
            // it does not lie in.
            let own = [[0.0, 0.0, 1.0], [1.0, 0.0, 0.0]][k];
            for (n, zero) in [(own, true), ([0.3, 1.0, 0.4], false)] {
                let got = on_side(&plane(n), &p, (0.0, run), (0.0, 0.0)).expect("a value");
                for i in 0..=20 {
                    let t = run * f64::from(i) / 20.0;
                    let q = wall.point((at.0 + t * way[0], at.1 + t * way[1]));
                    let value = n[0] * q.x + n[1] * q.y + n[2] * q.z;
                    assert!(
                        certified_lo(got) <= value + 1e-14 && value - 1e-14 <= certified_hi(got),
                        "{at:?} {way:?} {n:?} at {t}: {value} off {got:?}"
                    );
                }
                assert!(
                    !zero || certified_hi(got.abs()) < 1e-14,
                    "{at:?} {way:?}: the line is on its plane: {got:?}"
                );
            }
        }
    }
}
