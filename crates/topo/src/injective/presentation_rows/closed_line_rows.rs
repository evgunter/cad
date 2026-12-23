//! **A cylinder's rim read through its own vertex, two walls leaving it
//! there** ([`closed_line_at`], [`present_closed_line`]): a full parallel
//! closed at vertex 1, shared, and arcs `v = c0 + a·cos u + b·sin u` of the
//! chart ending at it, none shared, the face above the parallel. A cut that
//! touches a hole's rim leaves its wall so, the arcs its section's two
//! halves, tangent to the rim at the touch.

use core::f64::consts::PI;

use super::*;

type Cell = ((f64, f64), (f64, f64));

/// An arc of the chart over `u` in `span`, measured from the rim's vertex,
/// one end there.
#[derive(Clone, Debug)]
struct Arm {
    /// `v = v[0] + v[1]·cos u + v[2]·sin u`.
    v: [Interval; 3],
    span: (f64, f64),
    ends: [u64; 2],
}

/// `v = c·(1 − cos u) + b·sin u`, tangent to the rim where `b` is zero and
/// bending `c` off it: its half after the vertex and its half before it,
/// each at the vertex at `u = 0` exactly. An arc stored to end a turn on ends
/// at the `f64` below `2π`, where its rate is no longer zero, and is read at
/// order one.
fn halves(c: f64, b: f64) -> [Arm; 2] {
    let v = [iv0(c), iv0(-c), iv0(b)];
    [
        Arm {
            v,
            span: (0.0, PI),
            ends: [1, 2],
        },
        Arm {
            v,
            span: (-PI, 0.0),
            ends: [2, 1],
        },
    ]
}

/// How the rim's image is stored.
#[derive(Clone, Copy, Debug)]
enum Stored {
    /// From `0` to a turn on, its longitude stated as an angle
    /// ([`Iso::full`]): a rim as it is swept.
    Angle,
    /// From `−π` to the `f64` below `π`, its longitude a linear channel: a
    /// rim a cut has made anew, as `a_grazed_rim_never_pinches`'s bore is.
    Linear,
    /// A third of the way round, though its ends are named one vertex.
    Short,
}

/// The rim (edge 0, key 10), closed at vertex `at`, its image `stored` so,
/// and the arcs `arms` (keys 20 on).
fn wall(arms: &[Arm], at: u64, stored: Stored) -> Boundary {
    let (from, to, full) = match stored {
        Stored::Angle => (0.0, TURN, true),
        Stored::Linear => (-PI, PI.next_down(), false),
        Stored::Short => (0.0, TURN / 3.0, false),
    };
    let turn = (iv0(0.0), iv0(TURN));
    let p2 = |u: f64, v: f64| Point2::new(iv0(u), iv0(v));
    let circle = Curve3::circle(origin(), ez(), geom_core::Size::fixture(iv0(1.0)), ex());
    let rim = Rim {
        key: edge(10),
        arc: Some((circle.clone(), turn)),
        ends: [vertex(at); 2],
        uses: vec![Use {
            plus: true,
            image: Some([p2(from, 0.0), p2(to, 0.0)]),
            iso: Some(Iso {
                held: Axis::V,
                at: iv0(0.0),
                full,
            }),
            curve: None,
        }],
        ..Rim::bare()
    };
    let arcs = arms.iter().zip(20..).map(|(arm, key)| {
        let [c0, a, b] = arm.v;
        let (t0, t1) = arm.span;
        // The rim's vertex, at the end of the rim's image the arc runs from.
        let base = iv0(match (stored, arm.ends[0]) {
            (Stored::Linear, 1) => -PI,
            (Stored::Linear, _) => PI,
            _ => 0.0,
        });
        let at = |t: f64| Point2::new(base + iv0(t), c0 + a * iv0(t).cos() + b * iv0(t).sin());
        Rim {
            key: edge(key),
            arc: Some((circle.clone(), (iv0(t0), iv0(t1)))),
            ends: arm.ends.map(vertex),
            uses: vec![Use {
                plus: false,
                image: Some([at(t0), at(t1)]),
                iso: None,
                curve: Some(ChartCurve::harmonic_for_tests(Harmonic {
                    p0: [base, c0],
                    pa: [iv0(0.0), a],
                    pb: [iv0(0.0), b],
                    pl: [iv0(1.0), iv0(0.0)],
                })),
            }],
            ..Rim::bare()
        }
    });
    Boundary {
        closes: false,
        unmet: None,
        corners: Vec::new(),
        sense: geom_brep::FaceSense::ALONG,
        edges: core::iter::once(rim).chain(arcs).collect(),
        vertices: BTreeMap::from([(vertex(1), Point3::new(iv0(1.0), iv0(0.0), iv0(0.0)))]),
        extent: None,
        loops: [None; 2],
        walk: None,
        facts: None,
    }
}

