//! **A plane strip sharing both its long sides with one cylinder wall**
//! ([`parted_at_one_edge`]): `z = 0` between `y = 0` and `y = w`, a metre
//! along `x`, whose two sides are rulings of the wall over the rest of the
//! cylinder's turn, or of the short wall over the strip.

use super::*;

/// The strip's length and the cylinder's radius.
const LONG: f64 = 1.0;
const R: f64 = 0.3;

/// Which of the cylinder's two walls between the strip's sides.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Wall {
    /// The rest of the turn, which leaves each side away from the strip.
    Rest,
    /// The short one, over the strip.
    Short,
}

/// The strip, `w` across, its sides the edges 1 (`y = 0`) and 3 (`y = w`),
/// and `wall` between the same two edges. The cylinder's axis runs along
/// `x`, under the strip's middle; its chart's `u` turns from straight up
/// toward `y = 0`, and `v` is `x`. Where `over` is not zero the second side
/// is no common line: the strip runs `over` past `y = w` and the wall
/// begins `over` short of it, each told it ends on edge 3, so the two
/// cross along `y = w`.
struct Pair {
    plane: Surface<Interval>,
    strip: Boundary,
    cylinder: Surface<Interval>,
    wall: Boundary,
    /// Half the turn over the strip.
    half: f64,
}

fn pair(w: f64, wall: Wall, over: f64) -> Pair {
    let half = (0.5 * w / R).asin();
    let down = -R * half.cos();
    let end = w + over;
    let (plane, strip) = polygon_face(&[(0.0, 0.0), (LONG, 0.0), (LONG, end), (0.0, end)]);
    let cylinder = Surface::Cylinder {
        frame: geom::Frame::new(
            Point3::new(iv0(0.0), iv0(0.5 * w), iv0(down)),
            Vec3::new(iv0(1.0), iv0(0.0), iv0(0.0)),
            Vec3::new(iv0(0.0), iv0(0.0), iv0(1.0)),
        ),
        radius: geom::Radius::fixture(iv0(R), Tol::witness()),
    };
    // The chart turns from `z` toward `x × z = −y`, so `y = w` is at `−half`.
    let short = ((0.5 * w - over) / R).asin();
    let (lo, hi) = match wall {
        Wall::Rest => (half, core::f64::consts::TAU - short),
        Wall::Short => (-half, half),
    };
    let ruling = |of: &Rim, from: (f64, f64), u: f64, plus: bool| {
        let at = |v: f64| {
            let (sin, cos) = u.sin_cos();
            Point3::new(iv0(v), iv0(0.5 * w - R * sin), iv0(down + R * cos))
        };
        Rim {
            arc: Some(run_edge(chord_segment(at(from.0), at(from.1)))),
            uses: vec![Use {
                plus,
                image: Some([p2((u, from.0)), p2((u, from.1))]),
                iso: Some(Iso {
                    held: Axis::U,
                    at: iv0(u),
                    full: false,
                }),
                curve: None,
            }],
            ..of.clone()
        }
    };
    // Edge 1 runs up `x` and edge 3 down it; each is used the way that
    // leaves the wall on its left, up at the greater turn.
    let (first, second) = match wall {
        Wall::Rest => (lo, hi),
        Wall::Short => (hi, lo),
    };
    let up = |u: f64| u == hi;
    let wall = Boundary {
        extent: Some([(lo, hi), (0.0, LONG)]),
        edges: vec![
            ruling(&strip.edges[0], (0.0, LONG), first, up(first)),
            ruling(&strip.edges[2], (LONG, 0.0), second, !up(second)),
        ],
        vertices: strip.vertices.clone(),
        walk: None,
        facts: None,
        ..strip.clone()
    };
    let class = crate::EdgeClass::Crease(geom_brep::Convexity::Convex);
    let facts = |b: Boundary| {
        b.with_runs()
            .with_vertex_runs(&[1, 2, 3, 4].map(vertex))
            .with_class(edge(1), class)
            .with_class(edge(3), class)
    };
    Pair {
        plane,
        strip: facts(strip),
        cylinder,
        wall: facts(wall),
        half,
    }
}

type Rect = ((f64, f64), (f64, f64));

impl Pair {
    /// The pair's cells read near both its sides, in both orders: whether
    /// one side alone parts them, and the pair's own answer.
    fn read(&self, strip: Rect, wall: Rect) -> [(bool, Outcome); 2] {
        self.asked(strip, wall, &[(0, 0), (2, 1)])
    }

    /// [`Self::read`] near the edges `at`, each its place on the strip and
    /// on the wall.
    fn asked(&self, strip: Rect, wall: Rect, at: &[(usize, usize)]) -> [(bool, Outcome); 2] {
        let (sl, wl) = (holding(&[0, 2], &[]), holding(&[0, 1], &[]));
        let piece = |n: u64, surface, boundary, local, (u, v): Rect| Piece {
            toward: None,
            face: face(n),
            surface,
            whole: false,
            boundary,
            u,
            v,
            local,
            ball: chart_ball(surface, u, v),
        };
        let a = piece(1, &self.plane, &self.strip, &sl, strip);
        let b = piece(2, &self.cylinder, &self.wall, &wl, wall);
        let fresh = (FacePoses::default(), FacePoses::default());
        let ask = |x: &Piece<'_>, y: &Piece<'_>, edges| {
            let near = Near {
                edges,
                vertices: Vec::new(),
            };
            let poses = (&fresh.0, &fresh.1);
            let alone = match near.edges[..] {
                [one] => {
                    let alone = Near::along(x.boundary, one, &near.vertices);
                    Some(first_order(x, y, &alone, band(), true, poses, None))
                        .filter(|read| matches!(read, Outcome::Certified { .. }))
                }
                _ => parted_at_one_edge(x, y, &near, band(), poses, None),
            }
            .is_some();
            (alone, certify_pair(x, y, &near, band()))
        };
        [
            ask(&a, &b, at.to_vec()),
            ask(&b, &a, at.iter().map(|&(s, w)| (w, s)).collect()),
        ]
    }
}

