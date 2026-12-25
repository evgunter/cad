//! **An edge that stops in a touch's arc, on curves of every closed kind**
//! ([`ray_pair`]): two pieces of one plane whose boundaries touch, one
//! stopping before the touch, at it or past it, asked as the witness search,
//! the reading of pieces, the overlap's closure and the vertex passes ask.
//! What the two share is the touch's to say, so no answer moves with where
//! the end is.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/topo/src/census.rs",
    "crates/topo/src/census/curved.rs",
    "crates/topo/src/touch_arc.rs",
    "crates/topo/src/validate.rs",
    "crates/geom-brep/src/curve_pair.rs",
    "crates/geom-brep/src/curve_pair/",
];

use super::*;

/// The vertex of the face `f` at `at`, to a hundredth of ε.
fn vertex_at(body: &Body<f64>, f: FaceKey, at: Point3<f64>) -> VertexKey {
    let eps = Tol::witness().eps();
    let here = |&v: &VertexKey| (point_of(body, v) - at).norm() < 1e-2 * eps;
    let mut found = face_vertices(body, f).into_iter().filter(here);
    found.next().expect("a vertex of the piece there")
}

fn point_of(body: &Body<f64>, v: VertexKey) -> Point3<f64> {
    *body.get_point(body.vertices[v].point).unwrap()
}

/// Whether passes 1, 2 and 2′ answer for the vertex `v`, on an edge or a
/// vertex of the other face, by `(fa, fb)`, a pair confirmed to touch, as
/// [`pass_answers`] says it.
pub(super) fn vertex_pass_answers(
    body: &Body<f64>,
    (fa, fb): (FaceKey, FaceKey),
    v: VertexKey,
    on: FaceContainment,
) -> Option<bool> {
    let geo = snapshot(body);
    let mut declared = Declared::index(&geo, &Default::default());
    declared.confirmed.extend([(fa, fb), (fb, fa)]);
    let at = (v, point_of(body, v));
    let mut errors = Vec::new();
    let _ = match on {
        FaceContainment::OnVertex(w) => {
            let other = (w, point_of(body, w));
            pair_vertex_vertex(body, &geo, &declared, band(), at, other, &mut errors)
        }
        FaceContainment::OnEdge(e) => match geo.line_edge(e) {
            Some(line) => pair_vertex_edge(body, &geo, &declared, band(), at, line, &mut errors),
            None => {
                let (s, t) = body.edge_vertices(e).unwrap();
                let ends = [s, t].map(|v| (v, point_of(body, v)));
                let sides = crate::readback::edge_sides(body, e).unwrap().faces();
                let edge = (e, ends, sides);
                pair_vertex_curved_edge(body, &declared, &geo, band(), at, edge, &mut errors)
            }
        },
        FaceContainment::In | FaceContainment::Out => unreachable!("on an edge or a vertex"),
    };
    match errors[..] {
        [] => Some(true),
        [ValidationError::UnrecordedContact { .. }] => Some(false),
        _ => None,
    }
}

/// A curve through the touch `c + v`, along `±u` there.
#[derive(Clone, Copy, Debug)]
enum Kind {
    /// A straight edge.
    Line,
    /// A circle of this radius.
    Circle(f64),
    /// An ellipse of these semi-axes along `u` and `v`.
    Ellipse(f64, f64),
}

/// A piece bounded by a [`Kind`], its material below the touch or above it.
#[derive(Clone, Copy, Debug)]
struct Side {
    kind: Kind,
    below: bool,
}

impl Side {
    /// How fast it bends up, along the plane's `v`.
    fn bend(self) -> f64 {
        let bend = match self.kind {
            Kind::Line => 0.0,
            Kind::Circle(r) => 1.0 / r,
            Kind::Ellipse(a, b) => b / a.powi(2),
        };
        if self.below { -bend } else { bend }
    }

