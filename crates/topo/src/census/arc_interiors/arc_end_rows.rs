//! **An edge that stops in a touch's arc, on curves of every closed kind**
//! ([`RayReader::of`]): two pieces of one plane whose boundaries touch, one
//! stopping before the touch, at it or past it, asked as the witness search,
//! the reading of pieces, the overlap's closure and the vertex passes ask.
//! What the two share is the touch's to say, so no answer moves with where
//! the end is.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/topo/src/census.rs",
    "crates/topo/src/census/curved.rs",
    "crates/topo/src/ray_order.rs",
    "crates/topo/src/touch_arc.rs",
    "crates/topo/src/validate.rs",
    "crates/geom-brep/src/curve_pair.rs",
    "crates/geom-brep/src/curve_pair/",
];

use geom::Conic as _;

use geom_brep::curve_face::{OneCurve, WithEdge};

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
    let mut errors = PairFindings::stand_in();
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
    match errors.found()[..] {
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
            in_overlap_closure(
                &body,
                &geo,
                (x, y),
                cells,
                spot,
                band(),
                &mut PairFindings::stand_in(),
            ),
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
                let mut read = PairFindings::stand_in();
                let on = (fb, probe);
                let said = meets_at(&body, &geo, on, (fa, Facing::Same), q, band(), &mut read);
                let what = format!("inside {share}, split {split}, middle {middle}");
                let said = said.map(|met| met.is_some());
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
                &mut PairFindings::stand_in(),
            );
            assert_eq!(read, Ok(true), "{small:?}, {x:e}");
        }
    }
}

/// The face bounded by two arcs of circles about the plane's normal or against
/// it, the second from where the first stops, and by the chord back, its
/// material to their left. Made as [`add_piece`] makes its own.
pub(super) fn add_two_arcs(body: &mut Body<f64>, arcs: [(Curve3<f64>, (f64, f64)); 2]) -> FaceKey {
    jointed(body, arcs).0
}

/// [`add_two_arcs`] at any scalar, with the vertex between the two.
fn jointed<T: geom_brep::ScalarLanes + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    arcs: [(Curve3<T>, (T, T)); 2],
) -> (FaceKey, VertexKey) {
    let (origin, n, u, _) = frame();
    let f = T::from_f64;
    let [n, u] = [n, u].map(|w| Vec3::new(f(w.x), f(w.y), f(w.z)));
    let origin = Point3::new(f(origin.x), f(origin.y), f(origin.z));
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
        carrier: geom_brep::StatedCurve::new(carrier),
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
    let face = body.mef(site, chord, on, tol).expect("the chord").face;
    (face, first.vertex)
}

/// A block with two half discs of radius `r` standing up from it, which touch
/// at the frame's centre halfway along the arc of each: its one face, of which
/// two edges hold that point, or the right one alone, the left a `gap` off it.
fn add_kissing(body: &mut Body<f64>, r: f64, gap: f64) -> FaceKey {
    let (c, n, u, v) = frame();
    let tol = Tol::witness();
    let at = |x: f64, y: f64| {
        let gap = if x < 0.0 { gap } else { 0.0 };
        c + u * (x * r - gap) + v * (y * r)
    };
    let half = 0.5 * PI;
    // From the right one's top down its arc, and up the left one's.
    let arc = |x: f64, about: Vec3<f64>, (from, to): (f64, f64)| {
        let circle = Curve3::circle(at(x, 0.0), about, geom_core::Size::fixture(r), u);
        (circle, from, to)
    };
    let right = arc(1.0, n, (half, 3.0 * half));
    let left = arc(-1.0, n, (-half, half));
    // Each corner from there round, with the arc that comes to it.
    let round = [
        (at(-1.0, -1.0), None),
        (at(-1.0, 1.0), Some(left)),
        (at(-2.0, 1.0), None),
        (at(-2.0, -2.0), None),
        (at(2.0, -2.0), None),
        (at(2.0, 1.0), None),
    ];
    let start = at(1.0, 1.0);
    let seed = body.mvfs(start, geom_brep::FaceSense::ALONG).unwrap();
    let plane = body.add_surface(Surface::Plane {
        frame: geom::Frame::new(c, n, u),
    });
    let curve = |(circle, param_start, param_end)| EdgeCurveSpec {
        description: EdgeDescriptionSpec::Chart {
            surface: plane,
            image: None,
            wrap: false,
            declared: None,
        },
        carrier: geom_brep::StatedCurve::new(circle),
        param_start,
        param_end,
    };
    let site = MevSite::Lone {
        r#loop: seed.r#loop,
    };
    let first = body.mev(site, at(1.0, -1.0), curve(right), tol).unwrap();
    let (mut last, mut from) = (first.he_minus, at(1.0, -1.0));
    for (to, bent) in round {
        let spec = bent.map_or_else(|| EdgeCurveSpec::line_between(from, to), curve);
        let site = MevSite::Fan {
            he1: last,
            he2: last,
        };
        last = body.mev(site, to, spec, tol).unwrap().he_minus;
        from = to;
    }
    let site = MefSite::Chords {
        he1: last,
        he2: first.he_plus,
    };
    let on = FaceSurface::Shared {
        key: plane,
        sense: geom_brep::FaceSense::AGAINST,
    };
    let close = EdgeCurveSpec::line_between(from, start);
    body.mef(site, close, on, tol).unwrap().face
}

/// **A curved edge that may hold the point leaves the cone unread.** The right
/// disc's arc of [`add_kissing`] holds the point, and the left one stands off it
/// by half the zero, in the band and past it: two edges bound the face there, or
/// it is not said, or one does. Red where an edge in band is taken as off it.
#[test]
fn a_curved_edge_in_band_of_the_point_leaves_the_cone_unread() {
    let (c, _, u, _) = frame();
    let zero = band().zero();
    for (off, bounds) in [(0.5, Some(2)), (3.0, None), (1e3, Some(1))] {
        let mut body = Body::<f64>::new();
        let block = add_kissing(&mut body, 1.0, off * zero);
        let geo = snapshot(&body);
        let right = body.proven_face(block).edge_set().into_iter().find(|&e| {
            let circle = body
                .proven_edge(e)
                .certified()
                .unwrap()
                .carrier()
                .as_circle();
            circle.is_some_and(|circle| (circle.center() - c).dot(u) > 0.0)
        });
        let at = FaceContainment::OnEdge(right.expect("the right arc"));
        let read = match face_cone(&body, &geo, block, at, c, band()) {
            Ok(Cone::Sectors { from, to }) => {
                assert_eq!(from.len(), to.len());
                Some(from.len())
            }
            Ok(Cone::Full) => Some(0),
            Err(Unread::Escalated(_)) => None,
            Err(Unread::Unbuilt) => panic!("{off} zeros off: refused, and in no band"),
        };
        assert_eq!(read, bounds, "{off} zeros off");
    }
}

