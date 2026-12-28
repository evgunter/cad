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

/// Whether `x` is `want` to a thousandth.
fn about<T: Decide>(x: T, want: f64) -> bool {
    let band = Band::new(1e-3, 1e-2).unwrap();
    let off = geom_core::Margin::of(x - T::from_f64(want));
    crate::validate::decide(super::TiedVertexRead::Ray, off, band) == Ok(geom_core::Sign::Zero)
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

/// No offset from the touch.
const HERE: [f64; 3] = [0.0; 3];

/// **The unit drum and a drum of radius `r` standing on its top plane, the
/// two rims touching at `(1, 0, 1)`**, the vertex of each: inside the unit
/// circle, or `outside` it. The second is moved by `off` from there.
fn drums<T: Decide + crate::AtRestPolicy>(
    r: f64,
    outside: bool,
    off: [f64; 3],
) -> (Body<T>, [VertexKey; 2]) {
    let c = T::from_f64;
    let (turn, x) = if outside {
        (core::f64::consts::PI, 1.0 + r)
    } else {
        (0.0, 1.0 - r)
    };
    let to = Affine3::translation(Vec3::new(c(x + off[0]), c(off[1]), c(1.0 + off[2])));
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
    let (body, [_, w]) = drums::<f64>(r, false, HERE);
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
/// from the first vertex's edge to the second's, and each edge's end the one it
/// leaves along the ray. At both scalars. Red if a ray is lost, a vertex left
/// out, the parting's order turned, or an end taken for the other.
#[test]
fn two_rims_tangent_at_a_recorded_pair_are_tied() {
    fn at<T: Decide + crate::AtRestPolicy>(what: &str) {
        for (outside, parts) in [(false, -1.0), (true, 3.0)] {
            let (body, [v, w]) = drums::<T>(0.5, outside, HERE);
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
                    for (edge, start) in t.edges().into_iter().zip(t.from_start()) {
                        let leaves = body.half_edges.keys().find_map(|he| {
                            leaving(&body, he).filter(|s| s.edge == edge && s.plus == start)
                        });
                        let along = leaves.unwrap().dir.dot(t.ray());
                        let ahead = crate::validate::decide(
                            super::TiedVertexRead::Ray,
                            geom_core::Margin::of(along),
                            band(),
                        );
                        assert_eq!(ahead, Ok(geom_core::Sign::Positive), "{what}: its end");
                    }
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
/// keeps none, 1.05 of it does, and equal circles, one locus, keep none. The
/// second moved by nine tenths of the band's zero, along the parting either
/// way, along the ray and off both rims' plane: a sagitta past the escalation
/// by nine tenths of that distance keeps none, and by eleven tenths does. Red
/// if the parting's size is not decided, or the distance is dropped, helps
/// the reading, or is counted at another size.
#[test]
fn a_parting_not_decided_past_the_vertices_distance_keeps_no_tie() {
    let past = band().escalate();
    let half = arm(1.0).powi(2) / 2.0;
    let kept = |sagitta: f64, off: [f64; 3]| {
        let (body, pair) = drums::<f64>(1.0 / (1.0 + sagitta / half), false, off);
        !ties_across(&body, &[pair], band()).is_empty()
    };
    for (what, sagitta, want) in [
        ("equal", 0.0, false),
        ("in band", 0.8 * past, false),
        ("past it", 1.05 * past, true),
    ] {
        assert_eq!(kept(sagitta, HERE), want, "{what}");
    }
    let gap = 0.9 * band().zero();
    for off in [
        [gap, 0.0, 0.0],
        [-gap, 0.0, 0.0],
        [0.0, gap, 0.0],
        [0.0, 0.0, gap],
    ] {
        assert!(!kept(past + 0.9 * gap, off), "{off:?}: nine tenths of it");
        assert!(kept(past + 1.1 * gap, off), "{off:?}: eleven tenths of it");
    }
}

/// **Which vertices are read as one** ([`crate::clearance::vertex_classes`]):
/// three drums on one touch, the inner two each recorded with the unit drum's
/// vertex, are tied inner to inner too; so are they where one is recorded and
/// the other stands on its point key. A pair recorded either way round is one
/// pair. Two vertices a chain joins further apart than the band's escalation,
/// each link within the zero, are not read, though their neighbours are. Red
/// if a chain or a point key is not followed, or its distance is not decided.
#[test]
fn every_two_vertices_a_record_makes_one_are_read() {
    let half = |r: f64, off: [f64; 3]| {
        placed(
            &seamless_drum::<f64>(r, 1.0, tol()),
            &Affine3::translation(Vec3::new(1.0 - r + off[0], off[1], 1.0 + off[2])),
        )
    };
    // The unit drum's vertex, then the parts' in turn.
    let stack = |parts: &[Body<f64>]| {
        let mut body = seamless_drum::<f64>(1.0, 1.0, tol());
        let mut at = vec![];
        let top = |body: &Body<f64>, seen: &[VertexKey]| {
            body.vertex_points()
                .find(|&(v, p)| !seen.contains(&v) && about(p.z, 1.0))
                .map(|(v, _)| v)
                .unwrap()
        };
        at.push(top(&body, &at));
        for part in parts {
            body = joined(body, part);
            at.push(top(&body, &at));
        }
        (body, at)
    };
    let tied = |body: &Body<f64>, pairs: &[[VertexKey; 2]], v: VertexKey, w: VertexKey| {
        let rims = [v, w].map(|u| side(body, u).edge);
        ties_across(body, pairs, band()).get(v).map_or(0, |ties| {
            ties.iter()
                .filter(|t| rims.iter().all(|r| t.edges().contains(r)))
                .count()
        })
    };
    let (body, at) = stack(&[half(0.5, HERE), half(0.25, HERE)]);
    let [u, v, w] = [at[0], at[1], at[2]];
    for pairs in [[[u, v], [u, w]], [[v, u], [w, u]], [[u, v], [v, w]]] {
        for (a, b) in [(u, v), (u, w), (v, w)] {
            assert_eq!(
                tied(&body, &pairs, a, b),
                2,
                "a chain {pairs:?}: {a:?} {b:?}"
            );
        }
    }
    assert_eq!(tied(&body, &[[u, v]], v, w), 0, "no record of the third");
    let mut keyed = body.clone();
    keyed.vertices[w].point = keyed.vertices[v].point;
    for (a, b) in [(u, v), (u, w), (v, w)] {
        assert_eq!(
            tied(&keyed, &[[u, v]], a, b),
            2,
            "by a point key: {a:?} {b:?}"
        );
    }

    let step = 0.9 * band().zero();
    let steps: Vec<Body<f64>> = (1..=12)
        .map(|k| half(0.5 - 0.01 * f64::from(k), [0.0, 0.0, step * f64::from(k)]))
        .collect();
    let (body, at) = stack(&steps);
    let chain: Vec<[VertexKey; 2]> = at.windows(2).map(|w| [w[0], w[1]]).collect();
    assert_eq!(tied(&body, &chain, at[0], at[1]), 2, "one step");
    assert_eq!(tied(&body, &chain, at[0], at[12]), 0, "the whole chain");
}

/// **Two sides that leave the pair at an angle are no tie**, and no pair
/// reads nothing: a drum's rim against the unit one, turned a quarter turn
/// about the touch in their plane. Red if the rays are not read.
#[test]
fn two_rims_crossing_at_a_recorded_pair_are_not_tied() {
    let (body, pair) = drums::<f64>(0.5, false, HERE);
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
    let at = at_touch(&crossed, [1.0, 0.0, 1.0]);
    assert!(ties_across(&crossed, &[at], band()).is_empty());
    assert!(
        !ties_across(&body, &[pair], band()).is_empty(),
        "the control"
    );
    assert!(ties_across(&body, &[], band()).is_empty(), "no record");
}

/// **Two open edges tied at both ends are a lune, and keep no tie**: two
/// arcs a metre long from the origin, their curvatures apart by a sagitta
/// just past the band's escalation at the arm, the second's ray turned back
/// so that their far ends stand within the band's zero. Tied at the near
/// end alone the parting reads and is kept; tied at both, the arcs stand
/// apart by a quarter of it at most, and it is not: by one record either way
/// round, by one point key, or through a third vertex. Red if the far ends
/// are not asked, or not by the question's own classes.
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
    for far in [far, [far[1], far[0]]] {
        assert_eq!(count(&[near, far]), 0, "tied at both");
    }
    let mut keyed = body.clone();
    keyed.vertices[far[1]].point = keyed.vertices[far[0]].point;
    let kept = ties_across(&keyed, &[near], band());
    assert!(
        kept.get(near[0]).is_none_or(|t| arcs(t) == 0),
        "far ends on one point key"
    );
    let post = seamless_drum::<f64>(0.25, 1.0, tol());
    let end = body.points[body.vertices[far[0]].point];
    let to = Affine3::translation(Vec3::new(end.x - 0.25, end.y, end.z));
    let before: Vec<VertexKey> = body.vertices.keys().collect();
    let between = joined(body.clone(), &placed(&post, &to));
    let u = between
        .vertex_points()
        .find(|&(u, p)| !before.contains(&u) && about(p.z, 0.0))
        .map(|(u, _)| u)
        .unwrap();
    let kept = ties_across(&between, &[near, [far[0], u], [u, far[1]]], band());
    assert!(
        kept.get(near[0]).is_none_or(|t| arcs(t) == 0),
        "far ends joined through a third vertex"
    );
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

/// What the at-rest question answers of the faces `a` and `b` of `body`'s
/// one solid, over [`facts`]: on the gate's own budgets with the ties across
/// the pairs, and with none on `CONTROL`.
fn asked(
    body: &Body<f64>,
    pairs: &[[VertexKey; 2]],
    read: bool,
    faces: (FaceKey, FaceKey),
) -> crate::clearance::Embedding {
    walked(body, pairs, read, faces).verdict
}

/// [`asked`], with what the walk spent.
fn walked(
    body: &Body<f64>,
    pairs: &[[VertexKey; 2]],
    read: bool,
    faces: (FaceKey, FaceKey),
) -> crate::clearance::EmbeddingReport {
    let budgets = if read {
        crate::clearance::GATE_BUDGETS
    } else {
        CONTROL
    };
    walked_over(body, facts(body, pairs, read), faces, budgets)
}

/// [`walked`] over the facts and on the budgets given.
fn walked_over(
    body: &Body<f64>,
    facts: crate::Tier3Facts<f64>,
    (a, b): (FaceKey, FaceKey),
    budgets: crate::clearance::Budgets,
) -> crate::clearance::EmbeddingReport {
    let of = crate::Geometric::new(body, std::sync::Arc::new(facts));
    let solid = body.solids().map(|(s, _)| s).next().unwrap();
    let faces = body.faces_of_solid(solid).unwrap();
    crate::clearance::embedded_at_rest(
        &of,
        faces,
        crate::clearance::Asked::These([(a.min(b), a.max(b))].into()),
        band(),
        budgets,
    )
}

/// What a pair with no tie is asked on: ten times the cell pairs any of the
/// tied pairs here embeds in. On the gate's own it refuses as well, at
/// thousands, a minute's walk at 1e-6.
const CONTROL: crate::clearance::Budgets = crate::clearance::Budgets {
    max_cell_pairs: 512,
    ..crate::clearance::GATE_BUDGETS
};

/// The flat and the round face the rim at `v` lies on.
fn beside(body: &Body<f64>, v: VertexKey) -> [FaceKey; 2] {
    let he = side(body, v).he;
    let mate = crate::validate::mate(body, he).unwrap();
    let mut faces = [he, mate].map(|he| body.face_of_half_edge(he).unwrap());
    let round = |f| {
        matches!(
            body.proven_face(f).surface(),
            Ok(geom::Surface::Cylinder { .. })
        )
    };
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
    let (body, pair) = drums::<f64>(0.5, false, HERE);
    let held = facts(&body, &[pair], true);
    let turn = Affine3::rotation_about_axis(
        Point3::new(0.3, -0.2, 0.5),
        Vec3::new(1.0, 2.0, 3.0).normalize(),
        0.7,
    );
    let mirror =
        crate::Reflection::across(Point3::new(0.1, 0.2, 0.3), Vec3::new(2.0, -1.0, 0.5), tol())
            .unwrap();
    let mirrored = crate::mirror_body(&body, &mirror, tol()).unwrap();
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
                    let (way, same) = if tie.sides() == [a, b] {
                        (1.0, [0, 1])
                    } else if tie.sides() == [b, a] {
                        (-1.0, [1, 0])
                    } else {
                        return false;
                    };
                    let near = |p: Vec3<f64>, q: Vec3<f64>| (p - q).norm() < 1e-9;
                    same.map(|k| t.edges()[k]) == tie.edges()
                        && same.map(|k| t.from_start()[k]) == tie.from_start()
                        && near(t.ray(), tie.ray())
                        && near(t.parting(), tie.parting() * way)
                        && near(t.parting_dir(), tie.parting_dir() * way)
                });
                assert!(same, "{what}: {tie:?} is read of the image: {:?}", read[v]);
            }
        }
    }
}