/// **A strip beside the rest of its cylinder is parted at the side its
/// partner's cell stands on**: in cells across the whole strip, against a
/// cell of the wall ending on either side, `w` or a millimetre long, for a
/// strip from a millimetre across to thirty ε. Red where the pair is asked
/// near both sides alone ([`parted_at_one_edge`] answering nothing).
#[test]
fn a_strip_between_two_sides_of_one_wall_is_parted_at_the_side_it_meets() {
    for w in [1e-3, 1e-5, 30.0 * Tol::witness().eps()] {
        let p = pair(w, Wall::Rest, 0.0);
        let across = ((0.4, 0.4 + 2.0 * w), (-w, 2.0 * w));
        for long in [w, 1e-3] {
            let turn = long / R;
            let whole = core::f64::consts::TAU - p.half;
            for u in [(p.half, p.half + turn), (whole - turn, whole)] {
                for (alone, got) in p.read(across, (u, (0.4, 0.4 + 2.0 * w))) {
                    assert!(alone, "{w}, {long}, {u:?}: one side alone parts it");
                    assert!(
                        matches!(got, Outcome::Certified { .. }),
                        "{w}, {long}, {u:?}: {got:?}"
                    );
                }
            }
        }
    }
}

/// **Cells that hold a point of both sides are never parted at one**: the
/// strip whole across, against the wall's whole turn, in cells of every
/// length along. The point of the other side they both hold is a common
/// point off the one asked. Red where the other side is still read as
/// shared.
#[test]
fn cells_that_hold_both_sides_are_never_parted_at_one() {
    for w in [1e-1, 1e-3, 1e-5] {
        let p = pair(w, Wall::Rest, 0.0);
        let whole = core::f64::consts::TAU - p.half;
        for long in [1.0, 1e-2, w] {
            let along = (0.0, long);
            for (alone, got) in p.read((along, (0.0, w)), ((p.half, whole), along)) {
                assert!(!alone, "{w}, {long}: {got:?}");
                assert!(
                    !matches!(got, Outcome::Certified { .. }),
                    "{w}, {long}: {got:?}"
                );
            }
        }
    }
}

/// **A strip within the band of the short wall over it is never parted**:
/// the wall stands `w²/8R` over the strip's middle at most, and leaves each
/// side to the strip's own side. Cells whole across, half across from
/// either side, and past the sides. Red where a separator stands the two
/// on two sides of it.
#[test]
fn a_strip_under_its_own_short_wall_is_never_parted() {
    for part in [0.05, 5.0] {
        let w = (8.0 * R * part * band().zero()).sqrt();
        let p = pair(w, Wall::Short, 0.0);
        let along = (0.4, 0.4 + w);
        let (h, m) = (p.half, 0.5 * w);
        let strips = [(0.0, w), (0.0, m), (m, w), (-w, 2.0 * w)];
        let walls = [(-h, h), (-h, 0.0), (0.0, h)];
        for v in strips {
            for u in walls {
                for (alone, got) in p.read((along, v), (u, along)) {
                    assert!(
                        !alone && !matches!(got, Outcome::Certified { .. }),
                        "{w}, {v:?}, {u:?}: {got:?}"
                    );
                }
            }
        }
    }
}

/// **A crossing beside one side is never hidden by asking near the other
/// alone**: the two run through each other along `y = w`, a fiftieth to a
/// fifth of the width from where each is told its second side is. Cells
/// drawn at random that both hold a point of it are never parted near the
/// first side, a line both hold. The second is a line of neither's partner,
/// so nothing is asked near it. Red where a certificate near one side says
/// nothing of the rest of the two cells.
#[test]
fn a_crossing_beside_a_side_is_never_parted_at_the_other() {
    let mut rng = test_utils::fuzz::pinned_sweep("two_shared_sides", 0x5eed_2510_e500_0001);
    for (w, part) in [(1e-1, 0.2), (1e-1, 0.02), (1e-2, 0.2), (1e-2, 0.02)] {
        let p = pair(w, Wall::Rest, part * w);
        let u = core::f64::consts::TAU - p.half;
        for _ in 0..40 {
            let mut span = |x: f64, by: f64| {
                let (a, b) = (rng.unit(), rng.unit());
                (x - by * a * a, x + by * b * b)
            };
            let (along, across, turn) = (span(0.5, 0.1), span(w, w), span(u, 4.0 * w / R));
            for (alone, got) in p.asked((along, across), (turn, along), &[(0, 0)]) {
                assert!(
                    !alone && !matches!(got, Outcome::Certified { .. }),
                    "{w}, {part}, {along:?} {across:?} {turn:?}: {got:?}"
                );
            }
        }
    }
}