/// **A meeting says how its own two edges run by the point, and not how a
/// third does.** The face of [`add_kissing`] holds the point in two edges that
/// touch, and a coin inside one of its half discs touches both there. Placed
/// on either edge, whether or not the two asked are said to cross, the
/// materials share what the coin holds; and a touch with either is answered by
/// both edges. Red where the angles are taken as decided for all, and where a
/// touch is read by the edge that meets alone: against the far disc's, the
/// coin is then outside.
#[test]
fn a_third_edge_at_a_meeting_is_asked_how_it_runs() {
    let (c, _, u, _) = frame();
    for side in [1.0, -1.0] {
        let mut body = Body::<f64>::new();
        let block = add_kissing(&mut body, 1.0, 0.0);
        let facing = if side > 0.0 { PI } else { 0.0 };
        let coin = add_piece(
            &mut body,
            c + u * (0.3 * side),
            0.3,
            (facing - 1.0, facing + 1.0),
        );
        let geo = snapshot(&body);
        let axis = crate::face_normal::face_outward_normal(&body, block)
            .unwrap()
            .vec();
        let rim = arc_of(&body, coin);
        let arcs = body.proven_face(block).edge_set().into_iter().filter(|&e| {
            body.proven_edge(e)
                .certified()
                .unwrap()
                .carrier()
                .is_curved()
        });
        let arcs: Vec<_> = arcs.collect();
        assert_eq!(arcs.len(), 2);
        for arc in arcs {
            let on = |f, e| (f, FaceContainment::OnEdge(e));
            let pair = [on(block, arc), on(coin, rim)];
            for angles in [Angles::Decided, Angles::Asked] {
                let mut errors = PairFindings::stand_in();
                let at = (c, angles);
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
                assert_eq!(read, Ok(true), "the coin at {side}, {arc:?}, {angles:?}");
            }
            let mut errors = PairFindings::stand_in();
            let met = curved::interiors_meeting(&body, arc, rim, band(), &mut errors).flatten();
            let met = met.expect("the two touch");
            assert!(
                matches!(met.kind, MeetingKind::Touch { .. }),
                "{:?}",
                met.kind
            );
            let spot = Spot::of_edges((arc, rim), &met);
            let read = materials_meet(
                &body,
                &geo,
                pair,
                spot,
                axis,
                Facing::Same,
                band(),
                &mut errors,
            );
            assert_eq!(read, Ok(true), "the coin at {side}, touching {arc:?}");
        }
    }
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
                let (at, mut errors) = ((touch, Angles::Asked), PairFindings::stand_in());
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
        let (spot, mut errors) = (Spot::Corner(q), PairFindings::stand_in());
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
                    let (cells, mut errors) =
                        ((end, EntityId::Face(wall)), PairFindings::stand_in());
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
        &mut PairFindings::stand_in(),
    );
    assert_eq!(read, Err(ConesUnread::Undecided));
    // Nor are the corners asked in their place, as the overlap's pieces ask.
    let edges = [fa, fb].map(|f| arc_of(&body, f));
    let courses = edges.map(|e| touch_arc::Course::of_edge(&body, e, q, band()).unwrap());
    let read = touch_arc::reads(
        &passed(Vec::new(), true),
        [(&body, fa, edges[0]), (&body, fb, edges[1])],
        [&courses[0], &courses[1]],
        (axis, Facing::Same),
        band(),
        || -> Result<bool, touch_arc::TouchUnsaid> { unreachable!("the corners are not asked") },
    );
    assert_eq!(read, Err(touch_arc::TouchUnsaid::Undecided));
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
        &mut PairFindings::stand_in(),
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
        &mut PairFindings::stand_in(),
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
        stops: true,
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
                stops: true,
            };
            let by = touch_arc::Course {
                curve: spline.curve.clone(),
                span: spline.span,
                at: 0.5 + 0.5 * x,
                stops: true,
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
        curve: Curve3::line(top + v * 0.25, geom_core::UnitVec3::along(u)),
        span: (-1.0, 0.5),
        at: 0.5,
        stops: true,
    };
    let by = touch_arc::Course {
        curve: spline.curve.clone(),
        span: spline.span,
        at: 0.75,
        stops: true,
    };
    let said = touch_arc::about(&line, &by, band());
    assert!(matches!(said, touch_arc::About::Tangents), "{said:?}");
    // One curve by itself.
    let said = touch_arc::about(&by, &by, band());
    assert!(matches!(said, touch_arc::About::Along), "{said:?}");
}

/// **A line that two faces touch along does not stop**: a unit circle on it,
/// and the stretch that stands for the line ending where the two are `5ε`
/// apart, which is within their arc. The circle runs on until they are clear,
/// and leaves on its own side. Red where the line is taken to end there, which
/// leaves that unread.
#[test]
fn a_line_contact_does_not_stop_by_an_arc() {
    let (c, n, u, v) = frame();
    let short = (10.0 * Tol::witness().eps()).sqrt();
    let line = touch_arc::Course {
        curve: Curve3::line(c, UnitVec3::along(u)),
        span: (-short, short),
        at: 0.0,
        stops: false,
    };
    // Over the line, and the way that it runs.
    let round = touch_arc::Course {
        curve: Curve3::circle(c + v, n, geom_core::Size::fixture(1.0), -v),
        span: (-1.0, 1.0),
        at: 0.0,
        stops: true,
    };
    let touch_arc::About::Touch(parting) = touch_arc::about(&line, &round, band()) else {
        panic!("the two touch")
    };
    let said = touch_arc::beside(&parting, [&line, &round], [true; 2], n, band());
    assert_eq!(said.unwrap(), Leave::Beside(NonzeroSign::Positive));
}

/// **Two straight edges are beside each other by how far they part while both
/// run**: a face under a line, and one over a line that leaves the point below
/// it, `off` ε at the end of a metre. Both a metre long, they share the wedge
/// between once it is past the band, and are unread in it. Where either is a
/// hundredth as long, the wedge is that much thinner. Red where one edge's
/// reach alone is asked, and where a sign in the band is taken for a tie.
#[test]
fn two_straight_edges_part_by_the_shorter_of_them() {
    let leaf = |th| Leaf { th, bend: 0.0 };
    let (short, long) = (0.01, 1.0);
    for (off, both, one) in [
        (0.5, Some(false), Some(false)),
        (5.0, None, Some(false)),
        (50.0, Some(true), Some(false)),
        (5000.0, Some(true), Some(true)),
    ] {
        let under = Shape::Corner(leaf(-0.5 * PI), leaf(0.0));
        let over = Shape::Corner(leaf(-off * Tol::witness().eps()), leaf(0.5 * PI));
        for (reach, want) in [
            ([long; 2], both),
            ([short, long], one),
            ([long, short], one),
        ] {
            for said in shapes_meet([under, over], reach) {
                assert_eq!(said.ok(), want, "{off} ε a metre, {reach:?}: {said:?}");
            }
        }
    }
}

