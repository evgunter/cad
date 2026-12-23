//! **The ties read across two vertices a record ties** ([`ties_across`]):
//! what is kept, what is not, and what the question makes of one.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::{Leaving, TiedVertex, leaving, ties_across};
use crate::body::Body;
use crate::entity::{EdgeKey, FaceKey, VertexKey};
use crate::test_support_fixtures::{arc_cap, seamless_drum};
use geom::Curve3;
use geom_core::interval::Interval;
use geom_core::{Affine3, Band, Decide, Point3, Tol, Vec3};

fn tol() -> Tol {
    Tol::witness()
}

fn band() -> Band {
    Band::linear(tol()).unwrap()
}

/// Whether `x` is `want` to a part in a million.
fn about<T: Decide>(x: T, want: f64) -> bool {
    let band = Band::new(1e-6, 1e-3).unwrap();
    let off = geom_core::Margin::of(x - T::from_f64(want));
    crate::validate::decide("tied_across_rows", off, band) == Ok(geom_core::Sign::Zero)
}

/// `body` moved by `map`, a rigid motion.
fn placed<T: Decide>(body: &Body<T>, map: &Affine3<T>) -> Body<T> {
    crate::transform_rigid(body, &geom_core::test_support::rigid(map, tol())).unwrap()
}

/// `part` grafted into `body`'s one solid, as a shell of it: a pinched
/// solid as a union leaves it, whose two rims keep a vertex each. Asked of
/// the question directly, never finished.
fn joined<T: Decide + geom_brep::ScalarLanes>(mut body: Body<T>, part: &Body<T>) -> Body<T> {
    let keep = body.solids().map(|(s, _)| s).next().unwrap();
    let gone = crate::instance::graft_disjoint(&mut body, part).unwrap();
    for sh in body.solids.remove(gone).unwrap().shells {
        body.shells[sh].solid = keep;
        body.solids[keep].shells.push(sh);
    }
    body.solid_provenance.remove(gone);
    body
}

/// The two vertices nearest `p`, `body`'s own first.
fn at_touch<T: Decide>(body: &Body<T>, p: [f64; 3]) -> [VertexKey; 2] {
    let near = |q: Point3<T>| [q.x, q.y, q.z].into_iter().zip(p).all(|(c, w)| about(c, w));
    let mut at: Vec<VertexKey> = body
        .vertex_points()
        .filter(|&(_, q)| near(q))
        .map(|(v, _)| v)
        .collect();
    at.sort_unstable();
    at.try_into()
        .unwrap_or_else(|c| panic!("one vertex per rim at {p:?}: {c:?}"))
}

/// **The unit drum and a drum of radius `r` standing on its top plane, the
/// two rims touching at `(1, 0, 1)`**, the vertex of each: inside the unit
/// circle, or `outside` it. The second is lifted `lift` off the plane.
fn drums<T: Decide + crate::AtRestPolicy>(
    r: f64,
    outside: bool,
    lift: f64,
) -> (Body<T>, [VertexKey; 2]) {
    let c = T::from_f64;
    let (turn, x) = if outside {
        (core::f64::consts::PI, 1.0 + r)
    } else {
        (0.0, 1.0 - r)
    };
    let to = Affine3::translation(Vec3::new(c(x), c(0.0), c(1.0 + lift)));
    let turned = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), c(turn));
    let part = seamless_drum::<T>(r, 1.0, tol());
    let body = joined(
        seamless_drum::<T>(1.0, 1.0, tol()),
        &placed(&placed(&part, &turned), &to),
    );
    let at = at_touch(&body, [1.0, 0.0, 1.0]);
    (body, at)
}

/// The arm two rims of radius `r` or more leave their vertex at.
fn arm(r: f64) -> f64 {
    let (body, [_, w]) = drums::<f64>(r, false, 0.0);
    side(&body, w).extent.length()
}