    /// Its conic, with the parameter of the touch and the length along `u`
    /// that a radian is worth there, less than none where it runs back.
    fn conic(self) -> (Curve3<f64>, f64, f64) {
        let (c, n, u, v) = frame();
        let (a, b) = match self.kind {
            Kind::Line => unreachable!("a line is no conic"),
            Kind::Circle(r) => (r, r),
            Kind::Ellipse(a, b) => (a, b),
        };
        let size = geom_core::Size::fixture;
        // The major axis first, the touch at a quarter turn or none.
        let up = if self.below { 1.0 } else { -1.0 };
        let center = c + v * (1.0 - up * b);
        if a >= b {
            let curve = if a == b {
                Curve3::circle(center, n, size(a), u)
            } else {
                Curve3::ellipse(center, n, size(a), size(b), u).unwrap()
            };
            (curve, up * 0.5 * PI, -up * a)
        } else {
            let curve = Curve3::ellipse(center, n, size(b), size(a), v).unwrap();
            let at = if self.below { 0.0 } else { PI };
            (curve, at, -up * a)
        }
    }

    /// The piece whose boundary runs by the touch from `from` to `to`, the
    /// lengths along `u` from it that the two ends stand at. `None` for an end
    /// is far out.
    fn add(self, body: &mut Body<f64>, (from, to): (Option<f64>, Option<f64>)) -> FaceKey {
        let (c, n, u, v) = frame();
        let size = geom_core::Size::fixture;
        if let Kind::Line = self.kind {
            // The chord of half a disc.
            let (from, to) = (from.unwrap_or(-1.0), to.unwrap_or(1.0));
            let r = 0.5 * (to - from);
            let center = c + v + u * (0.5 * (from + to));
            let circle = Curve3::circle(center, n, size(r), u);
            let span = if self.below {
                (PI, 2.0 * PI)
            } else {
                (0.0, PI)
            };
            return add_piece_on(body, circle, None, span);
        }
        let (curve, touch, rate) = self.conic();
        let at = |x: f64| touch + (x / rate.abs()).asin() * rate.signum();
        let ends = [
            from.map_or(touch - 1.2 * rate.signum(), at),
            to.map_or(touch + 1.2 * rate.signum(), at),
        ];
        add_piece_on(
            body,
            curve,
            None,
            (ends[0].min(ends[1]), ends[0].max(ends[1])),
        )
    }

    /// The edge of its piece `f` that runs by the touch.
    fn edge(self, body: &Body<f64>, f: FaceKey) -> EdgeKey {
        match self.kind {
            Kind::Line => chord_of(body, f),
            Kind::Circle(_) | Kind::Ellipse(..) => arc_of(body, f),
        }
    }

    /// Its boundary's point `x` along `u` from the touch.
    fn point(self, x: f64) -> Point3<f64> {
        let (c, _, u, v) = frame();
        match self.kind {
            Kind::Line => c + v + u * x,
            Kind::Circle(_) | Kind::Ellipse(..) => {
                let (curve, touch, rate) = self.conic();
                curve.eval(touch + (x / rate.abs()).asin() * rate.signum())
            }
        }
    }
}

/// Where `second`'s end is, and what is cut there.
#[derive(Clone, Copy, Debug)]
struct End {
    /// How far along `u` from the touch.
    at: f64,
    /// Whether the second runs on from it along `u`, or up to it.
    ahead: bool,
    /// The first's end there too, `ahead` as the second's; `None` where the
    /// first runs on by it.
    first: Option<bool>,
}