/// How an edge leaves a point of the plane: the angle from `u`, and how fast
/// it bends to its left.
#[derive(Clone, Copy, Debug)]
struct Leaf {
    th: f64,
    bend: f64,
}

/// A corner swept counterclockwise from the first to the second, or the left
/// of a curve that runs by its point as the one leaf does.
#[derive(Clone, Copy, Debug)]
enum Shape {
    Corner(Leaf, Leaf),
    By(Leaf),
}

/// The direction at the angle `th` from `u`.
fn way(th: f64) -> Vec3<f64> {
    let (_, _, u, v) = frame();
    u * th.cos() + v * th.sin()
}

impl Leaf {
    /// Its carrier run away from `q`, or towards it, with the span from
    /// `before` short of `q` to `long` past it, or the other way about.
    fn runs(
        self,
        q: Point3<f64>,
        out: bool,
        (before, long): (f64, f64),
    ) -> (Curve3<f64>, (f64, f64)) {
        let (_, n, ..) = frame();
        let span = if out {
            (-before, long)
        } else {
            (-long, before)
        };
        if self.bend == 0.0 {
            let along = way(if out { self.th } else { self.th + PI });
            return (Curve3::line(q, UnitVec3::along(along)), span);
        }
        let r = 1.0 / self.bend.abs();
        let center = q + way(self.th + 0.5 * PI) * (1.0 / self.bend);
        let about = if (self.bend > 0.0) == out { n } else { -n };
        let circle = Curve3::circle(center, about, geom_core::Size::fixture(r), q - center);
        (circle, (span.0 / r, span.1 / r))
    }
}

impl Shape {
    /// The face with this shape at `q`, each of its edges `long`, and where on
    /// its boundary `q` is.
    fn add(self, body: &mut Body<f64>, q: Point3<f64>, long: f64) -> (FaceKey, FaceContainment) {
        match self {
            Self::Corner(from, to) => {
                let arcs = [(to, false), (from, true)];
                let (f, tip) = jointed(body, arcs.map(|(l, out)| l.runs(q, out, (0.0, long))));
                (f, FaceContainment::OnVertex(tip))
            }
            Self::By(leaf) => {
                let by = leaf.runs(q, true, (long, long));
                let away = UnitVec3::along(way(leaf.th + 0.5 * PI + 0.3));
                let away = Curve3::line(by.0.eval(by.1.1), away);
                let f = add_two_arcs(body, [by, (away, (0.0, long))]);
                let e = (body.proven_face(f).edge_set().into_iter())
                    .find(|&e| {
                        let middle = body.proven_edge(e).certified().unwrap().mid_point();
                        (middle - q).norm() < 1e-2 * Tol::witness().eps()
                    })
                    .unwrap();
                (f, FaceContainment::OnEdge(e))
            }
        }
    }
}

/// What the cones of two faces say of a point of both, either one first, the
/// second read about its own normal.
fn cones<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    [x, y]: [(FaceKey, FaceContainment); 2],
    q: Point3<T>,
) -> [Result<bool, ConesUnread>; 2] {
    let geo = snapshot(body);
    [[x, y], [y, x]].map(|pair| {
        let axis = crate::face_normal::face_outward_normal(body, pair[0].0).unwrap();
        let (at, errors) = ((q, Angles::Asked), &mut PairFindings::stand_in());
        cones_meet(
            body,
            &geo,
            pair,
            at,
            axis.vec(),
            Facing::Same,
            band(),
            errors,
        )
    })
}

/// [`cones`] of two shapes at one point, their edges `long`.
fn shapes_meet([x, y]: [Shape; 2], long: [f64; 2]) -> [Result<bool, ConesUnread>; 2] {
    let (c, _, _, v) = frame();
    let q = c + v;
    let mut body = Body::<f64>::new();
    let pair = [x.add(&mut body, q, long[0]), y.add(&mut body, q, long[1])];
    cones(&body, pair, q)
}

/// The corners of two faces that lie either side of two arcs that touch at
/// their point and leave it one way: under the outer, and over the inner,
/// which bends by one more.
fn abutting() -> [[Leaf; 2]; 2] {
    let leaf = |th, bend| Leaf { th, bend };
    [
        [leaf(-0.5 * PI, 0.0), leaf(0.0, -1.0)],
        [leaf(0.0, -2.0), leaf(0.5 * PI, 0.0)],
    ]
}

/// How far along them the two arcs of [`abutting`] stand `gap` ε apart.
fn abut_at(gap: f64) -> f64 {
    (2.0 * gap * Tol::witness().eps()).sqrt()
}

/// **Two faces that abut along edges in a touch's arc share what is between
/// the edges only where one runs on out of it.** Each lies on its own side of
/// two arcs that touch at the point and leave it one way, the one face under
/// the outer arc and the other over the inner one. Where both edges stop
/// with the arcs a half ε apart they share nothing, and thirty times as far
/// apart they share the crescent. In between, in the band, it is unread. So it
/// is where the one edge runs on and the other stops.
///
/// Red where the touch's side alone answers, and where how far apart the edges
/// get is measured where they do not both run.
#[test]
fn two_faces_that_abut_in_a_touchs_arc_share_what_is_past_the_band() {
    for (gap, want) in [(0.5, Some(false)), (5.0, None), (30.0, Some(true))] {
        let x = abut_at(gap);
        for long in [[x, x], [x, 3.0 * x], [3.0 * x, x]] {
            for said in shapes_meet(abutting().map(|[a, b]| Shape::Corner(a, b)), long) {
                assert_eq!(said.ok(), want, "{gap} ε apart, {long:?}: {said:?}");
            }
        }
    }
}

