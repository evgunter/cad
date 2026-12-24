//! **A cell a gap past a line of its face, on the side the face is not on**
//! ([`off_the_face_to_a_line`]).
//!
//! Every row is of the wall and the floor a cut leaves on a rod: a unit
//! cylinder's face that stands to `v = 4` over `u ∈ [0, A]` and to its rim
//! `v = 1` over `u ∈ [A, π]`, and the plane face `z = 1` inside that rim,
//! which runs on past the seam `V` at `u = π` along the same circle. The
//! floor is read there by that circle run on through `V`, which no carrier
//! signs, so a pair of cells is parted only where the wall's is presented.

use core::f64::consts::PI;

use super::*;

/// Where the wall's step stands: `u` past it is off the wall over the rim.
const A: f64 = PI - 0.4;

/// How far past the rim a cell may be cut: on it, a few roundings past it,
/// and far enough that no rounding is in question.
const GAPS: [f64; 6] = [0.0, 1e-15, 1e-14, 1e-12, 1e-9, 1e-3];

/// How wide each side of its value a line of the wall is enclosed: a point,
/// as a body at `f64` stores it, and past the touch, as a cut at `Interval`
/// leaves it.
const WIDTHS: [f64; 2] = [0.0, 4e-15];

/// Where the rod stands: its foot, and its frame.
#[derive(Clone, Copy)]
struct Pose {
    o: [f64; 3],
    x: [f64; 3],
    y: [f64; 3],
    z: [f64; 3],
}

const POSES: [(&str, Pose); 3] = [
    (
        "upright",
        Pose {
            o: [0.0; 3],
            x: [1.0, 0.0, 0.0],
            y: [0.0, 1.0, 0.0],
            z: [0.0, 0.0, 1.0],
        },
    ),
    (
        "leaning",
        Pose {
            o: [0.3, -0.2, 0.1],
            x: [2.0 / 7.0, 3.0 / 7.0, 6.0 / 7.0],
            y: [6.0 / 7.0, 2.0 / 7.0, -3.0 / 7.0],
            z: [-3.0 / 7.0, 6.0 / 7.0, -2.0 / 7.0],
        },
    ),
    (
        "a hundred units off",
        Pose {
            o: [100.0, -100.0, 100.0],
            x: [0.0, 0.0, 1.0],
            y: [1.0, 0.0, 0.0],
            z: [0.0, 1.0, 0.0],
        },
    ),
];

impl Pose {
    fn dir(self, [x, y, z]: [f64; 3]) -> Vec3<Interval> {
        let on =
            |k: usize| iv0(self.x[k]) * at(x) + iv0(self.y[k]) * at(y) + iv0(self.z[k]) * at(z);
        Vec3::new(on(0), on(1), on(2))
    }

    fn point(self, p: [f64; 3]) -> Point3<Interval> {
        Point3::new(iv0(self.o[0]), iv0(self.o[1]), iv0(self.o[2])) + self.dir(p)
    }

    /// The rod's point at `(u, v)`.
    fn on_wall(self, (u, v): (f64, f64)) -> Point3<Interval> {
        self.point([u.cos(), u.sin(), v])
    }

    /// The wall's circle at `v`, run the way of `up` (`±1`) about the axis.
    fn circle(self, v: f64, up: f64, span: (f64, f64)) -> (Curve3<Interval>, (Interval, Interval)) {
        let carrier = Curve3::circle(
            self.point([0.0, 0.0, v]),
            self.dir([0.0, 0.0, up]),
            geom_core::Size::fixture(iv0(1.0)),
            self.dir([1.0, 0.0, 0.0]),
        );
        (carrier, (iv0(span.0), iv0(span.1)))
    }

    fn cylinder(self) -> Surface<Interval> {
        Surface::Cylinder {
            frame: geom::Frame::new(
                self.point([0.0; 3]),
                self.dir([0.0, 0.0, 1.0]),
                self.dir([1.0, 0.0, 0.0]),
            ),
            radius: geom::Radius::fixture(iv0(1.0), Tol::witness()),
        }
    }

    fn plane(self) -> Surface<Interval> {
        Surface::Plane {
            frame: geom::Frame::new(
                self.point([0.0, 0.0, 1.0]),
                self.dir([0.0, 0.0, 1.0]),
                self.dir([1.0, 0.0, 0.0]),
            ),
        }
    }

    /// The wall's edge `n` along a coordinate line of its chart, from `a` to
    /// `b`, on its own carrier.
    fn wall_edge(self, n: u64, ends: [u64; 2], a: (f64, f64), b: (f64, f64)) -> Rim {
        let (held, value, arc) = if a.1 == b.1 {
            let up = (b.0 - a.0).signum();
            (Axis::V, a.1, self.circle(a.1, up, (a.0 * up, b.0 * up)))
        } else {
            let arc = chord_segment(self.on_wall(a), self.on_wall(b));
            (Axis::U, a.0, arc)
        };
        Rim {
            arc: Some(run_edge(arc)),
            ..rim(n, ends, held, value, a, b)
        }
    }