/// **The ties across a pair with a point key each are its record's**: tier 3′
/// reads them of a confirmed vertex pair, and none where the record is gone or
/// held on its citation. Red if two such vertices are read as one by their
/// place alone.
#[test]
fn a_record_dropped_drops_its_ties() {
    let (body, [v, w]) = drums::<f64>(0.5, false, HERE);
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
    let (body, pair) = drums::<f64>(0.5, false, HERE);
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
    let (body, pair) = drums::<f64>(0.5, false, HERE);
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
/// standing on `z = 1`, the drum running on past `x = 1`, moved by `off`.
fn on_its_side(r: f64, off: [f64; 3]) -> (Body<f64>, [VertexKey; 2]) {
    let turn = Affine3::rotation_about_axis(
        Point3::origin(),
        Vec3::unit_y(),
        core::f64::consts::FRAC_PI_2,
    );
    let to = Affine3::translation(Vec3::new(1.0 + off[0], off[1], 1.0 + r + off[2]));
    let part = placed(&placed(&seamless_drum::<f64>(r, 1.0, tol()), &turn), &to);
    let body = joined(seamless_drum::<f64>(1.0, 1.0, tol()), &part);
    let at = at_touch(&body, [1.0, 0.0, 1.0]);
    (body, at)
}

/// **The question reads a tie across a record as one at a vertex**: a drum
/// touching the unit drum's rim at a recorded pair, on its side
/// ([`on_its_side`]) or standing inside or outside the unit circle
/// ([`drums`]). Each pair of faces named here is tangent at the touch, or in
/// one plane with rims that are, so only order two parts it, and that is
/// held to the tie: tied across, each is embedded on the gate's budgets;
/// with no tie across, none is in ten times the cells. Red if a reader of ties
/// passes over one across a record.
#[test]
fn faces_tangent_at_a_recorded_pair_are_embedded_by_their_tie() {
    let embedded = |got| matches!(got, crate::clearance::Embedding::Embedded);
    let on_side = on_its_side(0.5, HERE);
    let (inside, outside) = (
        drums::<f64>(0.5, false, HERE),
        drums::<f64>(0.5, true, HERE),
    );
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
        let got = asked(body, &[*pair], false, pair_of);
        assert!(!embedded(got.clone()), "{what}, no tie: {got:?}");
    }
}