/// `read` of the wall's presentation in `cell`, the rim and its vertex on
/// the shared cell, every edge in reach.
fn read_in<R>(
    b: &Boundary,
    (u, v): Cell,
    read: impl FnOnce(Result<Presentation<'_>, Unpresented>) -> R,
) -> R {
    read_with(b, (u, v), vec![vertex(1)], read)
}

/// [`read_in`], the cell holding `vertices`.
fn read_with<R>(
    b: &Boundary,
    (u, v): Cell,
    vertices: Vec<VertexKey>,
    read: impl FnOnce(Result<Presentation<'_>, Unpresented>) -> R,
) -> R {
    let s = cylinder();
    let local = Local {
        edges: (0..b.edges.len()).collect(),
        vertices,
    };
    let piece = Piece {
        toward: None,
        face: FaceKey::default(),
        surface: &s,
        whole: false,
        boundary: b,
        u,
        v,
        local: &local,
        ball: Ball::holding(origin(), origin()),
    };
    read(present_chart(&piece, &[0], &[vertex(1)], band()))
}

/// The square cell of half-side `h` about the vertex, at `u = 0`.
fn about(h: f64) -> Cell {
    ((-h, h), (-h, h))
}

/// Why the wall is not presented in `cell`, or `None` where it is, by the
/// rim: its side at `v = 0` the zero, the face above it.
fn refused(b: &Boundary, cell: Cell) -> Option<Unpresented> {
    read_in(b, cell, |got| match got {
        Ok(Presentation::Of(q)) => {
            assert!(
                matches!(&q.zero, Zero::Side(Side::YLo, along) if along.edges == [edge(10)]),
                "read by the rim: {:?}",
                q.zero
            );
            assert!(
                q.y.0 >= -1e-12 && q.y.1 > 0.0,
                "the face's side alone: {:?}",
                q.y
            );
            None
        }
        Ok(_) => panic!("one presentation, by the rim"),
        Err(e) => Some(e),
    })
}

/// **Two arcs tangent to the rim at its vertex, bending onto the face's
/// side, are read by the rim alone, in cells of any size about it**; so are
/// two at a decided angle onto it, and one of each; and so whichever way the
/// rim's image is stored. Red if the rim's vertex is typed unread, if an arc
/// running back along the rim is not asked at order two, or if the rim is
/// asked to state its longitude as an angle.
#[test]
fn a_rim_is_read_through_its_vertex_where_two_arcs_leave_it_onto_the_face() {
    let tangent = halves(0.75, 0.0);
    // `v = |sin u|` about the vertex: 45° up on both sides.
    let [up, _] = halves(0.0, 1.0);
    let [_, down] = halves(0.0, -1.0);
    let steep = [up, down];
    let mixed = [tangent[0].clone(), steep[1].clone()];
    for (what, arms) in [("tangent", &tangent), ("steep", &steep), ("mixed", &mixed)] {
        for (stored, at) in [(Stored::Angle, 0.0), (Stored::Linear, PI)] {
            for h in [0.1, 1e-3, 1e-6] {
                let b = wall(arms, 1, stored);
                let cell = ((at - h, at + h), (-h, h));
                assert_eq!(
                    refused(&b, cell),
                    None,
                    "{what}, a cell of {h}, the rim {stored:?}"
                );
            }
        }
    }
}

/// **An arc that crosses to the partner's side is never read past**, the
/// other arc left as it was: tangent and bending off the face, before the
/// vertex or after it, whatever the cell; or at a decided angle off it,
/// which is a fact of the face and `Structural`. Red if the arcs are not
/// asked how they leave the vertex.
#[test]
fn an_arc_leaving_the_rims_vertex_across_it_is_not_read() {
    let (onto, off) = (halves(0.75, 0.0), halves(-0.75, 0.0));
    let [_, steep_before] = halves(0.0, 1.0);
    let [steep_after, _] = halves(0.0, -1.0);
    for h in [0.1, 1e-3, 1e-6] {
        for (what, arms) in [
            ("after", [off[0].clone(), onto[1].clone()]),
            ("before", [onto[0].clone(), off[1].clone()]),
        ] {
            let got = refused(&wall(&arms, 1, Stored::Angle), about(h));
            assert!(got.is_some(), "bending off it {what} the vertex, at {h}");
        }
        for (what, arms) in [
            ("after", [steep_after.clone(), onto[1].clone()]),
            ("before", [onto[0].clone(), steep_before.clone()]),
        ] {
            assert_eq!(
                refused(&wall(&arms, 1, Stored::Angle), about(h)),
                Some(Unpresented::Structural(Stuck::at(vertex(1)))),
                "falling across it {what} the vertex, at {h}"
            );
        }
    }
}

/// **An arc whose bend off the rim is not decided is not read**: one on the
/// rim itself, and one whose bend is an enclosure holding zero. Red if order
/// two admits a bend that is not decided onto the face.
#[test]
fn an_arc_whose_bend_off_the_rim_is_undecided_is_not_read() {
    let [_, before] = halves(0.75, 0.0);
    let slack = Interval::from_bounds(-1e-12, 1e-12);
    for (what, c) in [("on the rim", iv0(0.0)), ("either side of it", slack)] {
        let after = Arm {
            v: [c, -c, iv0(0.0)],
            span: (0.0, PI),
            ends: [1, 2],
        };
        let b = wall(&[after, before.clone()], 1, Stored::Angle);
        for h in [0.1, 1e-3, 1e-6] {
            assert_eq!(
                refused(&b, about(h)),
                Some(Unpresented::Local(None)),
                "{what}, a cell of {h}"
            );
        }
    }
}

/// **An arc that leaves onto the face and comes back across the rim in the
/// cell is not read there, and is in a smaller one**: `v = ½·sin u` over
/// `u` to 4, which crosses at `π`. Red if an arc is asked about its vertex
/// alone.
#[test]
fn an_arc_that_comes_back_across_the_rim_in_the_cell_is_not_read() {
    let [_, before] = halves(0.75, 0.0);
    let after = Arm {
        v: [iv0(0.0), iv0(0.0), iv0(0.5)],
        span: (0.0, 4.0),
        ends: [1, 2],
    };
    let b = wall(&[after, before], 1, Stored::Angle);
    assert_eq!(refused(&b, about(0.1)), None, "about the vertex");
    let far = ((-0.1, 3.5), (-0.2, 0.6));
    assert!(refused(&b, far).is_some(), "a cell holding the crossing");
}

/// **A copy of an arc a turn on, in the cell across the rim, is not passed
/// over**: `v = ½·sin u` over a hair less than a turn leaves the vertex onto
/// the face and is below the rim past `π`, so its last stretch lies just
/// before the vertex, a turn back, on the partner's side.
/// Red if only the arc's copy through the vertex is asked.
#[test]
fn an_arcs_copy_a_turn_on_across_the_rim_is_not_passed_over() {
    let [_, before] = halves(0.75, 0.0);
    // Onto the face from the vertex, below the rim over (π, 2π).
    let after = Arm {
        v: [iv0(0.0), iv0(0.0), iv0(0.5)],
        span: (0.0, TURN - 0.05),
        ends: [1, 2],
    };
    let b = wall(&[after, before], 1, Stored::Angle);
    let cell = ((-0.1, 0.1), (-0.1, 0.1));
    assert!(refused(&b, cell).is_some());
}

/// **What the reading takes for its rim** ([`closed_line_at`]): the shared
/// line all the way round, closed at the vertex the arcs leave. Not one that
/// closes at another vertex, whose own join the arcs do not end at; not one
/// whose image runs a third of the way, whatever its ends are named; not one the pair
/// does not share; nor one on another chart. A third arc is held as the
/// other two are.
#[test]
fn only_a_shared_full_line_closed_at_the_arcs_vertex_is_read_so() {
    let arms = halves(0.75, 0.0);
    let s = cylinder();
    let at = |b: &Boundary, near: &[usize]| {
        closed_line_at(&s, b, &(0..b.edges.len()).collect::<Vec<_>>(), near)
    };
    assert_eq!(
        at(&wall(&arms, 1, Stored::Angle), &[0]),
        Some((0, vertex(1))),
        "the rim"
    );
    assert_eq!(
        at(&wall(&arms, 3, Stored::Angle), &[0]),
        None,
        "closed elsewhere"
    );
    assert_eq!(
        at(&wall(&arms, 1, Stored::Short), &[0]),
        None,
        "not all the way round"
    );
    assert_eq!(at(&wall(&arms, 1, Stored::Angle), &[1]), None, "not shared");
    let b = wall(&arms, 1, Stored::Angle);
    assert_eq!(
        closed_line_at(&unit_sphere(), &b, &[0, 1, 2], &[0]),
        None,
        "on a sphere"
    );
    // An arc closed at the vertex leaves it at both its ends, and one end
    // is all that is asked of an arc here.
    let round = Arm {
        v: [iv0(0.75), iv0(-0.75), iv0(0.0)],
        span: (0.0, TURN),
        ends: [1, 1],
    };
    assert_eq!(
        at(&wall(&[round], 1, Stored::Angle), &[0]),
        None,
        "a closed arc"
    );
    let [third, _] = halves(1.5, 0.0);
    let three = |third: Arm| wall(&[arms[0].clone(), arms[1].clone(), third], 1, Stored::Angle);
    assert_eq!(refused(&three(third), about(0.01)), None, "a third onto it");
    let [third, _] = halves(-1.5, 0.0);
    assert!(
        refused(&three(third), about(0.01)).is_some(),
        "a third across it"
    );
}

/// **Two such walls on one cylinder, on one side of the rim they share, are
/// never parted**: folded back over each other, they meet all along it.
#[test]
fn two_such_walls_folded_over_each_other_are_not_parted() {
    let b = wall(&halves(0.75, 0.0), 1, Stored::Angle);
    let s = cylinder();
    let local = Local {
        edges: vec![0, 1, 2],
        vertices: vec![vertex(1)],
    };
    let near = Near {
        edges: vec![(0, 0)],
        vertices: vec![vertex(1)],
    };
    let none = FacePoses::default();
    for h in [0.1, 1e-3, 1e-6] {
        let (u, v) = about(h);
        let cell = Piece {
            toward: None,
            face: FaceKey::default(),
            surface: &s,
            whole: false,
            boundary: &b,
            u,
            v,
            local: &local,
            ball: Ball::holding(origin(), origin()),
        };
        let got = first_order(&cell, &cell, &near, band(), true, (&none, &none), None);
        assert!(
            !matches!(got, Outcome::Certified { .. }),
            "a cell of {h}: {got:?}"
        );
    }
}

/// **A cell about the rim's vertex that holds more is `Local`**, a smaller
/// one holding the vertex alone being read ([`unread_corners`]): with a wall
/// that does not end there, with another vertex, or a turn wide. Red if the
/// corner is typed as one no cell reads.
#[test]
fn a_larger_cell_about_the_rims_vertex_is_left_to_a_smaller_one() {
    let arms = halves(0.75, 0.0);
    let apart = Arm {
        v: [iv0(0.5), iv0(0.0), iv0(0.0)],
        span: (-1.0, 1.0),
        ends: [3, 4],
    };
    let b = wall(&[arms[0].clone(), arms[1].clone(), apart], 1, Stored::Angle);
    assert_eq!(
        refused(&b, about(0.6)),
        Some(Unpresented::Local(None)),
        "with a wall apart from it"
    );
    let b = wall(&arms, 1, Stored::Angle);
    let two = read_with(&b, about(0.1), vec![vertex(1), vertex(2)], |got| got.err());
    assert_eq!(two, Some(Unpresented::Local(None)), "with another vertex");
    let wide = ((-3.2, 3.2), (-0.1, 1.6));
    assert_eq!(
        refused(&b, wide),
        Some(Unpresented::Local(None)),
        "a turn wide"
    );
}
