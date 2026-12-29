//! **Two operations' edges on one section** ([`super::Crosswise`]), read on
//! what two crossing cylinders leave of each other: what one keeps outside
//! the other, and what the two share. Each operation cut its own edges.

use super::{Arcs, BoundsOnOne, Crosswise, Cut, own_or_beside};
use crate::boolean::node_probe_rows::bicylinder;
use crate::boolean::overlap::ladder_question_rows::sector;
use crate::boolean::sectors::{
    BoundsOverlap, OneEdge, PartnerFace, Shared, bounds_overlap, one_edge,
};
use crate::boolean::{
    BooleanError, BooleanResult, Glue, GluedPairs, Operand, glue, verify_glued_contacts,
};
use crate::bound_side::BoundCurve;
use crate::entity::EdgeKey;
use crate::face_boxes::Indexed;
use crate::test_support::finished;
use crate::test_support_fixtures::seamed_drum;
use crate::{AtRestBody, Body};
use geom_brep::curve_pair::SpanEnd;
use geom_core::{Affine3, Band, Point3, Tol, Vec3};

fn tol() -> Tol {
    Tol::witness()
}

fn band() -> Band {
    Band::linear(tol()).unwrap()
}

/// `drum`, its axis turned a quarter turn about `turn` and its middle at `at`.
fn standing(
    drum: Body<f64>,
    height: f64,
    turn: Option<Vec3<f64>>,
    at: Vec3<f64>,
) -> AtRestBody<f64> {
    let origin = Point3::origin();
    let centred = Affine3::translation(Vec3::new(0.0, 0.0, -0.5 * height));
    let turned = turn.map_or(centred, |axis| {
        Affine3::rotation_about_axis(origin, axis, core::f64::consts::FRAC_PI_2) * centred
    });
    let motion = geom_core::test_support::rigid(&(Affine3::translation(at) * turned), tol());
    finished(
        "a drum",
        crate::transform_rigid(&drum, &motion).unwrap(),
        tol(),
    )
}

/// What the wide cylinder keeps outside the thin one, and what they share.
fn outside_and_shared(wide: &AtRestBody<f64>, thin: &AtRestBody<f64>) -> [AtRestBody<f64>; 2] {
    let built = |r| match r {
        Ok(BooleanResult::Body(b)) => b.body,
        other => panic!("the operation builds: {other:?}"),
    };
    [
        built(crate::subtract(wide, thin, tol())),
        built(crate::intersect(wide, thin, tol())),
    ]
}