/// **A corner that a sign in the band leaves unread is reported on the pair
/// asked**: the two faces of [`abutting`], their arcs `5ε` apart where they
/// end. Red where the escalation names other cells, or is not reported.
#[test]
fn a_corner_left_unread_by_a_sign_names_its_pair() {
    let (c, _, _, v) = frame();
    let q = c + v;
    let mut body = Body::<f64>::new();
    let pair = abutting().map(|[from, to]| {
        let long = abut_at(5.0);
        Shape::Corner(from, to).add(&mut body, q, long)
    });
    let geo = snapshot(&body);
    for [x, y] in [pair, [pair[1], pair[0]]] {
        let axis = crate::face_normal::face_outward_normal(&body, x.0).unwrap();
        let (fx, fy) = (EntityId::Face(x.0), EntityId::Face(y.0));
        let (at, mut errors) = ((q, Angles::Asked), PairFindings::of(fx, fy));
        let read = cones_meet(
            &body,
            &geo,
            [x, y],
            at,
            axis.vec(),
            Facing::Same,
            band(),
            &mut errors,
        );
        assert_eq!(read, Err(ConesUnread::Escalated));
        assert!(
            matches!(
                errors.found(),
                [ValidationError::CensusEscalated { a, b, .. }] if (*a, *b) == (fx, fy)
            ),
            "{errors:?}"
        );
    }
}

/// **A horn off its extremum is read between its bounds, whichever way the
/// other's edge leaves.** The horn's tip stands `0.9ε` along the arc from
/// where its two circles come nearest, and a line by it leaves between their
/// two tangents or outside, both ways as an edge that runs by does. Only its
/// side that the horn runs on into is shared. Red where a pair that leaves
/// opposite ways is read by its tangents, or by the touch.
#[test]
fn a_horn_off_its_extremum_is_read_against_an_edge_that_leaves_either_way() {
    let (wide, thin) = (1.0, 2.5);
    let x = (2.0 * 0.9 * Tol::witness().eps() / (thin - wide)).sqrt();
    let bound = |bend: f64| Leaf {
        th: bend * x,
        bend: -bend,
    };
    // Over the thinner circle and under the wider, on from the tip.
    let horn = Shape::Corner(bound(thin), bound(wide));
    for m in [1.05, 1.2, 1.5, 1.8, 2.1, 2.2] {
        for (turn, want) in [(0.0, false), (PI, true)] {
            let line = Shape::By(Leaf {
                th: m * x + turn,
                bend: 0.0,
            });
            for said in shapes_meet([horn, line], [0.3; 2]) {
                assert_eq!(said, Ok(want), "{m}, {turn}");
            }
        }
    }
}

/// **A corner that is all but a horn, or a horn, shares what its order says**:
/// two poses of a random survey, each a face whose edge runs by and a corner
/// whose two bounds leave within a few arcs' angle of each other. Red where a
/// pair whose tangents are in the band is left to them, or either pair of a
/// corner's own bounds is.
#[test]
fn a_corner_that_is_all_but_a_horn_is_read_by_its_order() {
    let leaf = |th, bend| Leaf { th, bend };
    let bent = |bend: f64| (0.8 / bend).min(0.3);
    let scale = (Tol::witness().eps() / 1e-9).sqrt();
    for (edge, from, to, long) in [
        // All round but the horn that opens under the edge's own side.
        (
            leaf(0.0, 0.0),
            leaf(0.0, 0.0),
            leaf(7.443e-6 * scale, -4.0537),
            bent(4.0537),
        ),
        (leaf(PI, 0.0), leaf(0.0, 0.588), leaf(0.0, 0.0), 0.3),
    ] {
        for said in shapes_meet([Shape::By(edge), Shape::Corner(from, to)], [0.3, long]) {
            assert_eq!(said, Ok(true), "{edge:?}, {from:?}, {to:?}");
        }
    }
}

/// Lenses by how many ε deep they are, whether one may be left unread, and
/// whether it is shared: one in the band is no material, one past it is.
const LENSES: [(f64, bool, bool); 6] = [
    (0.5, true, false),
    (15.0, true, true),
    (30.0, true, true),
    (50.0, true, true),
    (100.0, false, true),
    (1000.0, false, true),
];

/// **A lens between two curves whose edges both stop where they next meet is
/// shared by how deep it is.** An ellipse and a circle inside it touch at a
/// point and cross further on, `deep` ε apart between, and an edge of each
/// runs from the one to the other. The gap at the edges' ends is nothing, and
/// says nothing where they run out of the touch's arc on the way. Red where it
/// is asked there.
#[test]
fn a_lens_whose_edges_stop_at_the_next_meeting_is_shared() {
    let eps = Tol::witness().eps();
    let (c, n, u, v) = frame();
    let size = geom_core::Size::fixture;
    // The ellipse of semi-axes 1 along `u` and `b` along `v`, and the circle
    // that bends by `more` more at the top. `drop` is how far a curve is under
    // the top at `x`, written so that it loses nothing by a small `x`.
    let b = 0.8;
    let drop = |a: f64, b: f64, x: f64| {
        let at = (x / a).powi(2);
        b * at / (1.0 + (1.0 - at).sqrt())
    };
    // Two that bend as nearly alike as a shallow one's do may be left unread
    // by how they meet, so the deep one is of a size and not of a count of ε.
    let shallow = LENSES.map(|(deep, _, want)| (deep * eps, true, want));
    for (deep, open, want) in shallow.into_iter().chain([(1e-3, false, true)]) {
        // They part by `more·x²/2 - 0.036·x⁴`.
        let more = (deep * 16.0 * 0.036_f64).sqrt();
        let r = 1.0 / (b + more);
        let (mut near, mut far) = ((more / 0.14).sqrt(), (more / 0.04).sqrt());
        for _ in 0..80 {
            let middle = 0.5 * (near + far);
            if drop(r, r, middle) > drop(1.0, b, middle) {
                near = middle;
            } else {
                far = middle;
            }
        }
        let (top, tall) = (c + v, 0.5 * near);
        let mut body = Body::<f64>::new();
        // Under the outer to the top, and over the inner from it.
        let outer = Curve3::ellipse(top - v * b, n, size(1.0), size(b), u).unwrap();
        let down = Curve3::line(top, UnitVec3::along(-v));
        let to_top = (outer, (near.acos(), 0.5 * PI));
        let under = add_two_arcs(&mut body, [to_top, (down, (0.0, tall))]);
        let inner = Curve3::circle(top - v * r, -n, size(r), v);
        let turn = (near / r).asin();
        let up = Curve3::line(inner.eval(turn), UnitVec3::along(v));
        let over = add_two_arcs(&mut body, [(inner, (0.0, turn)), (up, (0.0, tall))]);
        let pair = [under, over].map(|f| (f, FaceContainment::OnVertex(vertex_at(&body, f, top))));
        for said in cones(&body, pair, top) {
            let unread = open && said.is_err();
            assert!(unread || said == Ok(want), "{deep:e} deep: {said:?}");
        }
    }
}