    /// The wall whose loop runs through `corners`, its vertices and edges
    /// numbered from one as they stand there.
    fn wall(self, corners: &[(f64, f64)]) -> Boundary {
        let n = corners.len();
        let key = |i: usize| (i % n) as u64 + 1;
        Boundary {
            closes: true,
            unmet: None,
            loops: [None, Some((0.0, 4.0))],
            corners: Vec::new(),
            sense: geom_brep::FaceSense::ALONG,
            edges: (0..n)
                .map(|i| {
                    self.wall_edge(
                        key(i),
                        [key(i), key(i + 1)],
                        corners[i],
                        corners[(i + 1) % n],
                    )
                })
                .collect(),
            vertices: (0..n)
                .map(|i| (vertex(key(i)), self.on_wall(corners[i])))
                .collect(),
            extent: Some([(0.0, PI), (0.0, 4.0)]),
            walk: None,
            facts: None,
        }
        .with_tier_3_read()
    }

    /// The wall stepped down to its rim past `u = A`: the rim is edge 3,
    /// from `V`, vertex 3.
    fn stepped(self) -> Boundary {
        self.wall(&[
            (0.0, 0.0),
            (PI, 0.0),
            (PI, 1.0),
            (A, 1.0),
            (A, 4.0),
            (0.0, 4.0),
        ])
    }

    /// The wall with a slit `wide` up from its rim, over the same `u`: the
    /// face comes back past it, to `v = 4`.
    fn slit(self, wide: f64) -> Boundary {
        self.wall(&[
            (0.0, 0.0),
            (PI, 0.0),
            (PI, 1.0),
            (A, 1.0),
            (A, 1.0 + wide),
            (PI, 1.0 + wide),
            (PI, 4.0),
            (0.0, 4.0),
        ])
    }

    /// The floor inside the rim: the rim's edge 3, the circle on past `V`,
    /// and the chord back.
    fn floor(self) -> Boundary {
        let edge_on = |n: u64, ends: [u64; 2], arc, plus| Rim {
            stated: None,
            key: edge(n),
            arc: Some(run_edge(arc)),
            ends: ends.map(vertex),
            uses: vec![Use {
                plus,
                image: None,
                iso: None,
                curve: None,
            }],
            ..Rim::bare()
        };
        let far = self.on_wall((A + PI, 1.0));
        Boundary {
            closes: false,
            unmet: None,
            loops: [None; 2],
            corners: Vec::new(),
            sense: geom_brep::FaceSense::ALONG,
            edges: vec![
                edge_on(3, [3, 4], self.circle(1.0, -1.0, (-PI, -A)), false),
                edge_on(20, [3, 20], self.circle(1.0, 1.0, (PI, A + PI)), true),
                edge_on(
                    21,
                    [20, 4],
                    chord_segment(far, self.on_wall((A, 1.0))),
                    true,
                ),
            ],
            vertices: BTreeMap::from([
                (vertex(3), self.on_wall((PI, 1.0))),
                (vertex(4), self.on_wall((A, 1.0))),
                (vertex(20), far),
            ]),
            extent: None,
            walk: None,
            facts: None,
        }
        .with_tier_3_read()
    }
}

/// The bound a line at `at` has, enclosed `wide` each way ([`enclosed`]), on
/// the side its value grows to.
fn far(at: f64, wide: f64) -> f64 {
    certified_hi(iv0(at) + Interval::from_bounds(-wide, wide))
}

/// `wall` with each line and corner of its loop enclosed `wide` each way.
fn enclosed(mut wall: Boundary, wide: f64) -> Boundary {
    let by = Interval::from_bounds(-wide, wide);
    for u in wall.edges.iter_mut().flat_map(|e| &mut e.uses) {
        if let Some(iso) = &mut u.iso {
            iso.at = iso.at + by;
        }
        if let Some(ends) = &mut u.image {
            *ends = ends.map(|p| Point2::new(p.x + by, p.y + by));
        }
    }
    wall
}

