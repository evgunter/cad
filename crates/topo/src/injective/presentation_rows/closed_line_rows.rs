//! **A cylinder's rim read through its own vertex, two walls leaving it
//! there** ([`closed_line_at`], [`present_closed_line`]): a full parallel
//! closed at vertex 1, shared, and arcs `v = c0 + a·cos u + b·sin u` of the
//! chart ending at it, none shared, the face above the parallel. A cut that
//! touches a hole's rim leaves its wall so, the arcs its section's two
//! halves, tangent to the rim at the touch and tied to it by tier 3.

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
    /// Open: from the vertex, six tenths of the way round to another.
    Open,
}

/// Which side of the rim tier 3's ties put the tangent arcs on.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Ties {
    /// Each where it bends.
    Kept,
    /// None kept.
    Absent,
    /// The other side.
    Across,
    /// Where it bends, but with the rim's other end.
    OtherEnd,
    /// Where it bends, the tie stored arc first, so its parting is the
    /// rim's past the arc.
    KeptArcFirst,
    /// The other side, stored arc first.
    AcrossArcFirst,
}

/// [`tied`] with every tangent arc's tie kept, as a body at rest holds it.
fn wall(arms: &[Arm], at: u64, stored: Stored) -> Boundary {
    tied(arms, at, stored, Ties::Kept)
}

/// [`untied`], and tier 3's `ties` between the rim and each arc tangent to
/// it, or within a thousandth of it, at vertex 1 and bent off it: with the rim's start for one that leaves
/// the way the rim does, with its finish for one that leaves the other way.
fn tied(arms: &[Arm], at: u64, stored: Stored, ties: Ties) -> Boundary {
    let mut b = untied(arms, at, stored);
    let v3 = |x: f64, y: f64, z: f64| Vec3::new(iv0(x), iv0(y), iv0(z));
    let kept: Vec<Tie> = arms
        .iter()
        .zip(20..)
        .filter(|(arm, _)| ties != Ties::Absent && certified_lo(arm.v[2]).abs() < 1e-3)
        .filter_map(|(arm, key)| {
            let c = mid(arm.v[0]);
            let side = if matches!(ties, Ties::Across | Ties::AcrossArcFirst) {
                -c
            } else {
                c
            };
            let end = if arm.ends[0] == 1 {
                End::Start
            } else {
                End::Finish
            };
            let rim = if ties == Ties::OtherEnd {
                end.flip()
            } else {
                end
            };
            // A tie's parting runs from its first edge to its second.
            let (edges, ends, side) = if matches!(ties, Ties::KeptArcFirst | Ties::AcrossArcFirst) {
                ([edge(key), edge(10)], [end, rim], -side)
            } else {
                ([edge(10), edge(key)], [rim, end], side)
            };
            (c != 0.0).then(|| Tie {
                edges,
                ends,
                ray: v3(0.0, end.away(), 0.0),
                parting: v3(0.0, 0.0, side),
                parting_dir: v3(0.0, 0.0, side.signum()),
                arm: Some(geom_core::test_support::fixture_lever(iv0(1.0))),
                across: false,
            })
        })
        .collect();
    b.facts = Some(Facts {
        ties: BTreeMap::from([(vertex(1), kept)]),
        ..Facts::default()
    });
    b
}