/// **So is one between an arc and its chord**, which cross at both ends of it
/// by a small angle ([`a_lens_whose_edges_stop_at_the_next_meeting_is_shared`]).
#[test]
fn a_lens_between_an_arc_and_its_chord_is_shared() {
    let leaf = |th, bend| Leaf { th, bend };
    for (deep, open, want) in LENSES {
        let turn = (2.0 * deep * Tol::witness().eps()).sqrt();
        let under = Shape::Corner(leaf(-0.5 * PI, 0.0), leaf(turn, -1.0));
        let over = Shape::Corner(leaf(0.0, 0.0), leaf(0.5 * PI, 0.0));
        for said in shapes_meet([under, over], [2.0 * turn, 2.0 * turn.sin()]) {
            let unread = open && said.is_err();
            assert!(unread || said == Ok(want), "{deep} ε deep: {said:?}");
        }
    }
}

/// **A corner of boxes answers as every member does**: the abutting faces
/// ([`abutting`]) with each edge's two ends boxed, a hundredth of an ε either
/// way. Apart where all members stop within the zero, shared where all part
/// past the band, and unread where some stop in the zero and some do not. Red where a box is read by its middle.
#[test]
fn a_corner_of_boxes_answers_as_its_members() {
    use geom_core::Interval;
    use geom_core::scalar_map::Included as _;
    let (c, _, _, v) = frame();
    let q = c + v;
    let about = |x: f64, by: f64| Interval::from_bounds(x - by, x + by);
    for (gap, want) in [(0.5, Some(false)), (1.0, None), (30.0, Some(true))] {
        let x = abut_at(gap);
        let mut body = Body::<Interval>::new();
        let pair = abutting().map(|[from, to]| {
            let arcs = [(to, false), (from, true)].map(|(leaf, out)| {
                let (curve, (t0, t1)) = leaf.runs(q, out, (0.0, x));
                let boxed = |t: f64| about(t, 1e-2 * Tol::witness().eps());
                (curve.included::<Interval>(), (boxed(t0), boxed(t1)))
            });
            let (f, tip) = jointed(&mut body, arcs);
            (f, FaceContainment::OnVertex(tip))
        });
        let at = |x: f64| about(x, 0.0);
        for said in cones(&body, pair, Point3::new(at(q.x), at(q.y), at(q.z))) {
            assert_eq!(said.ok(), want, "{gap} ε apart: {said:?}");
        }
    }
}

/// **A line contact up to ε off a horn's tip is read as one through it**: a
/// wall that rests on the plane along the line by the tip of a horn, `off` ε to
/// either side, between the horn's two tangents there. It runs into the horn
/// the way that the horn opens, and the wall is all round it. Red where the
/// line is read by the angle that it stands at.
#[test]
fn a_line_contact_beside_a_horns_tip_enters_it() {
    use crate::test_support_fixtures::{CylFrame, cyl_wall_sheet, set_sheet_sense};
    let (c, n, _, v) = frame();
    let leaf = |th, bend| Leaf { th, bend };
    for off in [-0.9, -0.4, 0.0, 0.4, 0.9] {
        // Between a circle over the line and one under it, and between two
        // under it.
        for (horn, want) in [
            (Shape::Corner(leaf(0.0, -1.0), leaf(0.0, 2.0)), true),
            (Shape::Corner(leaf(0.0, -2.5), leaf(0.0, -1.0)), false),
        ] {
            let q = c + v;
            let mut body = Body::<f64>::new();
            let wall = CylFrame {
                origin: q + v * (off * Tol::witness().eps()) - n * 0.5,
                axis: way(0.0),
                radius: 0.5,
                u_ref: n,
            };
            let wall = cyl_wall_sheet(&mut body, wall, (-0.7, 0.7), (-1.0, 1.0), Tol::witness());
            set_sheet_sense(&mut body, wall, geom_brep::FaceSense::ALONG, Tol::witness());
            let (horn, at) = horn.add(&mut body, q, 0.3);
            let FaceContainment::OnVertex(tip) = at else {
                unreachable!("a corner's point is a vertex")
            };
            let geo = snapshot(&body);
            for pair in [(wall, horn), (horn, wall)] {
                let (cells, mut errors) = (
                    (EntityId::Vertex(tip), EntityId::Face(wall)),
                    PairFindings::stand_in(),
                );
                let spot = Spot::Corner(q);
                let read = in_overlap_closure(&body, &geo, pair, cells, spot, band(), &mut errors);
                assert_eq!(read, Some(want), "{off} ε off: {errors:?}");
            }
        }
    }
}

/// What a pass read of two edges on no one curve: these meetings, and whether
/// they are all of them.
fn passed(kinds: Vec<MeetingKind<f64>>, settled: bool) -> WithEdge<f64> {
    WithEdge {
        kinds,
        settled,
        curve: OneCurve::No,
    }
}

/// **What the overlap's pass left open is asked of the carriers**: a kiss, at
/// the touch and `0.9ε` along it, with no meeting on the pass's list and the
/// list not known to be all. Red where the open list refuses by itself, and
/// where the corners are asked.
#[test]
fn a_touch_that_the_pass_left_open_is_the_carriers_to_say() {
    for (unit, small, arc) in small_by_unit() {
        let mut body = Body::<f64>::new();
        let faces = [unit, small].map(|side| side.add(&mut body, (None, None)));
        let edges = [0, 1].map(|i| [unit, small][i].edge(&body, faces[i]));
        let axis = crate::face_normal::face_outward_normal(&body, faces[0]).unwrap();
        for x in [-arc, 0.0, arc] {
            let q = unit.point(x);
            let courses = edges.map(|e| touch_arc::Course::of_edge(&body, e, q, band()).unwrap());
            let read = touch_arc::reads(
                &passed(Vec::new(), false),
                [(&body, faces[0], edges[0]), (&body, faces[1], edges[1])],
                [&courses[0], &courses[1]],
                (axis.vec(), Facing::Same),
                band(),
                || -> Result<bool, touch_arc::TouchUnsaid> { unreachable!("not the corners") },
            );
            assert_eq!(read, Ok(small.below), "{small:?}, {x:e}");
        }
    }
}