/// `f` of the cell `rect` of face `n`, its boundary read on its own ball, or
/// `reach` of it where that is given.
fn on_cell<R>(
    n: u64,
    (surface, boundary): (&Surface<Interval>, &Boundary),
    rect: ChartRect,
    reach: Option<&[usize]>,
    f: impl FnOnce(&Piece<'_>) -> R,
) -> R {
    let ball = chart_ball(surface, rect.0, rect.1);
    let mut local = Local::of(boundary, ball, band());
    if let Some(reach) = reach {
        local.edges = reach.to_vec();
        local.vertices.clear();
    }
    f(&Piece {
        toward: None,
        face: face(n),
        surface,
        whole: false,
        boundary,
        u: rect.0,
        v: rect.1,
        local: &local,
        ball,
    })
}

/// What the wall's cell `rect` reads.
fn reads(pose: Pose, wall: &Boundary, rect: ChartRect, reach: Option<&[usize]>) -> Read {
    on_cell(1, (&pose.cylinder(), wall), rect, reach, |piece| {
        assert!(!piece.local.edges.is_empty(), "{rect:?} is beside an edge");
        let shared: Vec<usize> = piece
            .local
            .edges
            .iter()
            .copied()
            .filter(|&i| i == 2)
            .collect();
        read(present_chart(piece, &shared, &[], band()))
    })
}

/// **A cell off the face a gap past its line holds none of it, however wide
/// the gap**: past the rim and past the step, from the line's far bound, in
/// each pose. Red if a gap is held to the touch: past a few roundings each
/// then reads `Local`, and so does every smaller cell on the same cut.
#[test]
fn a_cell_a_gap_past_a_line_holds_none_of_the_face() {
    for (what, pose) in POSES {
        for wide in WIDTHS {
            let wall = enclosed(pose.stepped(), wide);
            for gap in GAPS {
                let past = |line: f64| (far(line, wide) + gap, far(line, wide) + gap + 0.01);
                for (side, cell) in [
                    ("the rim", ((PI - 0.03, PI - 0.02), past(1.0))),
                    ("the rim at V", ((PI - 0.01, PI), past(1.0))),
                    ("the step", (past(A), (2.0, 2.01))),
                    ("both", (past(A), past(1.0))),
                ] {
                    assert_eq!(
                        reads(pose, &wall, cell, None),
                        Read::Vacuous,
                        "{what}, {gap:e} past {side}, enclosed {wide:e} each way"
                    );
                }
            }
        }
    }
}

/// **What a grown cell takes in is read with it.** Past the slit the face
/// stands on both sides, and a cell there told of the rim alone lies past it
/// as a cell off the face does. Grown to the rim it holds the slit's other
/// line, which has it on its face side, so it is not read as holding none
/// of the face. Red if a cell is grown over a boundary it does not read.
#[test]
fn a_face_that_comes_back_in_the_gap_is_not_read_vacuous() {
    for (what, pose) in POSES {
        for slit in [1e-12, 1e-6, 1e-3] {
            for wide in WIDTHS {
                let wall = enclosed(pose.slit(slit), wide);
                for gap in GAPS {
                    let v = far(1.0 + slit, wide) + gap;
                    let cell = ((PI - 0.03, PI - 0.02), (v, v + 0.01));
                    let past = format!("{what}: {gap:e} past a slit {slit:e} wide");
                    assert_ne!(
                        reads(pose, &wall, cell, Some(&[2])),
                        Read::Vacuous,
                        "{past}, told of the rim alone"
                    );
                    assert!(
                        matches!(reads(pose, &wall, cell, None), Read::Of(..)),
                        "{past}, on the face"
                    );
                }
            }
        }
    }
}

/// Whether the wall's cell from `v` up beside `V` is certified against the
/// floor's cell about `V`, either face first.
fn against_the_floor(pose: Pose, wall: &Boundary, v: f64) -> bool {
    let (cylinder, plane, floor) = (pose.cylinder(), pose.plane(), pose.floor());
    let above = ((PI - 0.03, PI - 0.02), (v, v + 0.01));
    let about_v = ((-1.001, -0.99), (-0.005, 0.04));
    on_cell(1, (&cylinder, wall), above, None, |x| {
        on_cell(2, (&plane, &floor), about_v, None, |y| {
            let holds = |x: &Piece<'_>, y: &Piece<'_>| {
                let shared = Shared::of(x.boundary, y.boundary, false);
                let near = Near::of(&shared, x.local, y.local);
                assert!(!near.edges.is_empty(), "the pair touches along the rim");
                matches!(certify_pair(x, y, &near, band()), Outcome::Certified { .. })
            };
            let one = holds(x, y);
            assert_eq!(one, holds(y, x), "one answer either face first");
            one
        })
    })
}

/// **The wall and the floor inside its rim are parted beside `V` wherever
/// the walk cut the wall past the rim**, and where the wall comes back
/// within the band of the floor, past a slit, they are not. Red if the gap
/// is held to the touch, or if the wall past the slit is read as off the
/// face.
#[test]
fn a_wall_is_parted_from_the_floor_in_its_rim_wherever_it_is_cut() {
    for (what, pose) in POSES {
        for wide in WIDTHS {
            let wall = enclosed(pose.stepped(), wide);
            for gap in GAPS {
                assert!(
                    against_the_floor(pose, &wall, far(1.0, wide) + gap),
                    "{what}: cut {gap:e} past the rim, enclosed {wide:e} each way"
                );
            }
            let slit = 0.5 * Tol::witness().eps();
            let back = enclosed(pose.slit(slit), wide);
            for gap in [0.0, 1e-15, 1e-14] {
                assert!(
                    !against_the_floor(pose, &back, far(1.0 + slit, wide) + gap),
                    "{what}: {gap:e} past a slit in the band, enclosed {wide:e} each way"
                );
            }
        }
    }
}