/// The rim (edge 0, key 10), closed at vertex `at`, its image `stored` so,
/// and the arcs `arms` (keys 20 on).
fn untied(arms: &[Arm], at: u64, stored: Stored) -> Boundary {
    let (from, to, full) = match stored {
        Stored::Angle => (0.0, TURN, true),
        Stored::Linear => (-PI, PI.next_down(), false),
        Stored::Short => (0.0, TURN / 3.0, false),
        Stored::Open => (0.0, 0.6 * TURN, false),
    };
    let turn = (iv0(0.0), iv0(TURN));
    let p2 = |u: f64, v: f64| Point2::new(iv0(u), iv0(v));
    let circle = Curve3::circle(origin(), ez(), geom_core::Size::fixture(iv0(1.0)), ex());
    let rim = Rim {
        key: edge(10),
        arc: Some(RunEdge::new(circle.clone(), turn)),
        ends: match stored {
            Stored::Open => [vertex(at), vertex(9)],
            _ => [vertex(at); 2],
        },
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
            arc: Some(RunEdge::new(circle.clone(), (iv0(t0), iv0(t1)))),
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
        posed: false,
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
/// vertex or after it, whatever the cell; or at a decided angle off it.
/// Either is a fact of the face and `Structural`. Red if the arcs are not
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
            // Whatever tier 3 is said to hold: the bend is read too.
            for ties in [Ties::Kept, Ties::Across] {
                assert_eq!(
                    refused(&tied(&arms, 1, Stored::Angle, ties), about(h)),
                    Some(Unpresented::Structural(Stuck::at(vertex(1)))),
                    "bending off it {what} the vertex, at {h}, ties {ties:?}"
                );
            }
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

/// **A tied arc that first dips across the rim is read by how deep**: tier 3
/// puts it on the face's side, it starts at a rate decided off the face, and
/// its bend brings it back. Read where the dip, `r²/(2b)`, is a hundredth of
/// ε deep, and refused at once where it is a hundred bands deep or no tie
/// says its side. Red if a rate decided off the face refuses by its sign
/// alone, or if its depth is not read.
#[test]
fn a_tied_arc_that_dips_across_the_rim_is_read_by_its_depth() {
    let bend = 0.75;
    let [_, before] = halves(bend, 0.0);
    let dips = |depth: f64, ties| {
        let [after, _] = halves(bend, -(2.0 * bend * depth).sqrt());
        tied(&[after, before.clone()], 1, Stored::Angle, ties)
    };
    let (eps, band) = (band().zero(), band().escalate());
    for h in [0.1, 1e-3] {
        assert_eq!(refused(&dips(eps / 100.0, Ties::Kept), about(h)), None);
        for (what, b) in [
            ("deep", dips(100.0 * band, Ties::Kept)),
            ("untied", dips(eps / 100.0, Ties::Absent)),
        ] {
            assert_eq!(
                refused(&b, about(h)),
                Some(Unpresented::Structural(Stuck::at(vertex(1)))),
                "{what}, a cell of {h}"
            );
        }
    }
}

/// **An arc whose bend off the rim is not decided is not read**: one on the
/// rim itself, and one whose bend is an enclosure holding zero, though it is
/// tied to the rim on the face's side. No smaller
/// cell decides it, so it is refused at once. Red if order
/// two admits a bend that is not decided onto the face.
#[test]
fn an_arc_whose_bend_off_the_rim_is_undecided_is_not_read() {
    let [_, before] = halves(0.75, 0.0);
    // Its middle is onto the face, where the fixture puts its tie.
    let slack = Interval::from_bounds(-1e-12, 3e-12);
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
                Some(Unpresented::Structural(Stuck::at(vertex(1)))),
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
/// whose image runs a third of the way, whatever its ends are named; not an
/// open edge that runs six tenths of it, whose line ends at the vertex; not one the pair
/// does not share; nor one on another chart. A third arc is held as the
/// other two are.
#[test]
fn only_a_shared_full_line_closed_at_the_arcs_vertex_is_read_so() {
    let arms = halves(0.75, 0.0);
    let s = cylinder();
    let at = |b: &Boundary, near: &[usize]| {
        closed_line_at(&s, b, &(0..b.edges.len()).collect::<Vec<_>>(), near, band())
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
    // An open rim whose two ends a record ties, one class by name, is read
    // where they are decided within ε of one place, and not past it.
    let (eps, wide) = (band().zero(), band().escalate());
    for (short_by, read) in [
        (0.0, true),
        (0.9 * eps, true),
        (2.0 * eps, false),
        (2.0 * wide, false),
    ] {
        let mut named_one = wall(&arms, 1, Stored::Angle);
        named_one.edges[0].tied_ends = true;
        let image = named_one.edges[0].uses[0].image.as_mut().unwrap();
        image[1].x = iv0(TURN - short_by);
        assert_eq!(
            at(&named_one, &[0]).is_some(),
            read,
            "tied ends {short_by} short of a turn"
        );
        assert_eq!(
            refused(&named_one, about(0.01)).is_none(),
            read,
            "{short_by}"
        );
    }
    let open = wall(&arms, 1, Stored::Open);
    assert_eq!(at(&open, &[0]), None, "an open edge, however long");
    assert!(
        refused(&open, about(0.01)).is_some(),
        "an open edge's end is a corner"
    );
    assert_eq!(at(&wall(&arms, 1, Stored::Angle), &[1]), None, "not shared");
    let b = wall(&arms, 1, Stored::Angle);
    assert_eq!(
        closed_line_at(&unit_sphere(), &b, &[0, 1, 2], &[0], band()),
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

/// **Which side a tangent arc lies to is tier 3's, and is not decided
/// again**: two arcs bending onto the face are read only where tier 3 tied
/// each to the rim there, to the end on its own ray and on the face's side.
/// With no tie, with one that puts the arc across, or with one between the
/// arc and the rim's other end, the corner is refused at once, in cells of any
/// size. A tie stored arc first reads as one stored rim first, either side.
/// Arcs at a decided angle need none. Red if order two is asked with no tie,
/// a tie is taken whichever side or end it names, or, for a tie stored arc
/// first, its parting is not turned to the arc's ([`LensVertex::parting`]).
#[test]
fn a_tangent_arc_is_read_only_on_the_side_its_tie_puts_it() {
    let (tangent, [up, _], [_, down]) = (halves(0.75, 0.0), halves(0.0, 1.0), halves(0.0, -1.0));
    for stored in [Stored::Angle, Stored::Linear] {
        let at = if matches!(stored, Stored::Linear) {
            PI
        } else {
            0.0
        };
        for h in [0.1, 1e-3, 1e-6] {
            let cell = ((at - h, at + h), (-h, h));
            for ties in [
                Ties::Absent,
                Ties::Across,
                Ties::OtherEnd,
                Ties::AcrossArcFirst,
            ] {
                assert_eq!(
                    refused(&tied(&tangent, 1, stored, ties), cell),
                    Some(Unpresented::Structural(Stuck::at(vertex(1)))),
                    "ties {ties:?}, a cell of {h}, the rim {stored:?}"
                );
            }
            assert_eq!(
                refused(&tied(&tangent, 1, stored, Ties::KeptArcFirst), cell),
                None,
                "stored arc first, a cell of {h}, the rim {stored:?}"
            );
            let steep = [up.clone(), down.clone()];
            assert_eq!(
                refused(&tied(&steep, 1, stored, Ties::Absent), cell),
                None,
                "at an angle, a cell of {h}, the rim {stored:?}"
            );
        }
    }
}

/// **A corner no smaller cell reads is refused in a cell that holds more**
/// ([`unread_corners`]): beside a wall apart from the vertex, where the corner
/// that is read is left to a smaller cell. Red if a corner is typed read
/// wherever a closed rim is, whatever its arcs do.
#[test]
fn a_corner_no_cell_reads_is_refused_at_once() {
    let [after, before] = halves(0.75, 0.0);
    let [off, _] = halves(-0.75, 0.0);
    let apart = Arm {
        v: [iv0(0.5), iv0(0.0), iv0(0.0)],
        span: (-1.0, 1.0),
        ends: [3, 4],
    };
    let with = |first: &Arm, ties| {
        let arms = [first.clone(), before.clone(), apart.clone()];
        refused(&tied(&arms, 1, Stored::Angle, ties), about(0.6))
    };
    let stuck = Some(Unpresented::Structural(Stuck::at(vertex(1))));
    assert_eq!(with(&after, Ties::Kept), Some(Unpresented::Local(None)));
    assert_eq!(with(&off, Ties::Kept), stuck, "an arc across the rim");
    assert_eq!(with(&after, Ties::Absent), stuck, "no tie");
}

/// **A cell a turn wide or more is refused, however short the arcs**: no copy
/// of a short arc a turn on meets it, so the walk over the arcs does not
/// refuse it. Red if the rectangle's width is not asked.
#[test]
fn a_cell_past_a_turn_wide_is_refused_beside_short_arcs() {
    for reach in [0.01, 0.3] {
        let [mut after, mut before] = halves(0.75, 0.0);
        after.span = (0.0, reach);
        before.span = (-reach, 0.0);
        let b = wall(&[after, before], 1, Stored::Angle);
        assert_eq!(refused(&b, about(0.1)), None, "about the vertex");
        for wide in [TURN + 0.01, TURN + 0.5] {
            assert_eq!(
                refused(&b, ((-0.5 * wide, 0.5 * wide), (-0.1, 0.1))),
                Some(Unpresented::Local(None)),
                "arcs of {reach}, a cell {wide} wide"
            );
        }
    }
}

/// **An arc that comes back to the rim between it and a cell stopping short
/// of it is not passed over**: `v = ½·sin u` over `u` to 4, in a cell above
/// `v = 0.1`, whose rectangle is widened to the rim. Red if the arcs are asked
/// over the cell alone.
#[test]
fn an_arc_is_asked_in_the_strip_between_the_cell_and_the_rim() {
    let [_, before] = halves(0.75, 0.0);
    let after = Arm {
        v: [iv0(0.0), iv0(0.0), iv0(0.5)],
        span: (0.0, 4.0),
        ends: [1, 2],
    };
    let b = wall(&[after, before], 1, Stored::Angle);
    // Up to where the arc is still rising, and past where it has come down.
    assert_eq!(refused(&b, ((-0.1, 1.0), (0.1, 0.6))), None);
    let strip = ((3.0, 3.3), (0.1, 0.4));
    assert!(
        refused(&b, strip).is_some(),
        "the arc is in the strip alone"
    );
}

/// **A wall pinched at its rim is parted from the cap across it**, through to
/// the certificate, tier 3's crease between them. The cap is the plane `z = 0`
/// outside the rim, pinched too, by two lines leaving the vertex along the
/// rim's tangent: no reading takes it there, so the plane it lies on parts the
/// pair and the wall's reading is all that signs it. With an arc that falls
/// across the rim, or with no tie, the pair is not parted. Red if the corner
/// is not read, or read whatever its arcs do.
#[test]
fn a_wall_pinched_at_its_rim_is_parted_from_the_cap_across_it() {
    let crease = |b: Boundary| {
        b.with_tier_3_read().with_class(
            edge(10),
            crate::EdgeClass::Crease(geom_brep::Convexity::Concave),
        )
    };
    let x = Vec3::new(iv0(1.0), iv0(0.0), iv0(0.0));
    let mut cap = disk(1.0, x, false, geom_brep::FaceSense::ALONG);
    cap.edges[0].key = edge(10);
    cap.edges.push(segment(30, [1, 4], (1.0, 0.0), (1.0, 1.0)));
    cap.edges.push(segment(31, [5, 1], (1.0, -1.0), (1.0, 0.0)));
    cap.vertices = BTreeMap::from([(vertex(1), Point3::new(iv0(1.0), iv0(0.0), iv0(0.0)))]);
    let cap = crease(cap);
    let (plane, tube) = (floor(), cylinder());
    let near = Near {
        edges: vec![(0, 0)],
        vertices: vec![vertex(1)],
    };
    let parted = |arms: &[Arm], ties: Ties, h: f64| {
        let b = crease(tied(arms, 1, Stored::Angle, ties));
        let local = Local {
            edges: vec![0, 1, 2],
            vertices: vec![vertex(1)],
        };
        let piece = |face, surface, boundary, u| Piece {
            toward: None,
            face,
            surface,
            whole: false,
            boundary,
            u,
            v: (-h, h),
            local: &local,
            ball: Ball::holding(origin(), origin()),
        };
        let wall = piece(face(1), &tube, &b, (-h, h));
        let cap = piece(face(2), &plane, &cap, (1.0 - h, 1.0 + h));
        let got = certify_pair(&wall, &cap, &near, band());
        (matches!(got, Outcome::Certified { .. }), format!("{got:?}"))
    };
    let (onto, off) = (halves(0.75, 0.0), halves(-0.75, 0.0));
    let across = [off[0].clone(), onto[1].clone()];
    for h in [0.1, 1e-3, 1e-6] {
        let (read, got) = parted(&onto, Ties::Kept, h);
        assert!(read, "a cell of {h}: {got}");
        for (what, arms, ties) in [
            ("an arc across", &across, Ties::Kept),
            ("no tie", &onto, Ties::Absent),
        ] {
            let (read, got) = parted(arms, ties, h);
            assert!(!read, "{what}, a cell of {h}: {got}");
        }
    }
}

/// **Two such walls on one cylinder, on one side of the rim they share, are
/// a cusp**: folded back over each other, they meet all along it, and are
/// never parted.
#[test]
fn two_such_walls_folded_over_each_other_are_a_cusp() {
    let b = wall(&halves(0.75, 0.0), 1, Stored::Angle).with_tier_3_read();
    let mut twin = b.clone();
    twin.sense = geom_brep::FaceSense::AGAINST;
    for u in twin.edges.iter_mut().flat_map(|e| &mut e.uses) {
        u.plus = !u.plus;
    }
    let s = cylinder();
    let local = Local {
        edges: vec![0, 1, 2],
        vertices: vec![vertex(1)],
    };
    let near = Near {
        edges: vec![(0, 0)],
        vertices: vec![vertex(1)],
    };
    for h in [0.1, 1e-3, 1e-6] {
        let (u, v) = about(h);
        let [a, c] = [(&b, face(1)), (&twin, face(2))].map(|(boundary, face)| Piece {
            toward: None,
            face,
            surface: &s,
            whole: false,
            boundary,
            u,
            v,
            local: &local,
            ball: Ball::holding(origin(), origin()),
        });
        let got = certify_pair(&a, &c, &near, band());
        assert!(
            matches!(got, Outcome::Cusp { shared: SharedCell::Edge(e) } if e == edge(10)),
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