/// **What each reader says that two pieces share at an end** of the second:
/// the faces' search, the reading of pieces, the overlap's closure and the
/// vertex's pass, for the pair in either order; `None` where it is unread.
fn answers(first: Side, second: Side, end: End) -> [[Option<bool>; 4]; 2] {
    let part = |ahead: bool| {
        let at = Some(end.at);
        if ahead { (at, None) } else { (None, at) }
    };
    let mut body = Body::<f64>::new();
    let fa = first.add(&mut body, end.first.map_or((None, None), part));
    let fb = second.add(&mut body, part(end.ahead));
    let geo = snapshot(&body);
    let vertex = vertex_at(&body, fb, second.point(end.at));
    let on = match end.first {
        None => FaceContainment::OnEdge(first.edge(&body, fa)),
        Some(_) => FaceContainment::OnVertex(vertex_at(&body, fa, first.point(end.at))),
    };
    let cells = (EntityId::Vertex(vertex), EntityId::Face(fa));
    let spot = Spot::Corner(point_of(&body, vertex));
    [(fa, fb), (fb, fa)].map(|(x, y)| {
        [
            face_interiors_meet(&body, &geo, x, y, Facing::Same, band()).ok(),
            arc_interiors_meet(&body, &geo, x, y, Facing::Same, band()).ok(),
            in_overlap_closure(&body, &geo, (x, y), cells, spot, band(), &mut Vec::new()),
            vertex_pass_answers(&body, (x, y), vertex, on),
        ]
    })
}

/// Whether two pieces share material by an end of the second: both lie on one
/// side of the touch, and leave the end the same way.
fn share(first: Side, second: Side, end: End) -> bool {
    first.below == second.below && end.first.is_none_or(|ahead| ahead == end.ahead)
}

/// **Every reader answers as the touch does** at `x` along `u` from it, the
/// second's end run on from either way and the first's as `cuts` say
/// ([`End::first`], [`answers`]).
///
/// The two that search the faces meet the two edges over their spans, and
/// that refuses where one is an ellipse's and the other ends in the arc of
/// their kiss: they may leave it unread, and never read it wrong
/// (`work/cpair/an-ellipse-that-stops-in-a-kisss-arc-refuses-on-its-stretch.md`).
fn holds(first: Side, second: Side, x: f64, cuts: &[Option<bool>]) {
    let ellipse = |side: Side| matches!(side.kind, Kind::Ellipse(..));
    let open = (ellipse(first) || ellipse(second)) && first.below != second.below;
    for ahead in [true, false] {
        for &cut in cuts {
            let end = End {
                at: x,
                ahead,
                first: cut,
            };
            let want = Some(share(first, second, end));
            for [faces, pieces, closure, pass] in answers(first, second, end) {
                let what = format!("{first:?}, {second:?}, {end:?}");
                for searched in [faces, pieces] {
                    let unread = open && searched.is_none();
                    assert!(unread || searched == want, "{what}: {searched:?}");
                }
                assert_eq!(closure, want, "{what}: the closure");
                assert_eq!(pass, want, "{what}: the pass");
            }
        }
    }
}

/// How far along `u` from the touch the two stand `gap` ε apart.
fn off(first: Side, second: Side, gap: f64) -> f64 {
    let eps = Tol::witness().eps();
    (2.0 * gap * eps / (first.bend() - second.bend()).abs()).sqrt()
}

/// The unit arc, with a small one that kisses it from outside and one that
/// lies inside it, and how far off the touch each stands `0.9ε` from it.
fn small_by_unit() -> [(Side, Side, f64); 2] {
    let side = |r, below| Side {
        kind: Kind::Circle(r),
        below,
    };
    [false, true].map(|below| {
        let (unit, small) = (side(1.0, true), side(0.4, below));
        (unit, small, off(unit, small, 0.9))
    })
}

/// **An edge that stops in a touch's arc answers as the touch does**: a small
/// arc against a unit one, kissing it or inside it, stopping `0.9ε` short of
/// the touch, at it, or as far past it.
///
/// Red where the vertex is read by its tangents: the kiss whose arc runs
/// back through the touch reads shared.
#[test]
fn an_edge_that_stops_in_a_touchs_arc_answers_as_the_touch() {
    for (unit, small, arc) in small_by_unit() {
        for x in [-arc, 0.0, arc] {
            holds(unit, small, x, &[None]);
        }
    }
}