/// The side the rim at `v` leaves its start by.
fn side<T: Decide>(body: &Body<T>, v: VertexKey) -> Leaving<T> {
    body.half_edges
        .iter()
        .filter(|(_, h)| h.start == v)
        .filter_map(|(he, _)| leaving(body, he))
        .find(|s| s.plus)
        .unwrap()
}

/// **Two rims tangent at a recorded pair of vertices are tied there as at
/// one vertex**: the unit circle and a circle of radius `1/2` touching it
/// inside, where the second bends a metre's curvature further inward, and
/// outside, where it bends three the other way. Each rim is closed, so two
/// ties are kept, one along each ray, each under both vertices, its parting
/// from the first vertex's edge to the second's. At both scalars. Red if a
/// ray is lost, a vertex left out, or the parting's order turned.
#[test]
fn two_rims_tangent_at_a_recorded_pair_are_tied() {
    fn at<T: Decide + crate::AtRestPolicy>(what: &str) {
        for (outside, parts) in [(false, -1.0), (true, 3.0)] {
            let (body, [v, w]) = drums::<T>(0.5, outside, 0.0);
            let rims = [v, w].map(|v| side(&body, v).edge);
            let kept = ties_across(&body, &[[v, w]], band());
            for at in [v, w] {
                let ties = &kept[at];
                assert_eq!(ties.len(), 2, "{what}, {outside}: one tie a ray");
                for way in [1.0, -1.0] {
                    let along = ties.iter().filter(|t| about(t.ray().y, way)).count();
                    assert_eq!(along, 1, "{what}, {outside}: along {way}");
                }
                for t in ties {
                    assert_eq!(t.edges(), rims, "{what}, {outside}: the first's edge first");
                    assert!(
                        about(t.parting().x, parts),
                        "{what}, {outside}: {:?}",
                        t.parting()
                    );
                    assert!(t.horn().is_none(), "{what}: no one face's corner");
                }
            }
        }
    }
    at::<f64>("f64");
    at::<Interval>("interval");
}

/// **A parting the band does not decide keeps no tie, and the vertices'
/// distance is counted against it.** A circle inside the unit one, its
/// radius a hair less: a sagitta at the arm of 0.8 of the band's escalation
/// keeps none, 1.25 of it does, and equal circles, one locus, keep none.
/// The second lifted by half the escalation's margin over the band's zero,
/// but no more than the zero, the same 1.25 keeps none and one past the
/// escalation by twice the lift does. Red if the parting's size is not
/// decided, or the distance is dropped or helps the reading.
#[test]
fn a_parting_not_decided_past_the_vertices_distance_keeps_no_tie() {
    let past = band().escalate();
    let half = arm(1.0).powi(2) / 2.0;
    let kept = |sagitta: f64, lift: f64| {
        let (body, pair) = drums::<f64>(1.0 / (1.0 + sagitta / half), false, lift);
        !ties_across(&body, &[pair], band()).is_empty()
    };
    let lift = 0.9 * band().zero();
    for (what, sagitta, lift, want) in [
        ("equal", 0.0, 0.0, false),
        ("in band", 0.8 * past, 0.0, false),
        ("past it", 1.05 * past, 0.0, true),
        (
            "past it by less than the lift",
            past + 0.5 * lift,
            lift,
            false,
        ),
        (
            "past it by more than the lift",
            past + 1.5 * lift,
            lift,
            true,
        ),
        ("apart", 1e3 * past, lift, true),
    ] {
        assert_eq!(kept(sagitta, lift), want, "{what}");
    }
}

/// **Two sides that leave the pair at an angle are no tie**, and no pair
/// reads nothing: a drum's rim against the unit one, turned a quarter turn
/// about the touch in their plane. Red if the rays are not read.
#[test]
fn two_rims_crossing_at_a_recorded_pair_are_not_tied() {
    let (body, [v, _]) = drums::<f64>(0.5, false, 0.0);
    let touch = Point3::new(1.0, 0.0, 1.0);
    let quarter = Affine3::rotation_about_axis(touch, Vec3::unit_z(), core::f64::consts::FRAC_PI_2);
    let part = placed(
        &seamless_drum::<f64>(0.5, 1.0, tol()),
        &Affine3::translation(Vec3::new(0.5, 0.0, 1.0)),
    );
    let crossed = joined(
        seamless_drum::<f64>(1.0, 1.0, tol()),
        &placed(&part, &quarter),
    );
    let pair = at_touch(&crossed, [1.0, 0.0, 1.0]);
    assert!(ties_across(&crossed, &[pair], band()).is_empty());
    assert!(ties_across(&body, &[], band()).is_empty(), "no record");
    assert!(!ties_across(&body, &[at_touch(&body, [1.0, 0.0, 1.0])], band()).is_empty());
    assert!(body.vertices.contains_key(v));
}