/// The glue's record of `a` and `b`, with the sections that it holds.
fn glued(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> GluedPairs<f64> {
    let over = [a, b].map(|x| Indexed::fresh(x, band()));
    let none = Glue::none();
    let decls = glue::decided_glue(&over[0], &over[1], &none, band()).unwrap();
    let verified = verify_glued_contacts(a, b, &decls, band()).unwrap();
    let lane = <f64 as crate::props::AtRestPolicy>::ssi_lane();
    let (sections, _) = glue::section_door(&over[0], &over[1], &decls, lane, band());
    GluedPairs::build(&decls, verified, a, b, sections, band()).unwrap()
}

/// `body`'s edges between two curved faces.
fn cuts(body: &Body<f64>) -> Vec<EdgeKey> {
    body.edges()
        .map(|(e, _)| e)
        .filter(|&e| {
            let cut = Cut {
                body,
                operand: Operand::A,
                edge: e,
            };
            let [f, g] = cut.faces().unwrap();
            let round = |f| {
                crate::readback::face_carrier_kind(body, f).unwrap() != geom::SurfaceKind::Plane
            };
            f != g && round(f) && round(g)
        })
        .collect()
}

/// How `a` and `b` stand, with neither order, nor way round, telling.
fn arcs(
    (a, ea): (&Body<f64>, EdgeKey),
    (b, eb): (&Body<f64>, EdgeKey),
    declared: &GluedPairs<f64>,
) -> Option<Arcs> {
    let cut = |body, operand, edge| Cut {
        body,
        operand,
        edge,
    };
    let (x, y) = (cut(a, Operand::A, ea), cut(b, Operand::B, eb));
    let read = |x, y| {
        let record = Crosswise::of(x, y, declared).unwrap().unwrap();
        record.arcs(band()).unwrap()
    };
    let got = read(x, y);
    assert_eq!(read(y, x), got, "the other way round");
    got
}

type Crossed = ([AtRestBody<f64>; 2], GluedPairs<f64>);

/// What a wide cylinder about `z` keeps outside a rod across it, off its axis,
/// and what the two share, with the glue's record.
fn crossed() -> Crossed {
    let wide = standing(seamed_drum(1.0, 3.0, tol()), 3.0, None, Vec3::zero());
    let thin = standing(
        seamed_drum(0.4, 4.0, tol()),
        4.0,
        Some(Vec3::unit_y()),
        Vec3::new(0.0, 0.3, 0.0),
    );
    let cut = outside_and_shared(&wide, &thin);
    let declared = glued(&cut[0], &cut[1]);
    (cut, declared)
}

/// `body` with its one closed edge at the side `x < 0` cut at the points
/// nearest to `at`, and what that edge is then.
fn cut_at(body: &Body<f64>, at: &[Point3<f64>]) -> (Body<f64>, Vec<EdgeKey>) {
    let mut body = body.clone();
    for &p in at {
        let there = away(&body).into_iter().map(|e| (e, nearest(&body, e, p)));
        let (edge, (t, _)) = there.min_by(|a, b| a.1.1.total_cmp(&b.1.1)).unwrap();
        body.split_edge(edge, t, tol()).unwrap();
    }
    let parts = away(&body);
    assert_eq!(parts.len(), at.len() + 1);
    (body, parts)
}

/// `body`'s edges between two curved faces, at the side `x < 0`.
fn away(body: &Body<f64>) -> Vec<EdgeKey> {
    let mut all = cuts(body);
    all.retain(|&e| middle(body, e).x < 0.0);
    all
}

/// The parameter of `edge` nearest to `p`, with the distance.
fn nearest(body: &Body<f64>, edge: EdgeKey, p: Point3<f64>) -> (f64, f64) {
    let curve = body.proven_edge(edge).certified().unwrap();
    let (t0, t1) = curve.params();
    let off = |t: f64| (curve.carrier().eval(t) - p).norm();
    let n = 4096;
    let step = (t1 - t0) / f64::from(n);
    let k = (0..=n)
        .min_by(|&a, &b| off(t0 + f64::from(a) * step).total_cmp(&off(t0 + f64::from(b) * step)))
        .unwrap();
    let mid = t0 + f64::from(k) * step;
    let (mut lo, mut hi) = ((mid - step).max(t0), (mid + step).min(t1));
    // The distance falls to the foot and rises past it, by its slope.
    let h = 1e-3 * step;
    for _ in 0..60 {
        let t = 0.5 * (lo + hi);
        if off(t + h) < off(t - h) {
            lo = t
        } else {
            hi = t
        }
    }
    (0.5 * (lo + hi), off(0.5 * (lo + hi)))
}

/// The point of `edge` half way along its span.
fn middle(body: &Body<f64>, edge: EdgeKey) -> Point3<f64> {
    let curve = body.proven_edge(edge).certified().unwrap();
    let (t0, t1) = curve.params();
    curve.carrier().eval(0.5 * (t0 + t1))
}

/// Points on the section's loop at `x < 0`, a part of its turn from the
/// vertex that each solid has there and from each other.
fn on_the_loop() -> [Point3<f64>; 2] {
    let at = |y: f64, z: f64| Point3::new(-(1.0 - y * y).sqrt(), y, z);
    [at(0.7, 0.0), at(0.3, 0.4)]
}

/// **A whole loop with one vertex is itself, and beside every edge on the
/// section's other loop.** At `x > 0` what is left outside the rod has the
/// wide cylinder's seam across its loop and keeps it in three parts, and what
/// is shared has it whole. No part shares both of its ends with the whole, so
/// the record says nothing of the two.
fn a_whole_loop_is_itself_and_beside_the_other(([out, shared], declared): &Crossed) {
    let (&[o], &[s]) = (&away(out)[..], &away(shared)[..]) else {
        panic!("one loop each at x < 0");
    };
    assert_eq!(arcs((out, o), (shared, s), declared), Some(Arcs::Same));
    let far = |body: &Body<f64>, not| {
        let mut all = cuts(body);
        all.retain(|&e| e != not);
        all
    };
    let (parts, whole) = (far(out, o), far(shared, s));
    assert_eq!((parts.len(), whole.len()), (3, 1));
    let [w] = whole[..] else { unreachable!() };
    assert_eq!(arcs((out, o), (shared, w), declared), Some(Arcs::Beside));
    for part in parts {
        assert_eq!(arcs((out, part), (shared, s), declared), Some(Arcs::Beside));
        assert_eq!(arcs((out, part), (shared, w), declared), None);
    }
}

/// **The two arcs of a loop between one pair of ends are two edges**: each
/// is its own copy, and beside the other's.
fn the_two_arcs_of_a_loop_are_beside_each_other(([out, shared], declared): &Crossed) {
    let at = &on_the_loop()[..1];
    let ((out, os), (shared, ss)) = (cut_at(out, at), cut_at(shared, at));
    let (out, shared) = (&out, &shared);
    for &o in &os {
        for &s in &ss {
            let own = (middle(out, o) - middle(shared, s)).norm() < 1e-3;
            let want = if own { Arcs::Same } else { Arcs::Beside };
            assert_eq!(arcs((out, o), (shared, s), declared), Some(want));
        }
    }
}

/// **Two parts of a loop that share one end say nothing of each other**: each
/// is its own copy alone, and none is the whole loop.
fn two_parts_of_a_loop_that_share_one_end_are_not_read(([out, shared], declared): &Crossed) {
    let [whole] = away(shared)[..] else {
        panic!("one loop at x < 0");
    };
    let at = &on_the_loop();
    let ((out, os), (cut, ss)) = (cut_at(out, at), cut_at(shared, at));
    let (out, cut) = (&out, &cut);
    for &o in &os {
        assert_eq!(arcs((out, o), (shared, whole), declared), None);
        for &s in &ss {
            let own = (middle(out, o) - middle(cut, s)).norm() < 1e-3;
            let want = own.then_some(Arcs::Same);
            assert_eq!(arcs((out, o), (cut, s), declared), want);
        }
    }
}

/// **An edge that ends at a node of its section is on no one arc there**, so
/// the record says nothing of it. The solid that two equal cylinders share
/// has its four edges between the section's two nodes.
#[test]
fn an_edge_that_ends_at_a_node_is_not_read() {
    let body = finished("the bicylinder", bicylinder(true), tol());
    let declared = glued(&body, &body);
    let all = cuts(&body);
    assert_eq!(all.len(), 4);
    for &a in &all {
        for &b in &all {
            assert_eq!(arcs((&body, a), (&body, b), &declared), None);
        }
    }
}

/// A body of one edge: `t0` to `t1` along the first ellipse of two equal
/// cylinders ([`crate::node_lens::pair`]), with one vertex where that is a
/// whole turn.
fn along_the_ellipse((t0, t1): (f64, f64)) -> (Body<f64>, EdgeKey) {
    use crate::construction::{FaceSurface, MefSite, MevSite};
    let (sa, _, ellipse, _) = crate::node_lens::pair();
    // The edge is stated as its own plane's cut of the one cylinder: no edge is
    // certified as the two cylinders' section past a node of it.
    let [p, q, r] = [0.0, 1.0, 2.0].map(|t| ellipse.eval(t));
    let own_plane = geom::Surface::Plane {
        frame: geom::Frame::new(p, (q - p).cross(r - p).normalize(), (q - p).normalize()),
    };
    let along = geom_brep::FaceSense::ALONG;
    let mut body = Body::new();
    let seed = body.mvfs(ellipse.eval(t0), along).unwrap();
    let on_a = FaceSurface::New {
        surface: sa,
        sense: along,
    };
    let ka = body.set_face_surface(seed.face, on_a).unwrap();
    let pair = geom_brep::SurfacePair::new(ka, body.add_surface(own_plane));
    let spec = crate::node_lens::arc(pair, &ellipse, (t0, t1));
    let r#loop = seed.r#loop;
    if t1 - t0 == core::f64::consts::TAU {
        let on_a = FaceSurface::Shared {
            key: ka,
            sense: along,
        };
        body.mef(MefSite::Lone { r#loop }, spec, on_a, tol())
            .unwrap();
    } else {
        body.mev(MevSite::Lone { r#loop }, ellipse.eval(t1), spec, tol())
            .unwrap();
    }
    let edge = body.edges().next().unwrap().0;
    (body, edge)
}

/// **Only an edge that runs from its one foot to its other along one component
/// has an arc.** The section of two equal cylinders is two ellipses that cross
/// at two nodes, so it has four components, and the first ellipse holds two of
/// them, about its parameters `0` and `π`. An edge of it that passes a node has
/// none, though both of its ends are on one component, and neither has one that
/// ends off the section.
#[test]
fn an_edge_has_an_arc_only_along_one_component() {
    use core::f64::consts::{PI, TAU};
    let lens = finished("the bicylinder", bicylinder(true), tol());
    let declared = glued(&lens, &lens);
    fn cut(body: &Body<f64>, edge: EdgeKey) -> Cut<'_, f64> {
        Cut {
            body,
            operand: Operand::A,
            edge,
        }
    }
    let own = cuts(&lens)[0];
    let other = Cut {
        operand: Operand::B,
        ..cut(&lens, own)
    };
    let record = Crosswise::of(cut(&lens, own), other, &declared).unwrap();
    let section = record.unwrap().section().unwrap();
    assert_eq!(section.components().len(), 4);
    let arc = |body: &Body<f64>, edge| super::arc(section, cut(body, edge), band()).unwrap();
    let mut on = Vec::new();
    for middle in [0.0, PI] {
        let (body, edge) = along_the_ellipse((middle - 0.3, middle + 0.3));
        on.push(arc(&body, edge).expect("it passes no node").component);
    }
    assert_ne!(on[0], on[1]);
    for (what, span) in [
        (
            "past both nodes, back to its own component",
            (0.3, TAU - 0.3),
        ),
        ("the whole ellipse, with one vertex", (0.3, TAU + 0.3)),
        ("past one node, onto the other component", (0.3, PI)),
        ("past the other node, back from it", (PI, TAU + 0.3)),
    ] {
        let (body, edge) = along_the_ellipse(span);
        assert!(arc(&body, edge).is_none(), "{what}");
    }
    let drum = seamed_drum(0.4, 4.0, tol());
    for (edge, _) in drum.edges() {
        assert!(arc(&drum, edge).is_none(), "off both cylinders: {edge:?}");
    }
}

/// **Two edges whose faces are not glued crosswise have no record**: the
/// edge at a wall's end is cut by the wall and the cap, and no cap is on the
/// rod's wall.
fn two_edges_of_other_pairs_have_no_record(([out, shared], declared): &Crossed) {
    let cut = |body, operand, edge| Cut {
        body,
        operand,
        edge,
    };
    let round = cuts(out);
    let [s] = away(shared)[..] else {
        panic!("one loop at x < 0");
    };
    let mut others = 0;
    for (e, _) in out.edges().filter(|(e, _)| !round.contains(e)) {
        let record = Crosswise::of(
            cut(out, Operand::A, e),
            cut(shared, Operand::B, s),
            declared,
        );
        assert!(record.unwrap().is_none(), "{e:?}");
        others += 1;
    }
    assert!(others >= 4, "the caps' rims and the walls' seams: {others}");
}

/// **An edge that is one of the boundary's own is known past one left
/// undecided**, in either order. Where none is, the undecided one refuses,
/// and where all are decided the edges beside it are told from the rest.
#[test]
fn an_edge_of_the_boundary_is_known_past_an_undecided_one() {
    let edges = ['e', 'f', 'g'];
    let undecided = || {
        let off = Vec3::new(3.0 * tol().eps(), 0.0, 0.0);
        let pair = (Point3::origin(), Point3::origin() + off);
        let read = super::ends_apart([pair], band()).unwrap_err();
        crate::boolean::refusal_routes::AskedReading::of_one_cuts_end(read).raise()
    };
    let read = |at: char, then: Option<Arcs>| {
        move |&edge: &char| match edge {
            _ if edge == at => Err(undecided()),
            'f' => Ok(then),
            _ => Ok(None),
        }
    };
    for at in ['e', 'g'] {
        assert_eq!(
            own_or_beside(&edges, read(at, Some(Arcs::Same))).unwrap(),
            None
        );
        for then in [None, Some(Arcs::Beside)] {
            let got = own_or_beside(&edges, read(at, then));
            assert!(matches!(got, Err(BooleanError::Escalated(_))), "{got:?}");
        }
    }
    let decided = |&edge: &char| Ok((edge == 'f').then_some(Arcs::Beside));
    assert_eq!(own_or_beside(&edges, decided).unwrap(), Some(vec![&'f']));
}

/// Where an end of an edge is, and the unit direction that it leaves along.
fn leaves(body: &Body<f64>, edge: EdgeKey, from: SpanEnd) -> (Point3<f64>, Vec3<f64>) {
    let curve = body.proven_edge(edge).certified().unwrap();
    let ((t0, t1), (away, home)) = (curve.params(), curve.walk_tangents(true));
    let (t, way) = match from {
        SpanEnd::Start => (t0, away),
        SpanEnd::Stop => (t1, -home),
    };
    (curve.carrier().eval(t), way.normalize())
}

/// `edge` as the bound of a corner at its end `from`.
fn bound_at(body: &Body<f64>, edge: EdgeKey, from: SpanEnd) -> BoundCurve<f64, PartnerFace> {
    let curve = body.proven_edge(edge).certified().unwrap();
    BoundCurve {
        edge: Some(edge),
        carrier: curve.carrier().clone(),
        params: curve.params(),
        from,
        recorded: Vec::new(),
        rims: Vec::new(),
    }
}

/// Every two bounds that `os` and `ss` leave one corner by are along each other
/// where they head one way, and are not where one runs on from the other:
/// how many of each, and how many of the first go on to other far ends, which
/// are no one edge ([`one_edge`]).
fn one_corner(
    (out, os): (&Body<f64>, &[EdgeKey]),
    (shared, ss): (&Body<f64>, &[EdgeKey]),
    declared: &GluedPairs<f64>,
) -> [usize; 3] {
    let mut seen = [0; 3];
    let ends = |of: &[EdgeKey]| -> Vec<_> {
        let both = |&e: &EdgeKey| [(e, SpanEnd::Start), (e, SpanEnd::Stop)];
        of.iter().flat_map(both).collect()
    };
    for &(o, from_o) in &ends(os) {
        for &(s, from_s) in &ends(ss) {
            let ((p, u), (q, v)) = (leaves(out, o, from_o), leaves(shared, s, from_s));
            if (p - q).norm() > 1e-3 {
                continue;
            }
            let cut = |body, operand, edge| Cut {
                body,
                operand,
                edge,
            };
            let (x, y) = (cut(out, Operand::A, o), cut(shared, Operand::B, s));
            let alike = |x, y| {
                let edges = BoundsOnOne::of(x, y, declared).unwrap().unwrap();
                edges.alike(band()).unwrap()
            };
            let one = u.dot(v) > 0.0;
            assert!(u.dot(v).abs() > 0.99, "one line: {u:?}, {v:?}");
            assert_eq!(alike((x, from_o), (y, from_s)), Some(one));
            assert_eq!(alike((y, from_s), (x, from_o)), Some(one), "swapped");
            seen[usize::from(!one)] += 1;
            let far = |body, edge, from| {
                let other = match from {
                    SpanEnd::Start => SpanEnd::Stop,
                    SpanEnd::Stop => SpanEnd::Start,
                };
                leaves(body, edge, other).0
            };
            if one && (far(out, o, from_o) - far(shared, s, from_s)).norm() > 1e-3 {
                let (x, y) = (bound_at(out, o, from_o), bound_at(shared, s, from_s));
                assert!(matches!(one_edge(&x, &y, band()), Ok(OneEdge::Not(_))));
                seen[2] += 1;
            }
        }
    }
    seen
}

/// **Two bounds on one curve leave a corner along each other where they head
/// one way, and not where they head opposite ways**: the two ways round a loop
/// with one vertex; the two arcs of a loop at each of its two vertices; and two
/// arcs that share one end alone. Those are two edges, and leave the corner along
/// each other all the same, so the record speaks where [`one_edge`] does not.
fn bounds_on_one_curve_are_told_by_the_way_they_head(([out, shared], declared): &Crossed) {
    let whole = [away(out), away(shared)];
    let seen = one_corner((out, &whole[0]), (shared, &whole[1]), declared);
    assert_eq!(seen, [2, 2, 0], "the whole loop");
    let at = on_the_loop();
    let (halves, thirds) = (cut_at(out, &at[..1]), cut_at(shared, &at));
    let twice = cut_at(shared, &at[..1]);
    let seen = one_corner((&halves.0, &halves.1), (&twice.0, &twice.1), declared);
    assert_eq!(seen, [4, 4, 0], "two arcs against the same two");
    let seen = one_corner((&halves.0, &halves.1), (&thirds.0, &thirds.1), declared);
    assert_eq!(seen, [4, 4, 2], "two arcs against three");
    // Of the section's two loops, neither says anything of the other's bounds.
    let mut far = cuts(out);
    far.retain(|e| !whole[0].contains(e));
    for e in far {
        let cut = |body, operand, edge| Cut {
            body,
            operand,
            edge,
        };
        for from in [SpanEnd::Start, SpanEnd::Stop] {
            let x = (cut(out, Operand::A, e), from);
            let y = (cut(shared, Operand::B, whole[1][0]), SpanEnd::Start);
            let edges = BoundsOnOne::of(x, y, declared).unwrap().unwrap();
            assert_eq!(edges.alike(band()).unwrap(), None);
        }
    }
}

/// **Two bounds that the record puts along each other are one ray of their
/// corners**, though their directions part by three zeros of the band: two
/// corners between them are one region where their other bounds are one, and
/// touch where they lie either side of it. Measured, each reading is in the
/// band and refuses.
fn a_corner_takes_the_record_before_its_directions(([out, shared], declared): &Crossed) {
    let (&[o], &[s]) = (&away(out)[..], &away(shared)[..]) else {
        panic!("one loop each at x < 0");
    };
    let cut = |body, operand, edge| Cut {
        body,
        operand,
        edge,
    };
    let along = || {
        let pairs = [SpanEnd::Start, SpanEnd::Stop].map(|from| {
            let x = (cut(out, Operand::A, o), SpanEnd::Start);
            let y = (cut(shared, Operand::B, s), from);
            BoundsOnOne::of(x, y, declared).unwrap().unwrap()
        });
        let mut pairs = pairs.into_iter();
        pairs.find(|edges| edges.alike(band()).unwrap() == Some(true))
    };
    let (x, y, z) = (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z());
    let above = sector(x, y, z);
    for lean in [3.0, -3.0] {
        let leaning = Vec3::new(1.0, lean * band().zero(), 0.0).normalize();
        let (again, below) = (sector(leaning, y, z), sector(-y, leaning, z));
        for (other, at, want) in [
            (&again, 0, BoundsOverlap::Overlap),
            (&below, 1, BoundsOverlap::Touch),
        ] {
            let measured = bounds_overlap(&above, other, &Shared::default(), band());
            assert!(
                matches!(measured, Err(BooleanError::Escalated(_))),
                "{want:?}: {measured:?}"
            );
            let mut held = Shared::default();
            held[0][at] = along();
            let read = bounds_overlap(&above, other, &held, band()).unwrap();
            assert_eq!(read, want);
        }
    }
}

/// Where the edges of two operations on one pair stand to each other.
#[test]
fn two_operations_edges_on_one_section() {
    let crossed = crossed();
    a_whole_loop_is_itself_and_beside_the_other(&crossed);
    the_two_arcs_of_a_loop_are_beside_each_other(&crossed);
    two_parts_of_a_loop_that_share_one_end_are_not_read(&crossed);
    two_edges_of_other_pairs_have_no_record(&crossed);
    bounds_on_one_curve_are_told_by_the_way_they_head(&crossed);
    a_corner_takes_the_record_before_its_directions(&crossed);
}