/// **A tie across two vertices apart is read as at one**: the drum on its
/// side ([`on_its_side`]), its end's plane and the unit drum's top, with the
/// second vertex moved by nine tenths of the band's zero along the parting
/// either way, along the ray and across both, is embedded by its tie; the
/// rims then cross beside the touch where it moved down, no deeper than that.
/// Moved past the zero by a tenth, no tie is kept and it is not. Red if a
/// tie's two sides are asked to start at one point, or a distance past the
/// band is taken.
#[test]
fn a_tie_across_two_vertices_apart_is_read_within_the_band() {
    for (by, embeds) in [(0.9, true), (1.1, false)] {
        let by = by * band().zero();
        for off in [
            [0.0, 0.0, by],
            [0.0, 0.0, -by],
            [0.0, by, 0.0],
            [by, 0.0, 0.0],
        ] {
            let (body, pair) = on_its_side(0.5, off);
            let [[top, _], [end, _]] = pair.map(|v| beside(&body, v));
            let tied = !ties_across(&body, &[pair], band()).is_empty();
            assert_eq!(tied, embeds, "{off:?}: a tie");
            let got = asked(&body, &[pair], true, (top, end));
            assert_eq!(
                matches!(got, crate::clearance::Embedding::Embedded),
                embeds,
                "{off:?}: {got:?}"
            );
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
        let (body, pair) = drums::<f64>(r, false, HERE);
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

/// `body` with `w` moved onto `v`'s point key, and its own point gone.
fn on_one_key(mut body: Body<f64>, v: VertexKey, w: VertexKey) -> Body<f64> {
    let onto = body.vertices[v].point;
    let left = core::mem::replace(&mut body.vertices[w].point, onto);
    body.points.remove(left);
    body
}

/// Tier 3′'s ties of `body` with no record.
fn unrecorded(body: &Body<f64>) -> crate::rest_facts::RecordTies<f64> {
    crate::census::self_ties(body, &Default::default(), false, band()).ties
}

/// The unit drum, one of radius a half standing on it inside its rim, and a
/// third of radius `r` standing beside that one, inside the rim or `outside`
/// it: three rims touching at `(1, 0, 1)`, their vertices, in that order, on
/// one point key.
fn three_drums(r: f64, outside: bool) -> (Body<f64>, [VertexKey; 3]) {
    let (two, [v, w]) = drums::<f64>(0.5, false, HERE);
    let before: Vec<VertexKey> = two.vertices.keys().collect();
    let (turn, x) = if outside {
        (core::f64::consts::PI, 1.0 + r)
    } else {
        (0.0, 1.0 - r)
    };
    let turned = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), turn);
    let to = Affine3::translation(Vec3::new(x, 0.0, 1.0));
    let part = placed(&placed(&seamless_drum::<f64>(r, 1.0, tol()), &turned), &to);
    let three = joined(two, &part);
    let new = |&(u, p): &(VertexKey, Point3<f64>)| !before.contains(&u) && about(p.z, 1.0);
    let (x, _) = three.vertex_points().find(new).unwrap();
    (on_one_key(on_one_key(three, v, w), v, x), [v, w, x])
}

/// **Two vertices of one solid on one point key are tied as a recorded pair
/// is**, with no record: two drums touching inside, the second's vertex on
/// the first's key, keep the two ties the record's pair keeps, and no tie
/// where each has its own key. With a third drum outside on the same key,
/// each two of the three rims keep their own two ties: the unit rim and the
/// inner part by a metre's curvature, the outer from each the other way. Two
/// solids on one key keep none. Red if a pair is missed or taken twice, a rim
/// is tied to the wrong one, or a pair across two solids is read.
#[test]
fn vertices_on_one_point_key_are_tied_pair_by_pair() {
    let (body, [v, w]) = drums::<f64>(0.5, false, HERE);
    assert!(unrecorded(&body).across.is_empty(), "two keys, no record");
    let body = on_one_key(body, v, w);
    let kept = unrecorded(&body);
    assert!(kept.vertices.is_empty(), "no record is made of it");
    for at in [v, w] {
        assert_eq!(kept.across[at].len(), 2, "one tie a ray");
    }

    let (three, [v, w, x]) = three_drums(0.5, true);
    let kept = unrecorded(&three).across;
    let rim = |u| side(&three, u).edge;
    for (a, b, apart) in [(v, w, -1.0), (v, x, 3.0), (w, x, 4.0)] {
        let of: Vec<f64> = kept[a]
            .iter()
            .filter_map(|t| match t.edges() {
                e if e == [rim(a), rim(b)] => Some(t.parting().x),
                e if e == [rim(b), rim(a)] => Some(-t.parting().x),
                _ => None,
            })
            .collect();
        assert_eq!(of.len(), 2, "one tie a ray: {of:?}");
        assert!(
            of.iter().all(|&x| about(x, apart)),
            "{of:?} against {apart}"
        );
    }

    let mut apart = seamless_drum::<f64>(1.0, 1.0, tol());
    crate::instance::graft_disjoint(
        &mut apart,
        &placed(
            &seamless_drum::<f64>(0.5, 1.0, tol()),
            &Affine3::translation(Vec3::new(0.5, 0.0, 1.0)),
        ),
    )
    .unwrap();
    let [v, w] = at_touch(&apart, [1.0, 0.0, 1.0]);
    let apart = on_one_key(apart, v, w);
    assert!(unrecorded(&apart).across.is_empty(), "two solids");
}

/// **Faces lying on one another at vertices on one point key are not
/// embedded, though every two rims are tied**, on the gate's budgets: a drum of
/// half the unit drum's radius standing on it, whose floor lies on the unit
/// drum's top and whose ties say it lies inside; and, with a third drum of
/// radius `0.8` inside the rim, the two parts' floors. Red if either pair of
/// faces certifies.
#[test]
fn faces_lying_on_one_another_at_one_point_key_are_not_embedded() {
    let (two, [v, w]) = drums::<f64>(0.5, false, HERE);
    let two = on_one_key(two, v, w);
    let (three, [_, a, b]) = three_drums(0.8, false);
    for (what, body, at, ties_each) in [("inside", two, [v, w], 2), ("three", three, [a, b], 4)] {
        let ties = unrecorded(&body);
        for v in at {
            let kept = ties.across.get(v).map_or(0, Vec::len);
            assert_eq!(kept, ties_each, "{what}: ties");
        }
        let mut facts = crate::Geometric::fixture(&body).facts().clone();
        facts.keep_record_ties(&body, ties, band());
        let [a, b] = at.map(|v| beside(&body, v)[0]);
        let gate = crate::clearance::GATE_BUDGETS;
        let got = walked_over(&body, facts, (a, b), gate).verdict;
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
/// imprint cuts lies under the floor, so only the two are asked. The floor's
/// rim is one closed edge, or `arcs`, two halves that meet at the touch.
fn boss_over_a_rim(
    boss: f64,
    (outside, arcs): (bool, bool),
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
    let mut part = seamless_drum::<f64>(boss, 1.0, tol());
    if arcs {
        let low = |e| {
            let p = part
                .get_vertex(crate::query::edge_ends(&part, e).0)
                .unwrap();
            part.get_point(p.point).unwrap().z == 0.0
        };
        let rim = part.edges().map(|(e, _)| e).find(|&e| low(e)).unwrap();
        part.split_edge(rim, core::f64::consts::PI, tol()).unwrap();
    }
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
/// each ε a row is run at. Red if the side a rim's cylinder reads either face
/// on is taken and not read, or not held to the ties.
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
        let (body, pair, faces) = boss_over_a_rim(boss, (outside, false), map);
        let got = asked(&body, &[pair], true, faces);
        assert_eq!(
            matches!(got, crate::clearance::Embedding::Embedded),
            want,
            "{what}: {got:?}"
        );
    }
}

/// **A disc a little narrower than its hole costs the walk no more than one
/// much narrower** ([`boss_over_a_rim`]): a tenth, a hundredth and a thousandth
/// under the rim, and a hundredth under it with its own rim two arcs that meet
/// at the touch, each embedded in under 300 splits. Between two rims of nearly
/// one bend the gap is that much smaller than the arc beside it, so cells that
/// have to be clear of each other by distance number tens of thousands. Red if
/// the bend is read off the cell's box alone (`Trig::about_axis`), or a
/// pair off the vertex is not read against the cylinder
/// (`injective::beyond_a_rim`).
#[test]
fn a_disc_a_little_narrower_than_its_hole_costs_the_walk_no_more() {
    for (boss, arcs) in [(0.9, false), (0.99, false), (0.999, false), (0.99, true)] {
        let (body, pair, faces) = boss_over_a_rim(boss, (false, arcs), None);
        let got = walked(&body, &[pair], true, faces);
        assert!(
            matches!(got.verdict, crate::clearance::Embedding::Embedded),
            "{boss}, arcs {arcs}: {got:?}"
        );
        assert!(got.receipt.splits < 300, "{boss}, arcs {arcs}: {got:?}");
    }
}

/// A drum of radius `r` whose rim passes `(1, 0, 1)` at its vertex: from there
/// its disc lies along the direction at `disc` degrees in the plane `y = 0`,
/// from `+x` toward `+z`, and its axis a quarter turn on from that, or back
/// where `back`.
fn drum_at_the_touch<T: Decide + crate::AtRestPolicy>(r: f64, disc: f64, back: bool) -> Body<T> {
    let c = T::from_f64;
    let turned = |b: &Body<T>, axis: Vec3<T>, by: f64| {
        placed(
            b,
            &Affine3::rotation_about_axis(Point3::origin(), axis, c(by)),
        )
    };
    // As made: the vertex at `(r, 0, 0)`, the disc along `−x`, the axis `+z`.
    let mut part = seamless_drum::<T>(r, 1.0, tol());
    if !back {
        part = turned(&part, Vec3::unit_x(), core::f64::consts::PI);
    }
    part = placed(
        &part,
        &Affine3::translation(Vec3::new(c(-r), c(0.0), c(0.0))),
    );
    part = turned(&part, Vec3::unit_y(), (180.0 - disc).to_radians());
    placed(
        &part,
        &Affine3::translation(Vec3::new(c(1.0), c(0.0), c(1.0))),
    )
}

/// **A pinch whose two vertices are on one point key is told by its tie**: the
/// unit drum and one of half its radius whose rims are tangent at the vertices,
/// the second's disc lying 7° above the first's plane, away from it. The two
/// are embedded by the tie they keep, and refused at the pinch with its parting
/// reversed or with no tie; a block with the two as cavities, which no record
/// says anything of, finishes. With the second's disc turned back over the
/// first, the two overlap and are not embedded, whatever the tie says. Red if a
/// tie on one point key is not kept or not read, by the question or by the
/// gate, or is read without its sign.
#[test]
fn a_pinch_on_one_point_key_is_told_by_its_tie() {
    let unit = || seamless_drum::<f64>(1.0, 1.0, tol());
    let part = |disc| drum_at_the_touch::<f64>(0.5, disc, false);
    let keyed = |body: Body<f64>| {
        let [v, w] = at_touch(&body, [1.0, 0.0, 1.0]);
        (on_one_key(body, v, w), v)
    };
    let asked = |disc, turn: Option<f64>| {
        let (body, v) = keyed(joined(unit(), &part(disc)));
        let mut ties = unrecorded(&body);
        assert_eq!(ties.across[v].len(), 2, "one tie a ray");
        match turn {
            Some(turn) => ties.across.values_mut().flatten().for_each(|t| {
                t.parting = t.parting * turn;
                t.parting_dir = t.parting_dir * turn;
            }),
            None => ties.across = Default::default(),
        }
        let mut facts = crate::Geometric::fixture(&body).facts().clone();
        facts.keep_record_ties(&body, ties, band());
        let of = crate::Geometric::new(&body, std::sync::Arc::new(facts));
        let solid = body.solids().map(|(s, _)| s).next().unwrap();
        let faces = body.faces_of_solid(solid).unwrap();
        let every = crate::clearance::Asked::Every;
        crate::clearance::embedded_at_rest(&of, faces, every, band(), CONTROL).verdict
    };
    use crate::clearance::{Embedding, EngineRefusal, SharedCell};
    let got = asked(7.0, Some(1.0));
    assert!(matches!(got, Embedding::Embedded), "by its tie: {got:?}");
    for (what, turn) in [("reversed", Some(-1.0)), ("no tie", None)] {
        let got = asked(7.0, turn);
        assert!(
            matches!(
                got,
                Embedding::Refused(EngineRefusal::Uncertified {
                    shared: SharedCell::Vertex(_),
                    ..
                })
            ),
            "{what}: {got:?}"
        );
    }
    for turn in [1.0, -1.0] {
        let got = asked(142.0, Some(turn));
        assert!(
            matches!(got, Embedding::Crosses(_)),
            "overlapping, {turn}: {got:?}"
        );
    }

    let block =
        crate::test_support_fixtures::brick::<f64>((-4.0, 5.0), (-4.0, 4.0), (-4.0, 5.0), tol());
    let hollow = joined(block, &unit().revert().unwrap());
    let (hollow, _) = keyed(joined(hollow, &part(7.0).revert().unwrap()));
    let got = crate::finish(crate::Built::of(hollow), tol());
    assert!(got.is_ok(), "the block: {:?}", got.err());
}