/// **Two open edges tied at both ends are a lune, and keep no tie**: two
/// arcs a metre long from the origin, their curvatures apart by a sagitta
/// just past the band's escalation at the arm, the second's ray turned back
/// so that their far ends stand within the band's zero. Tied at the near
/// end alone the parting reads and is kept; tied at both, the arcs stand
/// apart by a quarter of it at most, and it is not. Red if the far ends are
/// not asked.
#[test]
fn two_arcs_tied_at_both_ends_keep_no_tie() {
    const BEND: f64 = 1e-2;
    let arc = |kappa: f64, back: f64| {
        let r = 1.0 / kappa;
        let from = -core::f64::consts::FRAC_PI_2 - back;
        let carrier = Curve3::circle(
            Point3::new(r * back.sin(), r * back.cos(), 0.0),
            Vec3::unit_z(),
            geom_core::Size::fixture(r),
            Vec3::unit_x(),
        );
        arc_cap::<f64>(carrier, (from, from + kappa), Vec3::zero(), tol()).0
    };
    let first = arc(BEND, 0.0);
    let start = |body: &Body<f64>| {
        body.vertex_points()
            .find(|(_, p)| (*p - Point3::origin()).norm() < 1e-3)
            .map(|(v, _)| v)
            .unwrap()
    };
    let curved = |body: &Body<f64>| -> Leaving<f64> {
        let v = start(body);
        body.half_edges
            .iter()
            .filter(|(_, h)| h.start == v)
            .filter_map(|(he, _)| leaving(body, he))
            .find(|s| !s.straight)
            .unwrap()
    };
    let arm = curved(&first).extent.length();
    let sagitta = band().escalate() + 0.5 * band().zero();
    let more = 2.0 * sagitta / arm.powi(2);
    // The far ends apart by nine tenths of the zero.
    let back = 0.5 * more - 0.9 * band().zero();
    let body = joined(first, &arc(BEND + more, back));
    let near = at_touch(&body, [0.0, 0.0, 0.0]);
    let far = at_touch(&body, [BEND.sin() / BEND, (1.0 - BEND.cos()) / BEND, 0.0]);
    let arcs = |ties: &[TiedVertex<f64>]| {
        ties.iter()
            .filter(|t| t.edges().iter().all(|&e| !straight(&body, e)))
            .count()
    };
    let count = |pairs: &[[VertexKey; 2]]| {
        ties_across(&body, pairs, band())
            .get(near[0])
            .map_or(0, |t| arcs(t))
    };
    assert_eq!(count(&[near]), 1, "the control: tied at the near end alone");
    assert_eq!(count(&[near, far]), 0, "tied at both");
}

fn straight(body: &Body<f64>, e: EdgeKey) -> bool {
    matches!(
        body.edge(e).unwrap().certified().unwrap().carrier(),
        Curve3::Line(_)
    )
}

/// Tier 3's facts on `body`, never finished, with tier 3′'s of the vertex
/// `pairs` records tie; the ties across them where `read`.
fn facts(body: &Body<f64>, pairs: &[[VertexKey; 2]], read: bool) -> crate::Tier3Facts<f64> {
    let mut facts = crate::Geometric::fixture(body).facts().clone();
    let across = ties_across(body, if read { pairs } else { &[] }, band());
    let ties = crate::rest_facts::RecordTies {
        vertices: pairs.to_vec(),
        across,
        ..Default::default()
    };
    facts.keep_record_ties(body, ties, band());
    facts
}