/// **Two edges that both stop in a touch's arc answer as the touch does**:
/// [`an_edge_that_stops_in_a_touchs_arc_answers_as_the_touch`]'s pairs, the
/// unit arc cut there too, a vertex on a vertex.
#[test]
fn two_edges_that_stop_in_a_touchs_arc_answer_as_the_touch() {
    for (unit, small, arc) in small_by_unit() {
        // A kiss either side of the touch; the wide row has the rest.
        let ends = if small.below {
            &[arc][..]
        } else {
            &[-arc, arc]
        };
        for &x in ends {
            holds(unit, small, x, &[Some(true), Some(false)]);
        }
    }
}

/// **A middle in a touch's arc answers as the touch does where the other edge
/// is split in the arc too**: the unit arc in two, split `split` arcs off the
/// touch, and a small arc that kisses it or lies inside it, its own middle
/// `middle` arcs off. The middle is a point of both edges and no end of
/// either, and the meeting of the two is one at the split. Red where it is read
/// by its tangents, as it is where the edges' own meetings are asked for the
/// touch.
#[test]
fn a_middle_beside_a_split_in_the_arc_answers_as_the_touch() {
    let (c, n, u, v) = frame();
    let (r, size) = (0.4, geom_core::Size::fixture);
    for (up, touch, bend, share) in [
        (1.0 + r, 1.5 * PI, 1.0 / r + 1.0, false),
        (1.0 - r, 0.5 * PI, 1.0 / r - 1.0, true),
    ] {
        let arc = (2.0 * 0.9 * Tol::witness().eps() / bend).sqrt();
        for split in [0.5, 0.9, -0.2, -0.9] {
            for middle in [0.3, 0.6, -0.4, 0.0] {
                let unit = Curve3::circle(c, n, size(1.0), u);
                let at = 0.5 * PI - split * arc;
                let mut body = Body::<f64>::new();
                let fa = add_two_arcs(
                    &mut body,
                    [(unit.clone(), (0.3, at)), (unit, (at, PI - 0.3))],
                );
                // The way along `u` that the small one's angle rises.
                let mid = touch + (touch.sin() * -middle * arc) / r;
                let fb = add_piece(&mut body, c + v * up, r, (mid - 1.2, mid + 1.2));
                let geo = snapshot(&body);
                let probe = FaceContainment::OnEdge(arc_of(&body, fb));
                let q = Curve3::circle(c + v * up, n, size(r), u).eval(mid);
                let mut read = Vec::new();
                let on = (fb, probe);
                let said = meets_at(&body, &geo, on, (fa, Facing::Same), q, band(), &mut read);
                let what = format!("inside {share}, split {split}, middle {middle}");
                assert_eq!(said, Ok(share), "{what}: {read:?}");
            }
        }
    }
}

/// **[`an_edge_that_stops_in_a_touchs_arc_answers_as_the_touch`] on every
/// pair of closed kinds**, a line, a circle and an ellipse touching at either
/// vertex, from near the size of the other to a twentieth of it, `0.9ε` apart
/// at the end or at the touch itself.
#[test]
fn an_end_in_an_arc_answers_as_the_touch_on_every_closed_kind() {
    let kinds = [
        Kind::Line,
        Kind::Circle(1.0),
        Kind::Circle(0.05),
        Kind::Ellipse(1.3, 0.6),
        Kind::Ellipse(0.2, 0.7),
    ];
    for (i, &a) in kinds.iter().enumerate() {
        for (j, &b) in kinds.iter().enumerate() {
            for below in [false, true] {
                let first = Side {
                    kind: a,
                    below: true,
                };
                let second = Side { kind: b, below };
                if i == j && (below || matches!(a, Kind::Line)) {
                    continue; // one curve
                }
                let arc = off(first, second, 0.9);
                for x in [-arc, 0.0, arc] {
                    holds(first, second, x, &[None, Some(true), Some(false)]);
                }
            }
        }
    }
}