/// **A touch on the pass's list is asked before a run is**: a kiss, with the
/// touch on the list, or a meeting there that no reading decided, and the two
/// edges said to share a run. Only a spline lists a meeting beside a run, and the
/// two circles stand for one. Red where a run alone sends the point to the
/// corners.
#[test]
fn a_listed_touch_is_asked_before_a_run() {
    for (unit, small, arc) in small_by_unit() {
        let mut body = Body::<f64>::new();
        let faces = [unit, small].map(|side| side.add(&mut body, (None, None)));
        let edges = [0, 1].map(|i| [unit, small][i].edge(&body, faces[i]));
        let axis = crate::face_normal::face_outward_normal(&body, faces[0]).unwrap();
        for x in [-arc, 0.0, arc] {
            let q = unit.point(x);
            let courses = edges.map(|e| touch_arc::Course::of_edge(&body, e, q, band()).unwrap());
            let touch_arc::About::Touch(parting) =
                touch_arc::about(&courses[0], &courses[1], band())
            else {
                panic!("{small:?}, {x:e}: the two touch")
            };
            for kind in [MeetingKind::Touch { parting }, MeetingKind::Undecided] {
                let met = WithEdge {
                    curve: OneCurve::Run,
                    ..passed(vec![kind], true)
                };
                let read = touch_arc::reads(
                    &met,
                    [(&body, faces[0], edges[0]), (&body, faces[1], edges[1])],
                    [&courses[0], &courses[1]],
                    (axis.vec(), Facing::Same),
                    band(),
                    || -> Result<bool, touch_arc::TouchUnsaid> { unreachable!("not the corners") },
                );
                assert_eq!(read, Ok(small.below), "{small:?}, {x:e}, {kind:?}");
            }
        }
    }
}

/// **A kiss beside a corner of sixty degrees shares nothing.** One face is the
/// wedge from a line `b` to a line `a`, a little over sixty degrees. The other
/// is all the rest, from a unit circle that kisses `a` round to `b`. At their
/// point the circle's direction leans past `a` towards `b`, so it is within
/// sixty degrees of `b` and `a` is not. Red where `b`'s order against the circle
/// is taken from that and says on which side of `a` the circle runs.
#[test]
fn a_kiss_beside_a_corner_of_sixty_degrees_shares_nothing() {
    let lean = Tol::witness().eps().sqrt();
    let leaf = |th, bend| Leaf { th, bend };
    let (a, b) = (leaf(0.0, 0.0), leaf(-PI / 3.0 - 0.5 * lean, 0.0));
    let wedge = Shape::Corner(b, a);
    let rest = Shape::Corner(leaf(-lean, 1.0), b);
    assert_eq!(shapes_meet([wedge, rest], [0.5; 2]), [Ok(false); 2]);
}

/// **An edge that bends within the band and passes another in it leaves their
/// point unread, whatever way it leaves**: an ellipse of `1342ε` by `34ε` that
/// runs `3ε` through a line near its tip and back, where it has turned by more
/// than a right angle. Red where the direction of so tight a bend is taken for
/// an order.
#[test]
fn a_bend_within_the_band_says_nothing_by_its_direction() {
    let (c, n, u, v) = frame();
    let eps = Tol::witness().eps();
    let (a, b) = (1342.0 * eps, 34.0 * eps);
    let (sin, cos) = 0.02_f64.sin_cos();
    let along = [a * cos, b * sin];
    let normal = Vec3::new(cos / a, sin / b, 0.0).normalize();
    let major = v * normal.x + u * normal.y;
    let minor = n.cross(major);
    let center = c + v * (3.0 * eps) - (major * along[0] + minor * along[1]);
    let size = geom_core::Size::fixture;
    let ellipse = Curve3::ellipse(center, n, size(a), size(b), major).unwrap();
    // Over the line at `0.02`, and back under it by the far end.
    let (mut over, mut under) = (0.02, 1.0);
    for _ in 0..80 {
        let middle: f64 = 0.5 * (over + under);
        if (ellipse.eval(middle) - c).dot(v) > 0.0 {
            over = middle;
        } else {
            under = middle;
        }
    }
    let q = ellipse.eval(over);
    let mut body = Body::<f64>::new();
    let fa = add_piece(&mut body, c, 1.0, (0.0, PI));
    let fb = add_piece_on(&mut body, ellipse, None, (-1.0, 1.9));
    let pair = [
        (fa, FaceContainment::OnEdge(chord_of(&body, fa))),
        (fb, FaceContainment::OnEdge(arc_of(&body, fb))),
    ];
    for said in cones(&body, pair, q) {
        assert_eq!(said, Err(ConesUnread::Undecided));
    }
}

/// **An edge runs with itself, whatever curve it is on**: two corners that
/// share a bound, which no reading of its curve is asked for. The edge here
/// has none, so red where one is asked.
#[test]
fn an_edge_runs_with_itself() {
    let body = Body::<f64>::new();
    let u = Vec3::new(1.0, 0.0, 0.0);
    let reach = geom_brep::LeverBounds::Exact(geom_core::test_support::fixture_lever(1.0));
    let turned = |dir: Vec3<f64>, ahead: bool| Ray {
        side: crate::validate::WedgeSide::along(UnitVec3::along(dir), reach),
        runs: Runs::Edge(EdgeKey::default(), 0.5),
        ahead,
    };
    let ray = |ahead: bool| turned(if ahead { u } else { -u }, ahead);
    let leaving = RayReader {
        body: &body,
        geo: &snapshot(&body),
        axis: Vec3::new(0.0, 0.0, 1.0),
        angles: Angles::Asked,
        band: band(),
        escalated: core::cell::Cell::default(),
    };
    assert_eq!(leaving.of(ray(true), ray(true)), Leave::Along);
    assert_eq!(leaving.of(ray(true), ray(false)), Leave::Round(None));
    // A closed one may have a corner where it ends: its two ends are ordered
    // by their directions, and by nothing where they leave nearly alike.
    let square = turned(Vec3::new(0.0, 1.0, 0.0), false);
    let quarter = Leave::Round(Some(NonzeroSign::Positive));
    assert_eq!(leaving.of(ray(true), square), quarter);
    assert_eq!(leaving.of(ray(true), turned(u, false)), Leave::Open);
}