/// The gate's budgets, cut short: a pair embedded here takes under a
/// thousand splits, and one that is not refuses on these as it does on the
/// gate's own.
const FEW: crate::clearance::Budgets = crate::clearance::Budgets {
    max_cell_pairs: 2048,
    max_decisions: 1 << 21,
    ..crate::clearance::GATE_BUDGETS
};

/// What the at-rest question answers of the faces `a` and `b` of `body`'s
/// one solid, over [`facts`].
fn asked(
    body: &Body<f64>,
    pairs: &[[VertexKey; 2]],
    read: bool,
    (a, b): (FaceKey, FaceKey),
) -> crate::clearance::Embedding {
    let of = crate::Geometric::new(body, std::sync::Arc::new(facts(body, pairs, read)));
    let solid = body.solids().map(|(s, _)| s).next().unwrap();
    let faces = body.faces_of_solid(solid).unwrap();
    crate::clearance::embedded_at_rest(
        &of,
        faces,
        crate::clearance::Asked::These([(a.min(b), a.max(b))].into()),
        band(),
        FEW,
    )
    .verdict
}

/// The flat and the round face the rim at `v` lies on.
fn beside(body: &Body<f64>, v: VertexKey) -> [FaceKey; 2] {
    let he = side(body, v).he;
    let mate = crate::validate::mate(body, he).unwrap();
    let mut faces = [he, mate].map(|he| body.face_of_half_edge(he).unwrap());
    let round = |f| matches!(body.face_surface(f), Ok(geom::Surface::Cylinder { .. }));
    faces.sort_by_key(|&f| round(f));
    assert!(!round(faces[0]) && round(faces[1]));
    faces
}

/// **A kept tie moves with the body, turned and mirrored**: the facts of
/// two drums touching inside, moved, hold at each vertex what is read of the
/// moved body, whichever side is first. Red if a motion leaves the ties
/// across a record where they stood, or a mirror their sides or their order.
#[test]
fn a_tie_across_a_record_moves_with_the_body() {
    let (body, pair) = drums::<f64>(0.5, false, 0.0);
    let held = facts(&body, &[pair], true);
    let turn = Affine3::rotation_about_axis(
        Point3::new(0.3, -0.2, 0.5),
        Vec3::new(1.0, 2.0, 3.0).normalize(),
        0.7,
    );
    let mirror =
        crate::Reflection::across(Point3::new(0.1, 0.2, 0.3), Vec3::new(2.0, -1.0, 0.5), tol())
            .unwrap();
    let mirrored = crate::mirror_body(&body, &mirror).unwrap();
    let reads = [
        ("turned", placed(&body, &turn), held.turned(&turn)),
        (
            "mirrored",
            mirrored,
            held.moved(&body, &mirror.to_affine(), true).unwrap(),
        ),
    ];
    for (what, image, moved) in reads {
        let read = ties_across(&image, &[pair], band());
        for v in pair {
            let moved = &moved.record_ties().across[v];
            assert_eq!(moved.len(), read[v].len(), "{what}: as many ties");
            for tie in moved {
                let same = read[v].iter().any(|t| {
                    let [a, b] = t.sides();
                    let turned = if tie.sides() == [a, b] {
                        1.0
                    } else if tie.sides() == [b, a] {
                        -1.0
                    } else {
                        return false;
                    };
                    (t.ray() - tie.ray()).norm() < 1e-9
                        && (t.parting() - tie.parting() * turned).norm() < 1e-9
                });
                assert!(same, "{what}: {tie:?} is read of the image: {:?}", read[v]);
            }
        }
    }
}