/// **Two that overlap in a crescent share it at the touch itself**: the
/// inside of the unit circle and the outside of one within it that touches
/// it. Their tangents are one line there, with a face on either side, and
/// only the touch says that the second's edge runs in the first. Red where
/// the point of an edge is read by its tangents.
#[test]
fn a_crescent_is_shared_at_its_touch() {
    let unit = Side {
        kind: Kind::Circle(1.0),
        below: true,
    };
    for below in [true, false] {
        let small = Side {
            kind: Kind::Circle(0.4),
            below,
        };
        let mut body = Body::<f64>::new();
        let [fa, fb] = [unit, small].map(|side| side.add(&mut body, (None, None)));
        let geo = snapshot(&body);
        let axis = crate::face_normal::face_outward_normal(&body, fa)
            .unwrap()
            .vec();
        let pair = [(fa, unit), (fb, small)]
            .map(|(f, side)| (f, FaceContainment::OnEdge(side.edge(&body, f))));
        let arc = off(unit, small, 0.9);
        for x in [-arc, 0.0, arc] {
            // The second read about its normal reversed is what lies past
            // its edge.
            let at = (unit.point(x), Angles::Asked);
            let read = cones_meet(
                &body,
                &geo,
                pair,
                at,
                axis,
                Facing::Opposite,
                band(),
                &mut Vec::new(),
            );
            assert_eq!(read, Ok(true), "{small:?}, {x:e}");
        }
    }
}

/// The face bounded by two arcs of circles about the plane's normal or against
/// it, the second from where the first stops, and by the chord back, its
/// material to their left. Made as [`add_piece`] makes its own.
pub(super) fn add_two_arcs(body: &mut Body<f64>, arcs: [(Curve3<f64>, (f64, f64)); 2]) -> FaceKey {
    let (origin, n, u, _) = frame();
    let tol = Tol::witness();
    let [from, joint] = [arcs[0].1.0, arcs[0].1.1].map(|t| arcs[0].0.eval(t));
    let to = arcs[1].0.eval(arcs[1].1.1);
    let seed = body.mvfs(from, geom_brep::FaceSense::ALONG).unwrap();
    let plane = body.add_surface(Surface::Plane {
        frame: geom::Frame::new(origin, n, u),
    });
    let [first, second] = arcs.map(|(carrier, (param_start, param_end))| EdgeCurveSpec {
        description: EdgeDescriptionSpec::Chart {
            surface: plane,
            image: None,
            wrap: false,
            declared: None,
        },
        carrier,
        param_start,
        param_end,
    });
    let site = MevSite::Lone {
        r#loop: seed.r#loop,
    };
    let first = body.mev(site, joint, first, tol).expect("the first arc");
    let site = MevSite::Fan {
        he1: first.he_minus,
        he2: first.he_minus,
    };
    let second = body.mev(site, to, second, tol).expect("the second arc");
    let site = MefSite::Chords {
        he1: second.he_minus,
        he2: first.he_plus,
    };
    let on = FaceSurface::Shared {
        key: plane,
        sense: geom_brep::FaceSense::AGAINST,
    };
    let chord = EdgeCurveSpec::line_between(to, from);
    body.mef(site, chord, on, tol).expect("the chord").face
}

/// The face between the unit circle and the one of radius `r` inside it that
/// touches it, from the touch along `u` to a chord: its corner at the touch
/// is a horn, whose two bounds leave along one tangent.
fn add_horn(body: &mut Body<f64>, r: f64) -> FaceKey {
    let (c, n, u, v) = frame();
    let size = geom_core::Size::fixture;
    let outer = Curve3::circle(c, n, size(1.0), u);
    // The inner arc runs from the touch, so about the plane's other normal.
    let inner = Curve3::circle(c + v * (1.0 - r), -n, size(r), u);
    let outer = (outer, (0.35_f64.acos(), 0.5 * PI));
    add_two_arcs(body, [outer, (inner, (-0.5 * PI, -(0.35 / r).acos()))])
}