/// **A point in a touch's arc on one curve alone says nothing of how far an edge
/// on the other runs in it**: a circle and a flat ellipse, `0.75ε` apart about a
/// point near the ellipse's tip. Ahead of it the ellipse runs `297ε` inside the
/// circle, and they end where they come back together. The point is in the arc
/// on both, and the ellipse leaves it on the circle's left. With the circle's
/// arc cut short of the point nothing is said: red where the point is not asked
/// to be in the arc on both, since the way out of it then goes nearly all round
/// the circle, and the two read as together all along.
#[test]
fn a_point_in_an_arc_on_one_curve_alone_leaves_the_run_unread() {
    let eps = Tol::witness().eps();
    let size = |by: f64| geom_core::Size::fixture(by * eps);
    let at = |x: f64, y: f64| Point3::new(x * eps, y * eps, 0.0);
    let (up, along) = (Vec3::new(0.0, 0.0, 1.0), |th: f64| {
        Vec3::new(th.cos(), th.sin(), 0.0)
    });
    let r = 9_758.568_542_621_657;
    let circle = Curve3::circle(at(0.0, r), up, size(r), along(-2.945_408_905_993_322_6));
    let (a, b) = (3_760.193_275_664_195, 83.141_546_497_497_22);
    let center = at(-3_656.404_008_937_317, 787.231_531_347_667_7);
    let flat = along(-0.209_596_096_440_542_58);
    let ellipse = Curve3::ellipse(center, up, size(a), size(b), flat).unwrap();
    let course = |curve: &Curve3<f64>, at: f64, ahead: f64| touch_arc::Course {
        curve: curve.clone(),
        span: (at - 15.0 * eps / curve.deriv(at).norm(), at + ahead),
        at,
        stops: true,
    };
    let x = course(&circle, 1.375_207_104_921_424_5, 5.822_547_450_918_87);
    let y = course(&ellipse, -0.087_914_509_476_372_1, 1.848_339_066_015_940_7);
    let touch_arc::About::Touch(parting) = touch_arc::about(&x, &y, band()) else {
        panic!("a touch about the point");
    };
    let read = |parting: &geom_brep::curve_pair::Parting<f64>| {
        let inside = [(parting, &x), (&parting.swapped(), &y)]
            .map(|(of, on)| of.inside_first_by(on.at, on.curve.period()) > 0.0);
        let said = touch_arc::beside(parting, [&x, &y], [true; 2], up, band());
        (inside, said)
    };
    let left = Leave::Beside(NonzeroSign::Positive);
    assert_eq!(read(&parting), ([true, true], Ok(left)));
    let mut short = parting;
    short.ends[1].0 = x.at - 1.0 / r;
    assert_eq!(read(&short), ([false, true], Err(None)), "cut short");
}

/// **Straight corners at every fifteen degrees are read, and right**: one bound
/// along the first ray, and a seventh of all the ways that the other three can
/// stand, turned a little to round otherwise. Sixty, a hundred and fifty and the
/// half turn are where one reading gives over to the next. Red where a reading
/// at a point allows what only a box needs.
#[test]
fn straight_corners_at_every_fifteen_degrees_are_read() {
    const STEPS: usize = 24;
    for code in (0..STEPS.pow(3)).step_by(7) {
        let at = [0, code % STEPS, code / STEPS % STEPS, code / STEPS / STEPS];
        if at[1] == 0 || at[2] == at[3] {
            continue; // no corner
        }
        let past = |from: usize, to: usize| (at[to] + STEPS - at[from]) % STEPS;
        let share = past(2, 0) < past(2, 3) || past(0, 2) < past(0, 1);
        let turn = f64::from(u32::try_from(code % 11).unwrap()) * 0.37;
        let rays = at.map(|step| {
            let angle = turn + f64::from(u32::try_from(step).unwrap()) * PI / 12.0;
            Vec3::new(angle.cos(), angle.sin(), 0.0)
        });
        assert_eq!(straight_corners(rays), Ok(share), "{at:?}, {turn}");
    }
}

/// What two corners between straight rays from one point share, each ray a
/// metre long in the direction given, about the third axis.
fn straight_corners<T: geom_brep::ScalarLanes>(rays: [Vec3<T>; 4]) -> Result<bool, ConesUnread> {
    let zero = T::zero();
    let (body, origin) = (Body::<T>::new(), Point3::new(zero, zero, zero));
    let reach = geom_brep::LeverBounds::Exact(geom_core::test_support::fixture_lever(T::one()));
    let [a, b, c, d] = rays.map(|dir| Ray {
        side: crate::validate::WedgeSide::along(UnitVec3::along(dir), reach),
        runs: Runs::Line(origin, UnitVec3::along(dir)),
        ahead: true,
    });
    let leaving = RayReader {
        body: &body,
        geo: &snapshot(&body),
        axis: Vec3::new(zero, zero, T::one()),
        angles: Angles::Asked,
        band: band(),
        escalated: core::cell::Cell::default(),
    };
    let (x, y) = (Corner { from: a, to: b }, Corner { from: c, to: d });
    leaving.corners_meet(x, y, &mut Vec::<Indeterminate>::new())
}

/// **Corners of boxed directions answer as every member does**, or not at all:
/// four rays at random round a point, each component of a direction boxed by a
/// fiftieth and by a tenth, against members at the boxes' ends and inside. A
/// box can lie either side of sixty degrees, where neither near nor far is
/// proved. Red where what is not proved near is taken for far, and the first
/// pose is one that a member then denies.
#[test]
fn corners_of_boxed_directions_answer_as_their_members() {
    use geom_core::Interval;
    let mut state = 0x9E37_79B9_7F4A_7C15_u64;
    let mut random = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state >> 11) as f64 / (1_u64 << 53) as f64
    };
    for (width, poses, least) in [(0.02, 60, 40), (0.1, 400, 30)] {
        let mut answered = 0;
        for k in 0..poses {
            let rays: [f64; 4] = if k == 0 {
                [0.0897, 0.4668, 0.7927, 5.1863]
            } else {
                core::array::from_fn(|_| 2.0 * PI * random())
            };
            let about = |x: f64| Interval::from_bounds(x - width, x + width);
            let boxed =
                rays.map(|t| Vec3::new(about(t.cos()), about(t.sin()), Interval::from_f64(0.0)));
            let Ok(said) = straight_corners(boxed) else {
                continue;
            };
            answered += 1;
            for i in 0..8 {
                let mut off = || {
                    let r = 2.0 * random() - 1.0;
                    width * if i % 2 == 0 { r.signum() } else { r }
                };
                let member = if k == 0 && i == 0 {
                    // Near where the first pose's box is not.
                    [-0.0095, 0.5058, 0.9330, -1.0587_f64].map(|t| {
                        let (sin, cos) = t.sin_cos();
                        Vec3::new(cos, sin, 0.0)
                    })
                } else {
                    rays.map(|t| Vec3::new(t.cos() + off(), t.sin() + off(), 0.0))
                };
                let one = straight_corners(member);
                assert!(
                    one.is_err() || one == Ok(said),
                    "{width}: {rays:?}, {member:?}"
                );
            }
        }
        assert!(answered >= least, "{width}: {answered} answered");
    }
}