/// **The ties across a pair are its record's**: tier 3′ reads them of a
/// confirmed vertex pair, and none where the record is gone or held on its
/// citation. Red if the reading is of the body and not of its records.
#[test]
fn a_record_dropped_drops_its_ties() {
    let (body, [v, w]) = drums::<f64>(0.5, false, 0.0);
    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
    let read = |records: crate::ContactRecords, held| {
        crate::census::self_ties(&body, &records, held, band())
            .ties
            .across
    };
    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
    let record = || -> crate::ContactRecords {
        [crate::Cited::new(
            // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
            crate::Contact::of(crate::Cell::Vertex(v), crate::Cell::Vertex(w)).unwrap(),
            crate::Cites::decided(0),
        )]
        .into_iter()
        .collect()
    };
    assert_eq!(read(record(), false)[v].len(), 2, "the record's");
    assert!(read(record(), true).is_empty(), "held on its citation");
    assert!(read(Default::default(), false).is_empty(), "dropped");
}

/// **A face with a tie across a record matches none the carry compares it
/// with**, as one with a tie at one vertex does not. Red if the comparison
/// leaves the ties across a record out.
#[test]
fn a_face_with_a_tie_across_a_record_is_not_carried() {
    let (body, pair) = drums::<f64>(0.5, false, 0.0);
    let (tied, untied) = (facts(&body, &[pair], true), facts(&body, &[pair], false));
    let face = body.face_of_half_edge(side(&body, pair[0]).he).unwrap();
    let edges: Vec<EdgeKey> = body.edges().map(|(e, _)| e).collect();
    let vertices: Vec<VertexKey> = body.vertex_points().map(|(v, _)| v).collect();
    let same = |a: &crate::Tier3Facts<f64>, b: &crate::Tier3Facts<f64>| {
        let at = |kept| {
            crate::rest_facts::FaceFacts::of(
                kept,
                face,
                edges.iter().copied(),
                vertices.iter().copied(),
            )
        };
        let edges: Vec<_> = edges.iter().map(|&e| (e, e)).collect();
        let vertices: Vec<_> = vertices.iter().map(|&v| (v, v)).collect();
        at(a).same_as(&at(b), &edges, &vertices)
    };
    assert!(same(&untied, &untied), "the control: no tie on either");
    assert!(!same(&tied, &untied) && !same(&untied, &tied) && !same(&tied, &tied));
}

/// **A face reads the ties across a record that part it from another, and
/// none between two edges of its own**: with one of the two rims, both
/// rays' ties; with both, none. Red if a tie of one face's two edges reaches
/// the readers of its lens or horn.
#[test]
fn a_tie_across_a_record_between_a_faces_own_edges_is_not_read() {
    let (body, pair) = drums::<f64>(0.5, false, 0.0);
    let kept = facts(&body, &[pair], true);
    let rims = pair.map(|v| side(&body, v));
    let face = body.face_of_half_edge(rims[0].he).unwrap();
    let read = |edges: &[EdgeKey]| {
        let of = crate::rest_facts::FaceFacts::of(&kept, face, edges.iter().copied(), pair);
        let edges: Vec<crate::injective::Rim> = edges
            .iter()
            .map(|&key| crate::injective::Rim {
                key,
                ..crate::injective::Rim::bare()
            })
            .collect();
        let at = Point3::new(1.0, 0.0, 1.0).map(<Interval as geom_core::Real>::from_f64);
        let names = (
            &Default::default(),
            &Default::default(),
            &Default::default(),
            &Default::default(),
            &Default::default(),
        );
        crate::injective::Facts::of(&of, &edges, &[(pair[0], at)].into(), names).ties_at(pair[0])
    };
    let [a, b] = rims.map(|r| r.edge);
    assert_eq!(read(&[a]), 2, "one rim");
    assert_eq!(read(&[a, b]), 0, "both rims");
}

/// **A drum on its side on the unit drum's top plane, its rim touching the
/// unit rim at `(1, 0, 1)`**: a circle of radius `r` in the plane `x = 1`,
/// standing on `z = 1`, the drum running on past `x = 1`.
fn on_its_side(r: f64) -> (Body<f64>, [VertexKey; 2]) {
    let turn = Affine3::rotation_about_axis(
        Point3::origin(),
        Vec3::unit_y(),
        core::f64::consts::FRAC_PI_2,
    );
    let to = Affine3::translation(Vec3::new(1.0, 0.0, 1.0 + r));
    let part = placed(&placed(&seamless_drum::<f64>(r, 1.0, tol()), &turn), &to);
    let body = joined(seamless_drum::<f64>(1.0, 1.0, tol()), &part);
    let at = at_touch(&body, [1.0, 0.0, 1.0]);
    (body, at)
}