/// **A horn at a touch holds what runs between its bounds and nothing else**
/// ([`add_horn`]): the unit piece shares it, the small one inside it abuts it,
/// one between the two circles shares it, and one that kisses the unit circle
/// from outside does not reach it. Red where the horn's own turn is read by
/// its tangents, which is none.
#[test]
fn a_horn_at_a_touch_is_read_between_its_bounds() {
    let side = |r, below| Side {
        kind: Kind::Circle(r),
        below,
    };
    for (other, share) in [
        (side(1.0, true), true),
        (side(0.7, true), true),
        (side(0.4, true), false),
        (side(0.4, false), false),
    ] {
        for cut in [None, Some(true), Some(false)] {
            let mut body = Body::<f64>::new();
            let horn = add_horn(&mut body, 0.4);
            let ends = cut.map_or((None, None), |ahead| {
                if ahead {
                    (Some(0.0), None)
                } else {
                    (None, Some(0.0))
                }
            });
            let face = other.add(&mut body, ends);
            let geo = snapshot(&body);
            let touch = side(1.0, true).point(0.0);
            let tip = FaceContainment::OnVertex(vertex_at(&body, horn, touch));
            let on = match cut {
                None => FaceContainment::OnEdge(other.edge(&body, face)),
                Some(_) => FaceContainment::OnVertex(vertex_at(&body, face, touch)),
            };
            let share = share && cut != Some(false);
            for pair in [[(horn, tip), (face, on)], [(face, on), (horn, tip)]] {
                let axis = crate::face_normal::face_outward_normal(&body, pair[0].0)
                    .unwrap()
                    .vec();
                let (at, mut errors) = ((touch, Angles::Asked), Vec::new());
                let read = cones_meet(
                    &body,
                    &geo,
                    pair,
                    at,
                    axis,
                    Facing::Same,
                    band(),
                    &mut errors,
                );
                assert_eq!(read, Ok(share), "{other:?}, {cut:?}: {errors:?}");
            }
        }
    }
}

/// **A touched bound answers for a ray whatever the other bound reads**: a
/// face above a line that touches both of its arcs, `0.9ε` over it at their
/// joint. Both run lowest to one side of the joint, the wider arc less far, so
/// that the corner turns a hair over a half, and the line against the bound
/// that it does not follow reads inside. The line's own side is under both.
/// Red where that other bound is asked.
#[test]
fn a_joint_of_two_arcs_that_a_line_touches_is_read_by_the_bound_it_follows() {
    let (c, n, u, v) = frame();
    let gap = 0.9 * Tol::witness().eps();
    let line = Side {
        kind: Kind::Line,
        below: true,
    };
    // The circle of radius `r` standing on the line, and the angle at which it
    // is `gap` over it, short of its lowest.
    let circle = |r: f64| {
        let turn = 2.0 * (0.5 * gap / r).sqrt().asin();
        let center = c + v * (1.0 + r) + u * (r * turn.sin());
        let curve = Curve3::circle(center, n, geom_core::Size::fixture(r), u);
        (curve, 1.5 * PI - turn)
    };
    let ((wide, a), (small, b)) = (circle(0.8), circle(0.4));
    let mut body = Body::<f64>::new();
    let fa = line.add(&mut body, (None, None));
    let fb = add_two_arcs(&mut body, [(wide, (a - 0.5, a)), (small, (b, b + 0.8))]);
    let q = c + v * (1.0 + gap);
    let joint = vertex_at(&body, fb, q);
    let geo = snapshot(&body);
    let cells = (EntityId::Vertex(joint), EntityId::Face(fa));
    for pair in [(fa, fb), (fb, fa)] {
        let (spot, mut errors) = (Spot::Corner(q), Vec::new());
        let read = in_overlap_closure(&body, &geo, pair, cells, spot, band(), &mut errors);
        assert_eq!(read, Some(false), "{errors:?}");
        let on = FaceContainment::OnEdge(line.edge(&body, fa));
        assert_eq!(vertex_pass_answers(&body, pair, joint, on), Some(false));
    }
}