/// **How far two edges part is asked where a touch lies inside both**: the
/// abutting faces, their edges running as far either way from it as the two
/// stand `gap` ε apart. In the band it is unread there too. Red where a pair
/// that is not read is taken to run together.
#[test]
fn an_unread_run_from_a_touch_leaves_it_unread() {
    let (c, _, _, v) = frame();
    let q = c + v;
    let [[_, outer], [inner, _]] = abutting();
    // The one face under its edge, which runs back, and the other over its own.
    let back = Leaf {
        th: PI,
        bend: -outer.bend,
    };
    for (gap, want) in [
        (0.5, Ok(false)),
        (5.0, Err(touch_arc::TouchUnsaid::Undecided)),
        (30.0, Ok(true)),
    ] {
        let mut body = Body::<f64>::new();
        let faces = [back, inner].map(|leaf| Shape::By(leaf).add(&mut body, q, abut_at(gap)));
        let sides = faces.map(|(f, on)| {
            let FaceContainment::OnEdge(e) = on else {
                unreachable!("inside an edge")
            };
            (&body, f, e)
        });
        let courses = sides.map(|(b, _, e)| touch_arc::Course::of_edge(b, e, q, band()).unwrap());
        let axis = crate::face_normal::face_outward_normal(&body, faces[0].0).unwrap();
        let read = touch_arc::reads(
            &passed(Vec::new(), false),
            sides,
            [&courses[0], &courses[1]],
            (axis.vec(), Facing::Same),
            band(),
            || -> Result<bool, touch_arc::TouchUnsaid> { unreachable!("not the corners") },
        );
        assert_eq!(read, want, "{gap} ε apart");
    }
}

/// **A run that two edges share settles no angle**, where a meeting that
/// crosses does: the abutting faces, at a point short of the touch, where the
/// inner arc's tangent stands over the outer's, and both arcs run on through
/// the touch until they are `80ε` apart the other way. Red where the corners at
/// a run are read by their tangents, which says that the faces share nothing.
#[test]
fn a_shared_run_settles_no_angle() {
    let (c, _, _, v) = frame();
    let q = c + v;
    let mut body = Body::<f64>::new();
    let [[down, outer], [inner, up]] = abutting();
    let short = |leaf: Leaf| Leaf {
        th: -leaf.bend * abut_at(0.9),
        ..leaf
    };
    let pair = [
        Shape::Corner(down, short(outer)),
        Shape::Corner(short(inner), up),
    ]
    .map(|shape| shape.add(&mut body, q, abut_at(100.0)));
    let edges = pair.map(|(f, _)| arc_of(&body, f));
    let axis = crate::face_normal::face_outward_normal(&body, pair[0].0).unwrap();
    let geo = snapshot(&body);
    let read = |kind| {
        let spot = Spot::Meeting {
            point: q,
            edges: (edges[0], edges[1]),
            kind,
        };
        let (axis, errors) = (axis.vec(), &mut PairFindings::stand_in());
        materials_meet(&body, &geo, pair, spot, axis, Facing::Same, band(), errors)
    };
    assert_eq!(read(MeetingKind::Along), Ok(true));
    assert_eq!(read(MeetingKind::Crossing), Ok(false), "by the tangents");
}

/// **An end that is not proved in the arc leaves the pair unread**: a line and a
/// unit circle that touch where both start, the circle stopping within a box of
/// places. Where it is one place, in the arc and past the band, the two part, and
/// where some are past the arc's end nothing is said. Red where an end not proved out
/// is taken for one within.
#[test]
fn an_end_that_may_be_past_the_arc_is_unread() {
    use geom_core::Interval;
    use geom_core::scalar_map::Included as _;
    let (c, n, u, v) = frame();
    let at = |x: f64| Interval::from_f64(x);
    let axis = Vec3::new(at(n.x), at(n.y), at(n.z));
    // How far along the two stand this many ε apart: the arc ends at twenty.
    let out = |gap: f64| (2.0 * gap * Tol::witness().eps()).sqrt();
    let read = |(near, far): (f64, f64)| {
        let line = touch_arc::Course {
            curve: Curve3::line(c, UnitVec3::along(u)).included::<Interval>(),
            span: (at(0.0), at(1.0)),
            at: at(0.0),
            stops: true,
        };
        let round = Curve3::circle(c + v, n, geom_core::Size::fixture(1.0), -v);
        let round = touch_arc::Course {
            curve: round.included::<Interval>(),
            span: (at(0.0), Interval::from_bounds(out(near), out(far))),
            at: at(0.0),
            stops: true,
        };
        let touch_arc::About::Touch(parting) = touch_arc::about(&line, &round, band()) else {
            panic!("the two touch")
        };
        touch_arc::beside(&parting, [&line, &round], [true; 2], axis, band())
    };
    assert_eq!(
        read((15.0, 15.0)).unwrap(),
        Leave::Beside(NonzeroSign::Positive)
    );
    assert!(matches!(read((14.0, 26.0)), Err(None)));
}

/// **Two directions boxed about sixty degrees apart are proved neither near nor
/// far**, and well to either side they are the one. Red where what is not
/// proved near is far.
#[test]
fn directions_boxed_about_sixty_degrees_are_neither_near_nor_far() {
    use geom_core::Interval;
    let zero = Interval::from_f64(0.0);
    let reach = Interval::from_f64(1.0);
    let reach = geom_brep::LeverBounds::Exact(geom_core::test_support::fixture_lever(reach));
    let (body, origin) = (Body::<Interval>::new(), Point3::new(zero, zero, zero));
    let ray = |degrees: f64| {
        let (sin, cos) = degrees.to_radians().sin_cos();
        let about = |x: f64| Interval::from_bounds(x - 0.02, x + 0.02);
        let dir = UnitVec3::along(Vec3::new(about(cos), about(sin), zero));
        Ray {
            side: crate::validate::WedgeSide::along(dir, reach),
            runs: Runs::Line(origin, dir),
            ahead: true,
        }
    };
    let leaving = RayReader {
        body: &body,
        geo: &snapshot(&body),
        axis: Vec3::new(zero, zero, Interval::from_f64(1.0)),
        angles: Angles::Asked,
        band: band(),
        escalated: core::cell::Cell::default(),
    };
    let way = NonzeroSign::Positive;
    for (degrees, want) in [
        (45.0, Leave::Beside(way)),
        (60.0, Leave::Wide(way)),
        (75.0, Leave::Round(Some(way))),
        (180.0, Leave::Round(None)),
    ] {
        assert_eq!(leaving.of(ray(0.0), ray(degrees)), want, "{degrees}");
    }
}