/// **The question reads a tie across a record as one at a vertex**: a drum
/// touching the unit drum's rim at a recorded pair, on its side
/// ([`on_its_side`]) or standing inside or outside the unit circle
/// ([`drums`]). Each pair of faces named here is tangent at the touch, or in
/// one plane with rims that are, so only order two parts it, and that is held to the tie: tied across, each
/// is embedded; a pair with no tie across is not. Red if a reader of ties
/// passes over one across a record.
#[test]
fn faces_tangent_at_a_recorded_pair_are_embedded_by_their_tie() {
    let embedded = |got| matches!(got, crate::clearance::Embedding::Embedded);
    let on_side = on_its_side(0.5);
    let (inside, outside) = (drums::<f64>(0.5, false, 0.0), drums::<f64>(0.5, true, 0.0));
    let (flat, round) = (0, 1);
    for (what, (body, pair), which) in [
        ("on its side: top and end", &on_side, (flat, flat)),
        ("inside: wall and floor", &inside, (round, flat)),
        ("inside: wall and wall", &inside, (round, round)),
        ("outside: wall and floor", &outside, (round, flat)),
        ("outside: wall and wall", &outside, (round, round)),
        ("outside: top and wall", &outside, (flat, round)),
        ("outside: top and floor", &outside, (flat, flat)),
    ] {
        let faces = pair.map(|v| beside(body, v));
        let pair_of = (faces[0][which.0], faces[1][which.1]);
        let got = asked(body, &[*pair], true, pair_of);
        assert!(embedded(got.clone()), "{what}: {got:?}");
        if which == (flat, flat) {
            let got = asked(body, &[*pair], false, pair_of);
            assert!(!embedded(got.clone()), "{what}, no tie: {got:?}");
        }
    }
}

/// **Faces whose rims curve into each other, or part by less than the band,
/// are not embedded at a recorded pair**: a drum standing inside the unit
/// circle, its floor on the unit drum's top, with a tie that puts its rim
/// inside; and one whose radius is the unit one to within a sagitta in the
/// band, which keeps none. Red if a tie certifies a pair on the side it does
/// not give.
#[test]
fn faces_that_overlap_at_a_recorded_pair_are_not_embedded() {
    let hair = 0.5 * band().escalate() / (arm(1.0).powi(2) / 2.0);
    for (what, r, kept) in [
        ("inside", 0.5, true),
        ("in the band", 1.0 / (1.0 + hair), false),
    ] {
        let (body, pair) = drums::<f64>(r, false, 0.0);
        let ties = ties_across(&body, &[pair], band());
        assert_eq!(!ties.is_empty(), kept, "{what}: a tie");
        let [[top, _], [floor, _]] = pair.map(|v| beside(&body, v));
        let got = asked(&body, &[pair], true, (top, floor));
        assert!(
            !matches!(got, crate::clearance::Embedding::Embedded),
            "{what}: {got:?}"
        );
    }
}