/// **A thin corner is not read by its middle beside a touch**: a small circle,
/// and a long flat ellipse that kisses it and stops in their arc, so that the
/// ellipse's chord leaves its end hardly more steeply than the circle turns
/// over the arc. The chord and the arc both pass the circle by, and the line
/// between them points into it. Red where that middle is asked.
#[test]
fn a_thin_corner_by_a_touch_is_not_read_by_its_middle() {
    let eps = Tol::witness().eps();
    let small = Side {
        kind: Kind::Circle(1182.0 * eps),
        below: true,
    };
    let flat = Side {
        kind: Kind::Ellipse(1e5 * eps, 1e4 * eps),
        below: false,
    };
    for (at, ahead) in [(45.4 * eps, false), (-45.4 * eps, true)] {
        let end = End {
            at,
            ahead,
            first: None,
        };
        for [.., closure, pass] in answers(small, flat, end) {
            assert_eq!([closure, pass], [Some(false); 2], "{end:?}");
        }
    }
}

/// **A line contact is held where its line runs into both faces, wherever in
/// a touch's arc the face's edge stops**: a cylinder's wall resting on the
/// plane along the line through the touch, and a flat piece whose arc touches
/// that line, on either side of it, stopping in the arc. The line enters the
/// piece nowhere. Red where the corner reads the line by its tangents: the arc
/// that runs back through the touch reads it inside.
#[test]
fn a_line_contact_enters_no_arc_that_touches_its_line() {
    use crate::test_support_fixtures::{CylFrame, cyl_wall_sheet, set_sheet_sense};
    let (c, n, u, v) = frame();
    let line = Side {
        kind: Kind::Line,
        below: true,
    };
    for below in [true, false] {
        let small = Side {
            kind: Kind::Circle(0.4),
            below,
        };
        let arc = off(line, small, 0.9);
        for x in [-arc, 0.0, arc] {
            for ends in [(Some(x), None), (None, Some(x))] {
                let mut body = Body::<f64>::new();
                let wall = CylFrame {
                    origin: c + v - n * 0.5,
                    axis: u,
                    radius: 0.5,
                    u_ref: n,
                };
                let wall =
                    cyl_wall_sheet(&mut body, wall, (-0.7, 0.7), (-1.0, 1.0), Tol::witness());
                set_sheet_sense(&mut body, wall, geom_brep::FaceSense::ALONG, Tol::witness());
                let piece = small.add(&mut body, ends);
                let geo = snapshot(&body);
                assert!(
                    matches!(
                        pair_contact(&body, &geo, wall, piece, band()),
                        Some(PairContact::Line(_))
                    ),
                    "the wall rests along a line"
                );
                let q = small.point(x);
                let end = EntityId::Vertex(vertex_at(&body, piece, q));
                for pair in [(wall, piece), (piece, wall)] {
                    let (cells, mut errors) = ((end, EntityId::Face(wall)), Vec::new());
                    let spot = Spot::Corner(q);
                    let read =
                        in_overlap_closure(&body, &geo, pair, cells, spot, band(), &mut errors);
                    assert_eq!(read, Some(false), "{small:?}, {x:e}, {ends:?}: {errors:?}");
                }
            }
        }
    }
}

/// **Two carriers in the band's gap of each other leave a corner on them
/// unread**: two unit circles `5ε` apart along `u`, whose arcs lie within the
/// zero of each other about the vertex they leave together. No reading says
/// whether they run together, touch or cross. The one piece lies in the
/// other but for that, so whether it reaches what is past the other is open.
/// Red where a pair that is not read is read by its tangents.
#[test]
fn a_corner_on_two_carriers_in_the_gap_is_unread() {
    let eps = Tol::witness().eps();
    let (c, _, u, _) = frame();
    let start = 0.5 * PI - 0.15;
    let foot = (start.cos() + 5.0 * eps).acos();
    let mut body = Body::<f64>::new();
    let fa = add_piece(&mut body, c, 1.0, (foot, 1.9));
    let fb = add_piece(&mut body, c + u * (5.0 * eps), 1.0, (start, 2.6));
    let geo = snapshot(&body);
    let axis = crate::face_normal::face_outward_normal(&body, fa)
        .unwrap()
        .vec();
    let starts = [fa, fb].map(|f| body.edge_vertices(arc_of(&body, f)).unwrap().0);
    let q = point_of(&body, starts[1]);
    let pair = [(fa, starts[0]), (fb, starts[1])].map(|(f, v)| (f, FaceContainment::OnVertex(v)));
    // The second read about its normal reversed is what lies past it.
    let at = (q, Angles::Asked);
    let read = cones_meet(
        &body,
        &geo,
        pair,
        at,
        axis,
        Facing::Opposite,
        band(),
        &mut Vec::new(),
    );
    assert_eq!(read, Err(ConesUnread::Undecided));
    // Asked of the second itself, the first's chord is inside it, whatever
    // the two arcs do.
    let read = cones_meet(
        &body,
        &geo,
        pair,
        at,
        axis,
        Facing::Same,
        band(),
        &mut Vec::new(),
    );
    assert_eq!(read, Ok(true), "one in the other");
    // One that leaves the other way asks nothing of the two carriers.
    let fc = add_piece(&mut body, c + u * (5.0 * eps), 1.0, (0.6, start));
    let geo = snapshot(&body);
    let (_, stop) = body.edge_vertices(arc_of(&body, fc)).unwrap();
    let pair = [pair[0], (fc, FaceContainment::OnVertex(stop))];
    let read = cones_meet(
        &body,
        &geo,
        pair,
        at,
        axis,
        Facing::Same,
        band(),
        &mut Vec::new(),
    );
    assert_eq!(read, Ok(false), "back to back");
}

/// **A spline that touches a curve says nothing at an end in their arc, and
/// its tangents where the two are proved at an angle**: the walk reads no
/// touch, so the end is left open, both ways round. Red where a meeting at an
/// end is passed over as one that says nothing of a touch.
#[test]
fn a_spline_by_a_touch_is_unread_at_an_end_in_its_arc() {
    let (c, n, u, v) = frame();
    let top = c + v;
    let knots = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2);
    let points = [(-1.0, 1.0), (0.0, -1.0), (1.0, 1.0)].map(|(x, y)| top + u * x + v * y);
    let net = geom::NurbsCurve3::new(knots.unwrap(), points.to_vec(), vec![1.0; 3]).unwrap();
    let spline = touch_arc::Course {
        curve: Curve3::Nurbs(std::sync::Arc::new(net)),
        span: (0.0, 1.0),
        at: 0.5,
    };
    let circle = Curve3::circle(c, n, geom_core::Size::fixture(1.0), u);
    // The parabola `y = x²` over the circle: they part as `3x²/2`.
    let arc = (2.0 * 0.9 * Tol::witness().eps() / 3.0).sqrt();
    for x in [-arc, 0.0, arc] {
        for span in [(0.5 * PI - x, PI), (0.3, 0.5 * PI - x)] {
            let ended = touch_arc::Course {
                curve: circle.clone(),
                span,
                at: 0.5 * PI - x,
            };
            let by = touch_arc::Course {
                curve: spline.curve.clone(),
                span: spline.span,
                at: 0.5 + 0.5 * x,
            };
            for (a, b) in [(&ended, &by), (&by, &ended)] {
                let said = touch_arc::about(a, b, band());
                assert!(
                    matches!(said, touch_arc::About::Undecided),
                    "{x:e}, {span:?}: {said:?}"
                );
            }
        }
    }
    // A line through the crossing at `x = 1/2`.
    let line = touch_arc::Course {
        curve: Curve3::line(top + v * 0.25, geom_core::UnitVec3::squared(u)),
        span: (-1.0, 0.5),
        at: 0.5,
    };
    let by = touch_arc::Course {
        curve: spline.curve.clone(),
        span: spline.span,
        at: 0.75,
    };
    let said = touch_arc::about(&line, &by, band());
    assert!(matches!(said, touch_arc::About::Tangents), "{said:?}");
}