/// **A block with the circle of radius 1 about `(0, 0, 0)` imprinted on its
/// top `z = 0`, and a drum of radius `boss` standing on that plane, the two
/// rims touching at `(1, 0, 0)`**: inside, on the circle's side of it, or
/// `outside`. The body, the pair of vertices there, the block's top outside
/// the circle and the drum's floor: two faces of one plane, clear of each
/// other only where the drum is the narrower and inside. The disc the
/// imprint cuts lies under the floor, so only the two are asked.
fn boss_over_a_rim(
    boss: f64,
    outside: bool,
    map: Option<&Affine3<f64>>,
) -> (Body<f64>, [VertexKey; 2], (FaceKey, FaceKey)) {
    let mut block =
        crate::test_support_fixtures::brick::<f64>((-3.0, 3.0), (-3.0, 3.0), (-1.0, 0.0), tol());
    // The block's top, by its plane's height, and a half-edge of its loop.
    let flat = |f| match block.face_surface(f) {
        Ok(geom::Surface::Plane { frame }) => {
            frame.axis().z.abs() == 1.0 && frame.origin().z == 0.0
        }
        _ => false,
    };
    let (he, top) = block
        .half_edges
        .keys()
        .filter_map(|he| Some((he, block.face_of_half_edge(he)?)))
        .find(|&(_, f)| flat(f))
        .unwrap();
    // The circle runs clockwise from above, so the block's top lies outside
    // it and the disc the last operator mints inside.
    let strut = block
        .mev_line(
            crate::euler::MevSite::Fan { he1: he, he2: he },
            Point3::new(1.0, 0.0, 0.0),
            tol(),
        )
        .unwrap();
    let kill = block.kemr(strut.he_plus, strut.he_minus).unwrap();
    let circle = Curve3::circle(
        Point3::origin(),
        -Vec3::unit_z(),
        geom_core::Size::fixture(1.0),
        Vec3::unit_x(),
    );
    let host = block.get_face(top).unwrap().clone();
    let surface = block.get_surface(host.surface).unwrap().clone();
    block
        .mef(
            crate::euler::MefSite::Lone { r#loop: kill.ring },
            crate::EdgeCurveSpec::arc_of_circle(circle, 0.0, core::f64::consts::TAU).unwrap(),
            crate::euler::FaceSurface::New {
                surface,
                sense: host.sense,
            },
            tol(),
        )
        .unwrap();
    let part = seamless_drum::<f64>(boss, 1.0, tol());
    let turn = if outside { core::f64::consts::PI } else { 0.0 };
    let turned = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), turn);
    let x = if outside { 1.0 + boss } else { 1.0 - boss };
    let to = Affine3::translation(Vec3::new(x, 0.0, 0.0));
    let body = joined(block, &placed(&placed(&part, &turned), &to));
    let pair = at_touch(&body, [1.0, 0.0, 0.0]);
    let [floor, _] = beside(&body, pair[1]);
    let body = map.map_or_else(|| body.clone(), |map| placed(&body, map));
    (body, pair, (top, floor))
}

/// **A disc in the plane of a rim it touches from inside is embedded, and
/// one that overlaps the plane outside the rim is not** ([`boss_over_a_rim`]):
/// narrower than the rim, at rest and turned, against a quarter wider, a
/// thousandth wider, a hair wider or narrower that the band does not tell
/// from it, and a disc outside the rim. In one plane an overlap crosses no
/// surface of either face, so only the sides of the rims tell them apart, at
/// each ε a row is run at. Red if the two faces' sides of a rim's cylinder
/// are not asked to be opposite, or either is taken and not read.
#[test]
fn a_disc_is_embedded_inside_the_rim_it_touches_and_nowhere_else() {
    let turn = Affine3::rotation_about_axis(
        Point3::new(0.3, -0.2, 0.5),
        Vec3::new(1.0, 2.0, 3.0).normalize(),
        0.7,
    );
    let hair = 0.5 * band().escalate() / (arm(1.0).powi(2) / 2.0);
    for (what, boss, outside, map, want) in [
        ("narrower", 0.5, false, None, true),
        ("narrower, turned", 0.5, false, Some(&turn), true),
        ("a quarter wider", 1.25, false, None, false),
        ("a thousandth wider", 1.001, false, None, false),
        ("a hair wider", 1.0 + hair, false, None, false),
        ("a hair narrower", 1.0 - hair, false, None, false),
        ("outside", 0.8, true, None, false),
    ] {
        let (body, pair, faces) = boss_over_a_rim(boss, outside, map);
        let got = asked(&body, &[pair], true, faces);
        assert_eq!(
            matches!(got, crate::clearance::Embedding::Embedded),
            want,
            "{what}: {got:?}"
        );
    }
}
