//! **The ties read across two vertices a record ties** ([`ties_across`]), and
//! at a vertex one ties inside an edge ([`ties_at_feet`]): what is kept, what
//! is not, and what the question makes of one.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::{FootTie, Leaving, TiedVertex, leaving, ties_across, ties_at_feet};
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
    let keyed = on_one_key(crossed, at[0], at[1]);
    assert!(ties_across(&keyed, &[], band()).is_empty(), "on one key");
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
/// are not asked, or not by the question's own classes, or if the body is
/// embedded where nothing states the far ends' meeting.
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
    // The near ends on one key, and nothing says the far ends are one: the tie
    // is kept, and the meeting there is one that no tie states.
    let near_keyed = on_one_key(body.clone(), near[0], near[1]);
    let count_on = |pairs: &[[VertexKey; 2]]| {
        ties_across(&near_keyed, pairs, band())
            .get(near[0])
            .map_or(0, |t| arcs(t))
    };
    assert_eq!(count_on(&[]), 1, "near ends on one point key");
    assert_eq!(count_on(&[far]), 0, "and far ends by a record");
    let kept = std::sync::Arc::new(facts(&near_keyed, &[], true));
    let of = crate::Geometric::new(&near_keyed, kept);
    let solid = near_keyed.solids().map(|(s, _)| s).next().unwrap();
    let faces = near_keyed.faces_of_solid(solid).unwrap();
    let every = crate::clearance::Asked::Every;
    let got = crate::clearance::embedded_at_rest(&of, faces, every, band(), CONTROL).verdict;
    assert!(
        !matches!(got, crate::clearance::Embedding::Embedded),
        "the far ends' meeting is stated by nothing: {got:?}"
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
    facts.keep_record_ties(ties);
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
    let read = |records: crate::ContactRecords, held| {
        crate::census::self_ties(&body, &records, held, band())
            .ties
            .across
    };
    assert_eq!(read(record([v, w]), false)[v].len(), 2, "the record's");
    assert!(
        read(record([v, w]), true).is_empty(),
        "held on its citation"
    );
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
        crate::injective::Facts::of(&of, &edges, &[(pair[0], at)].into(), &Default::default())
            .ties_at(pair[0])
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

/// [`drums`] with the unit drum turned by `turn` first, so that the second's
/// vertex rests inside its rim: the body, that vertex, and the unit rim.
fn resting<T: Decide + crate::AtRestPolicy>(
    r: f64,
    outside: bool,
    off: [f64; 3],
    turn: f64,
) -> (Body<T>, VertexKey, EdgeKey) {
    let spin = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), T::from_f64(turn));
    let unit = placed(&seamless_drum::<T>(1.0, 1.0, tol()), &spin);
    let start = [turn.cos(), turn.sin(), 1.0];
    let of_unit = unit.vertices.len();
    let (body, _) = drums_on(unit, r, outside, off);
    let near = |p: Point3<T>, w: [f64; 3]| {
        let mut at = [p.x, p.y, p.z].into_iter().zip(w);
        at.all(|(c, w)| about(c, w))
    };
    let own: Vec<VertexKey> = body.vertices.keys().take(of_unit).collect();
    let rim = body
        .vertex_points()
        .find(|&(v, p)| own.contains(&v) && near(p, start))
        .map(|(v, _)| side(&body, v).edge)
        .unwrap();
    let v = body
        .vertex_points()
        .find(|&(v, p)| !own.contains(&v) && near(p, [1.0, 0.0, 1.0]))
        .map(|(v, _)| v)
        .unwrap();
    (body, v, rim)
}

/// `unit` with a drum of radius `r` standing on the plane `z = 1`, its vertex
/// at `(1, 0, 1)` moved by `off`, inside the unit circle or `outside` it.
fn drums_on<T: Decide + crate::AtRestPolicy>(
    unit: Body<T>,
    r: f64,
    outside: bool,
    off: [f64; 3],
) -> (Body<T>, Vec<VertexKey>) {
    let c = T::from_f64;
    let (turn, x) = if outside {
        (core::f64::consts::PI, 1.0 + r)
    } else {
        (0.0, 1.0 - r)
    };
    let to = Affine3::translation(Vec3::new(c(x + off[0]), c(off[1]), c(1.0 + off[2])));
    let turned = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), c(turn));
    let part = seamless_drum::<T>(r, 1.0, tol());
    let before: Vec<VertexKey> = unit.vertices.keys().collect();
    let body = joined(unit, &placed(&placed(&part, &turned), &to));
    let new = body
        .vertices
        .keys()
        .filter(|v| !before.contains(v))
        .collect();
    (body, new)
}

/// The record ties of vertices resting inside edges alone, with what is read
/// of them.
fn at_rest_on<T: Decide>(
    body: &Body<T>,
    on_edges: &[(VertexKey, EdgeKey)],
    read: bool,
) -> crate::rest_facts::RecordTies<T> {
    let mut ties = crate::rest_facts::RecordTies {
        on_edges: on_edges.to_vec(),
        ..Default::default()
    };
    if read {
        ties.feet = ties_at_feet(body, &ties, band());
    }
    ties
}

/// The ties at `body`'s feet on `on_edges`.
fn feet<T: Decide>(body: &Body<T>, on_edges: &[(VertexKey, EdgeKey)]) -> Vec<FootTie<T>> {
    at_rest_on(body, on_edges, true).feet
}

/// **A rim resting on the inside of another is tied to it each way**: a circle
/// of radius `1/2` whose vertex touches the unit circle inside or outside it,
/// away from the unit circle's own vertex. Both rims are closed, so both ways
/// along each end at one vertex, and neither way is a lune: two ties are kept,
/// one a ray, each with the unit rim's side a piece and the other's not, the
/// parting from the first side to the second. At both scalars. Red if a way is
/// lost, the pieces are told wrong, or a closed edge's two ways are dropped as
/// a lune.
#[test]
fn a_vertex_inside_a_closed_rim_is_tied_to_it_each_way() {
    fn at<T: Decide + crate::AtRestPolicy>(what: &str) {
        for (outside, parts) in [(false, 1.0), (true, -3.0)] {
            let (body, v, rim) = resting::<T>(0.5, outside, HERE, 2.0);
            let own = side(&body, v).edge;
            let kept = feet(&body, &[(v, rim)]);
            assert_eq!(kept.len(), 2, "{what}, {outside}: one tie a way");
            for way in [1.0, -1.0] {
                let along = kept.iter().filter(|f| about(f.tie.ray().y, way)).count();
                assert_eq!(along, 1, "{what}, {outside}: along {way}");
            }
            for foot in kept {
                assert_eq!(foot.at, v, "{what}");
                assert_eq!(
                    foot.tie.edges(),
                    [own, rim],
                    "{what}: the vertex's side first"
                );
                assert_eq!(foot.inside, [false, true], "{what}: the piece is the rim's");
                // From the resting rim to the unit one.
                assert!(
                    about(foot.tie.parting().x, parts),
                    "{what}, {outside}: {:?}",
                    foot.tie.parting()
                );
            }
        }
    }
    at::<f64>("f64");
    at::<Interval>("interval");
}

/// **The distance from the vertex to its foot is counted once against the
/// parting**, as two vertices' is: off the unit rim by nine tenths of the
/// band's zero, a sagitta past the escalation by nine tenths of that keeps no
/// tie, and by eleven tenths does; and one past the zero keeps none. A vertex
/// moved along the rim is no distance off it. Red if the distance is dropped,
/// counted twice, or not decided.
#[test]
fn a_foots_distance_is_counted_once_against_the_parting() {
    let past = band().escalate();
    let half = arm(1.0).powi(2) / 2.0;
    let kept = |sagitta: f64, off: [f64; 3]| {
        let (body, v, rim) = resting::<f64>(1.0 / (1.0 + sagitta / half), false, off, 3.0);
        feet(&body, &[(v, rim)]).len()
    };
    let gap = 0.9 * band().zero();
    for off in [[gap, 0.0, 0.0], [-gap, 0.0, 0.0], [0.0, 0.0, gap]] {
        assert_eq!(kept(past + 0.9 * gap, off), 0, "{off:?}: nine tenths of it");
        assert_eq!(
            kept(past + 1.1 * gap, off),
            2,
            "{off:?}: eleven tenths of it"
        );
    }
    assert_eq!(kept(past + 0.1 * gap, [0.0, gap, 0.0]), 2, "along the rim");
    let over = 1.1 * band().zero();
    assert_eq!(kept(1.0, [over, 0.0, 0.0]), 0, "past the zero");
}

/// **A side runs from the foot to the next cut, and no further.** The unit
/// rim's own vertex a little way past the foot: the way to it is tied where
/// the parting reads over that much of the rim, and not where it does not,
/// the other way being tied all the same. At half the band from it neither the
/// rim's end nor the foot comes first, and that way keeps nothing. A second
/// vertex resting at an angle past the first bounds the way between them to
/// the chord from one to the other. Red if a way runs to its edge's far end
/// whatever cuts it, or if a short way takes the long one with it.
#[test]
fn a_way_along_a_cut_edge_ends_at_the_next_cut() {
    // The turn at which a metre's curvature apart reads the escalation.
    let reads = (2.0 * band().escalate()).sqrt();
    for (turn, ways) in [
        (0.3, 2),
        (3.0 * reads, 2),
        (0.3 * reads, 1),
        (0.5 * band().zero(), 1),
    ] {
        let (body, v, rim) = resting::<f64>(0.5, false, HERE, turn);
        let kept = feet(&body, &[(v, rim)]);
        assert_eq!(kept.len(), ways, "the rim's end {turn:e} past the foot");
        for foot in kept.iter().filter(|_| ways == 1) {
            assert!(about(foot.tie.ray().y, -1.0), "the long way");
        }
    }
    let angle: f64 = 0.2;
    let (body, v, rim) = resting::<f64>(0.5, false, HERE, 3.0);
    let to = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), angle);
    let small = placed(
        &seamless_drum::<f64>(0.25, 1.0, tol()),
        &Affine3::translation(Vec3::new(0.75, 0.0, 1.0)),
    );
    let before: Vec<VertexKey> = body.vertices.keys().collect();
    let body = joined(body, &placed(&small, &to));
    let w = body
        .vertex_points()
        .find(|&(w, p)| !before.contains(&w) && about(p.z, 1.0))
        .map(|(w, _)| w)
        .unwrap();
    let chord = 2.0 * (angle / 2.0).sin();
    let both = feet(&body, &[(v, rim), (w, rim)]);
    assert_eq!(both.len(), 4, "each foot tied each way");
    let short = |u: VertexKey| {
        let arms = both.iter().filter(|f| f.at == u);
        let mut arms: Vec<f64> = arms.map(|f| f.tie.arm().length()).collect();
        arms.sort_by(f64::total_cmp);
        arms
    };
    for u in [v, w] {
        let arms = short(u);
        assert!((arms[0] - chord).abs() < 1e-9, "between: {arms:?}");
        assert!(arms[1] > 1.2 * chord, "the other way: {arms:?}");
    }
}

/// **A recorded meeting on the edge ends a way as a second foot does**: the unit
/// rim met by another edge a fifth of a radian past the foot, one way or the
/// other. The way to it is tied over the chord to the meeting, and the way from
/// it as if there were none. A meeting within the band of the foot leaves
/// neither first, and no way is read. Where the other edge is the vertex's own
/// rim, the way to the meeting closes a lune with it and keeps no tie, and the
/// other way is tied still. Red if a meeting on the edge is passed over, if a
/// lune is tied, or if one takes the edge's other way with it.
#[test]
fn a_way_along_a_cut_edge_ends_at_a_meeting() {
    let (body, v, rim) = resting::<f64>(0.5, false, HERE, 3.0);
    let own = side(&body, v).edge;
    let mut rest = body.edges.keys();
    let other = rest.find(|e| ![rim, own].contains(e)).unwrap();
    let curve = body.edge(rim).unwrap().certified().unwrap();
    let (t0, t1) = curve.params();
    let at = body.points[body.vertices[v].point];
    let foot = curve
        .carrier()
        .param_near(at, geom_core::mid_param(t0, t1))
        .unwrap();
    let kept = |other: EdgeKey, past: f64| {
        let t = foot + past;
        let ties = crate::rest_facts::RecordTies {
            on_edges: vec![(v, rim)],
            meetings: vec![crate::rest_facts::MeetingTie {
                edges: [rim, other],
                at: curve.carrier().eval(t),
                params: [t, 1.0],
                part: crate::rest_facts::MeetingPart::Crossing,
            }],
            ..Default::default()
        };
        // Each tie's arm, by whether the rim's side runs up its parameter.
        let mut arms: Vec<(bool, f64)> = ties_at_feet(&body, &ties, band())
            .iter()
            .map(|f| (f.tie.from_start()[1], f.tie.arm().length()))
            .collect();
        arms.sort_by_key(|a| a.0);
        arms
    };
    let chord = 2.0 * 0.1_f64.sin();
    for (past, toward) in [(0.2, true), (-0.2, false)] {
        let arms = kept(other, past);
        assert_eq!(arms.len(), 2, "each way tied: {arms:?}");
        for (up, arm) in arms {
            if up == toward {
                assert!((arm - chord).abs() < 1e-9, "to the meeting: {arm}");
            } else {
                assert!(arm > 1.2 * chord, "away from it: {arm}");
            }
        }
    }
    assert!(
        kept(other, 0.5 * band().zero()).is_empty(),
        "within the band of it"
    );
    // The vertex's own rim met there: a lune, on that way alone.
    for (past, toward) in [(0.2, true), (-0.2, false)] {
        let ways: Vec<bool> = kept(own, past).iter().map(|a| a.0).collect();
        assert_eq!(ways, [!toward], "the way to it closes a lune");
    }
}

/// **Two edges one vertex rests inside are read foot to foot**: a rim resting
/// on the unit rim and on a third of radius `2`, the three tangent. The two it
/// rests on are tied too, both sides pieces. Off the vertex by six tenths of
/// the band's zero on its two sides, each is still tied to it, and the two are
/// not to each other, being more than the zero apart. Red if two feet are read
/// at the vertex and not at their own points.
#[test]
fn two_edges_one_vertex_rests_inside_are_read_foot_to_foot() {
    let kept = |apart: f64| {
        let (body, v, rim) = resting::<f64>(0.5, false, [0.0; 3], 2.0);
        // The radius 2 circle about `(-1, 0)`, its vertex a turn of 2 away.
        let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), 2.0);
        let to = Affine3::translation(Vec3::new(-1.0, 0.0, 1.0 + apart));
        let wide = seamless_drum::<f64>(2.0, 1.0, tol());
        let before: Vec<VertexKey> = body.vertices.keys().collect();
        let body = joined(body, &placed(&placed(&wide, &turn), &to));
        let start = body
            .vertex_points()
            .find(|&(w, p)| !before.contains(&w) && about(p.z, 1.0))
            .map(|(w, _)| w)
            .unwrap();
        let mut body = body;
        // The unit rim's drum stands as it is; the resting one between.
        let at = body.vertices[v].point;
        body.points[at] = body.points[at] + Vec3::new(0.0, 0.0, apart / 2.0);
        let kept = feet(&body, &[(v, rim), (v, side(&body, start).edge)]);
        let pieces = kept.iter().filter(|f| f.inside == [true, true]).count();
        (kept.len() - pieces, pieces)
    };
    assert_eq!(kept(0.0), (4, 2), "three rims at one point");
    let gap = 1.2 * band().zero();
    assert_eq!(kept(gap), (4, 0), "the two on two sides of the vertex");
}

/// **The question reads a tie at a foot as one at a vertex**: a drum whose rim
/// touches the unit rim inside or outside it, its vertex inside the unit rim's
/// edge. Each pair named is tangent there and embedded by its tie on the gate's
/// budgets; with the vertex tied and no tie kept it is not, nor where the tie
/// is turned the other way. Red if the pieces are named so that no reader finds
/// them.
#[test]
fn faces_tangent_at_a_vertex_inside_an_edge_are_embedded_by_their_tie() {
    let embedded = |got: &_| matches!(got, crate::clearance::Embedding::Embedded);
    let (flat, round) = (0, 1);
    for (what, outside, which) in [
        ("inside: wall and floor", false, (round, flat)),
        ("inside: wall and wall", false, (round, round)),
        ("outside: wall and floor", true, (round, flat)),
        ("outside: wall and wall", true, (round, round)),
        ("outside: top and wall", true, (flat, round)),
    ] {
        let (body, v, rim) = resting::<f64>(0.5, outside, HERE, 2.0);
        let start = body.edge(rim).unwrap().record().he_plus;
        let start = body.half_edges[start].start;
        let pair = (beside(&body, start)[which.0], beside(&body, v)[which.1]);
        let on = [(v, rim)];
        let got = asked_on(&body, at_rest_on(&body, &on, true), true, pair);
        assert!(embedded(&got), "{what}: {got:?}");
        let got = asked_on(&body, at_rest_on(&body, &on, false), false, pair);
        assert!(!embedded(&got), "{what}, no tie: {got:?}");
        let mut turned = at_rest_on(&body, &on, true);
        for foot in &mut turned.feet {
            foot.tie = foot.tie.parting_the_other_way();
        }
        let got = asked_on(&body, turned, false, pair);
        assert!(!embedded(&got), "{what}, the other way: {got:?}");
    }
}

/// **A vertex off its foot, or along the edge from the touch, is read within the
/// band**: a drum standing inside the unit circle, its floor and the unit
/// drum's wall, its vertex inside the unit rim's edge. Moved off the rim's plane by nine
/// tenths of the band's zero it is embedded by its ties, the foot being the
/// rim's own point and the distance counted. Moved past the zero it keeps no
/// tie and is not. Moved along the rim by half the zero, or by three of it, it
/// stands on the rim still but the two touch a little aside, and it is embedded:
/// the foot goes with the vertex. Red if the side is read at the vertex's place
/// and the distance missed, or if a turned ray is refused.
#[test]
fn a_vertex_off_its_foot_is_read_within_the_band() {
    let zero = band().zero();
    for (off, embeds) in [
        ([0.0, 0.0, 0.9 * zero], true),
        ([0.0, 0.0, 1.1 * zero], false),
        ([0.0, 0.5 * zero, 0.0], true),
        ([0.0, 3.0 * zero, 0.0], true),
    ] {
        let (body, v, rim) = resting::<f64>(0.5, false, off, 2.0);
        let start = body.edge(rim).unwrap().record().he_plus;
        let start = body.half_edges[start].start;
        let pair = (beside(&body, start)[1], beside(&body, v)[0]);
        let ties = at_rest_on(&body, &[(v, rim)], true);
        assert_eq!(!ties.feet.is_empty(), embeds, "{off:?}: a tie");
        let got = asked_on(&body, ties, embeds, pair);
        assert_eq!(
            matches!(got, crate::clearance::Embedding::Embedded),
            embeds,
            "{off:?}: {got:?}"
        );
    }
}

/// [`asked`] of `body` with the record ties `ties`.
fn asked_on(
    body: &Body<f64>,
    ties: crate::rest_facts::RecordTies<f64>,
    whole: bool,
    (a, b): (FaceKey, FaceKey),
) -> crate::clearance::Embedding {
    let mut facts = crate::Geometric::fixture(body).facts().clone();
    facts.keep_record_ties(ties);
    let of = crate::Geometric::new(body, std::sync::Arc::new(facts));
    let solid = body.solids().map(|(s, _)| s).next().unwrap();
    let budgets = if whole {
        crate::clearance::GATE_BUDGETS
    } else {
        CONTROL
    };
    crate::clearance::embedded_at_rest(
        &of,
        body.faces_of_solid(solid).unwrap(),
        crate::clearance::Asked::These([(a.min(b), a.max(b))].into()),
        band(),
        budgets,
    )
    .verdict
}

/// **A tie at a foot moves with the body, turned and mirrored**, its sides, its
/// pieces and its directions with it. Red if a motion leaves it where it stood,
/// or a mirror turns its sides and not which of them is the piece.
#[test]
fn a_tie_at_a_foot_moves_with_the_body() {
    let (body, v, rim) = resting::<f64>(0.5, false, HERE, 2.0);
    let on = [(v, rim)];
    let mut held = crate::Geometric::fixture(&body).facts().clone();
    held.keep_record_ties(at_rest_on(&body, &on, true));
    let turn = Affine3::rotation_about_axis(
        Point3::new(0.3, -0.2, 0.5),
        Vec3::new(1.0, 2.0, 3.0).normalize(),
        0.7,
    );
    let mirror =
        crate::Reflection::across(Point3::new(0.1, 0.2, 0.3), Vec3::new(2.0, -1.0, 0.5), tol())
            .unwrap();
    // A mirror keeps no chart row: they are read again, as every caller of it
    // does, or no face of the image lifts.
    let mut mirrored = crate::mirror_body(&body, &mirror, tol()).unwrap();
    crate::finish::complete_in_place(&mut mirrored, tol()).unwrap();
    for (what, image, moved) in [
        ("turned", placed(&body, &turn), held.turned(&turn)),
        (
            "mirrored",
            mirrored,
            held.moved(&body, &mirror.to_affine(), true).unwrap(),
        ),
    ] {
        let read = feet(&image, &on);
        let moved = &moved.record_ties().feet;
        assert_eq!((read.len(), moved.len()), (2, 2), "{what}");
        for foot in moved {
            let same = read.iter().any(|t| {
                let (order, way) = if t.tie.edges() == foot.tie.edges() {
                    ([0, 1], 1.0)
                } else {
                    ([1, 0], -1.0)
                };
                order.map(|k| t.tie.edges()[k]) == foot.tie.edges()
                    && order.map(|k| t.inside[k]) == foot.inside
                    && order.map(|k| t.tie.from_start()[k]) == foot.tie.from_start()
                    && (t.tie.ray() - foot.tie.ray()).norm() < 1e-9
                    && (t.tie.parting() * way - foot.tie.parting()).norm() < 1e-9
            });
            assert!(same, "{what}: {foot:?} is read of the image: {read:?}");
        }
        let start = image.edge(rim).unwrap().record().he_plus;
        let start = image.half_edges[start].start;
        let pair = (beside(&image, start)[1], beside(&image, v)[0]);
        let ties = crate::rest_facts::RecordTies {
            feet: moved.clone(),
            ..at_rest_on(&image, &on, false)
        };
        assert_eq!(tied_pieces(&image, &ties), Ok(8), "{what}: its pieces");
        let got = asked_on(&image, ties, true, pair);
        let embedded = matches!(got, crate::clearance::Embedding::Embedded);
        assert!(embedded, "{what}, asked: {got:?}");
    }
}

/// Whether each tie the lifted faces of `body` hold with the record ties `ties`
/// names the pieces that leave its vertex as it says, and how many there are,
/// one a face ([`crate::injective::ties_on_their_pieces`]).
fn tied_pieces(
    body: &Body<f64>,
    ties: &crate::rest_facts::RecordTies<f64>,
) -> Result<usize, String> {
    let mut facts = crate::Geometric::fixture(body).facts().clone();
    facts.keep_record_ties(ties.clone());
    let of = crate::Geometric::new(body, std::sync::Arc::new(facts));
    let faces = crate::clearance::gate_boundaries(&of).map_err(|e| format!("{e:?}"))?;
    crate::injective::ties_on_their_pieces(&faces)
}

/// `ties` with what tier 3′ reads of them on `body`.
fn read_ties(
    body: &Body<f64>,
    ties: crate::rest_facts::RecordTies<f64>,
) -> crate::rest_facts::RecordTies<f64> {
    let mut ties = ties;
    ties.across = ties_across(body, &ties.vertices, band());
    ties.feet = ties_at_feet(body, &ties, band());
    ties
}

/// **A stack of drums**, each `(radius, [x, y, z], turn)`: the rim it stands on
/// centred there, its vertex `turn` round from `+x`. The body, and the vertex on
/// the rim at height `1` of each.
fn stacked(parts: &[(f64, [f64; 3], f64)]) -> (Body<f64>, Vec<VertexKey>) {
    let drum = |&(r, [x, y, z], turn): &(f64, [f64; 3], f64)| {
        let spin = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), turn);
        let to = Affine3::translation(Vec3::new(x, y, z));
        placed(&placed(&seamless_drum::<f64>(r, 1.0, tol()), &spin), &to)
    };
    let mut body = drum(&parts[0]);
    let mut own = vec![body.vertices.keys().collect::<Vec<_>>()];
    for part in &parts[1..] {
        let before: Vec<VertexKey> = body.vertices.keys().collect();
        body = joined(body, &drum(part));
        let new = body.vertices.keys().filter(|v| !before.contains(v));
        own.push(new.collect());
    }
    let at_one = |own: Vec<VertexKey>| {
        let mut at = own.into_iter();
        at.find(|&v| about(body.vertex_points().find(|p| p.0 == v).unwrap().1.z, 1.0))
            .unwrap()
    };
    let at = own.into_iter().map(at_one).collect();
    (body, at)
}

/// **Each tie at a foot names the pieces that leave the vertex as it says**
/// ([`crate::clearance::boundary_of`], [`tied_pieces`]), whichever of its sides
/// are pieces, and the pairs of faces it parts are embedded by it:
///
/// - the vertex's own rim cut elsewhere as well, by a third drum resting on it,
///   so that its side at the vertex is an end piece;
/// - one vertex resting inside two rims, tied to each other foot to foot;
/// - one rim cut twice, so that each way from one foot runs to the other.
///
/// Red if a side at a vertex names the wrong end's piece or the edge uncut, or
/// a side at a foot the piece on the other side of the cut.
#[test]
fn a_tie_at_a_foot_names_the_pieces_that_leave() {
    let on = |body: &Body<f64>, on: &[(VertexKey, VertexKey)]| {
        let on_edges = on.iter().map(|&(v, w)| (v, side(body, w).edge)).collect();
        let ties = crate::rest_facts::RecordTies {
            on_edges,
            ..Default::default()
        };
        read_ties(body, ties)
    };
    let (flat, round) = (0, 1);
    let ask = |what: &str,
               body: &Body<f64>,
               ties: &crate::rest_facts::RecordTies<f64>,
               pairs: &[[(VertexKey, usize); 2]]| {
        let n = tied_pieces(body, ties).unwrap_or_else(|e| panic!("{what}: {e}"));
        assert!(n > 0, "{what}: ties");
        for &[(v, i), (w, j)] in pairs {
            let pair = (beside(body, v)[i], beside(body, w)[j]);
            let got = asked_on(body, ties.clone(), true, pair);
            let embedded = matches!(got, crate::clearance::Embedding::Embedded);
            assert!(embedded, "{what}: {got:?}");
        }
    };

    for (round_by, turn) in [(2.0_f64, 2.0), (-0.7, -2.5)] {
        let (sin, cos) = round_by.sin_cos();
        let (body, v) = stacked(&[
            (1.0, [0.0; 3], turn),
            (0.5, [0.5, 0.0, 1.0], 0.0),
            (0.2, [0.5 + 0.3 * cos, 0.3 * sin, 1.0], round_by),
        ]);
        let ties = on(&body, &[(v[1], v[0]), (v[2], v[1])]);
        ask(
            "both rims cut",
            &body,
            &ties,
            &[[(v[0], round), (v[1], flat)]],
        );
    }

    let (body, v) = stacked(&[
        (1.0, [0.0; 3], 2.0),
        (0.5, [0.5, 0.0, 1.0], 0.0),
        (2.0, [3.0, 0.0, 1.0], 1.0),
    ]);
    let ties = on(&body, &[(v[1], v[0]), (v[1], v[2])]);
    ask(
        "foot to foot",
        &body,
        &ties,
        &[
            [(v[0], round), (v[2], flat)],
            [(v[0], round), (v[2], round)],
        ],
    );

    let a = 0.4_f64;
    let (body, v) = stacked(&[
        (1.0, [0.0; 3], 2.0),
        (0.5, [0.5, 0.0, 1.0], 0.0),
        (0.25, [0.75 * a.cos(), 0.75 * a.sin(), 1.0], a),
    ]);
    let ties = on(&body, &[(v[1], v[0]), (v[2], v[0])]);
    ask(
        "one rim cut twice",
        &body,
        &ties,
        &[[(v[0], round), (v[1], flat)], [(v[0], round), (v[2], flat)]],
    );
}

/// **A tie at the vertex of a rim a tie cuts elsewhere is found**
/// ([`crate::injective::EndNames`]): the unit drum, one drum touching it at the
/// unit rim's own vertex, the two recorded a pair, and a second whose vertex
/// rests across the rim. Tier 3′ keeps the pair's ties by the body's edges, and
/// the question reads the unit rim as pieces. The first drum's floor and the unit
/// wall are embedded with the rim cut as with it whole, and so are the second's.
/// Red if a tie kept at a vertex is read by the body's edge where that edge is
/// cut.
#[test]
fn a_tie_at_a_cut_rims_own_vertex_is_found() {
    let pi = core::f64::consts::PI;
    let (body, v) = stacked(&[
        (1.0, [0.0; 3], 0.0),
        (0.4, [0.6, 0.0, 1.0], 0.0),
        (0.4, [-0.6, 0.0, 1.0], pi),
    ]);
    let rim = side(&body, v[0]).edge;
    for on_edges in [vec![], vec![(v[2], rim)]] {
        let cut = !on_edges.is_empty();
        let ties = crate::rest_facts::RecordTies {
            vertices: vec![[v[0], v[1]]],
            on_edges,
            ..Default::default()
        };
        let ties = read_ties(&body, ties);
        let n = tied_pieces(&body, &ties);
        assert_eq!(n, Ok(if cut { 16 } else { 8 }), "cut {cut}: its pieces");
        for (w, asked) in [(v[1], true), (v[2], cut)] {
            let pair = (beside(&body, v[0])[1], beside(&body, w)[0]);
            let got = asked.then(|| asked_on(&body, ties.clone(), true, pair));
            let embedded = got
                .as_ref()
                .is_none_or(|got| matches!(got, crate::clearance::Embedding::Embedded));
            assert!(embedded, "cut {cut}: {got:?}");
        }
    }
}

/// **Two edges tied along part of one line name one piece between them, and a
/// tie at the end of their span names it from either edge**
/// ([`crate::clearance::boundary_of`]): two bricks sharing part of an edge's
/// line, and at each end of the shared span a drum whose rim touches the line
/// there, its vertex tied to the brick's. The bricks' two edges run one way
/// along the line or against each other, and either brick's edge is the lesser
/// key. Red if a piece whose class runs the other way is named by its own
/// edge's way.
#[test]
fn a_tie_at_a_spans_end_names_the_shared_piece() {
    let pi = core::f64::consts::PI;
    let brick =
        || crate::test_support_fixtures::brick::<f64>((0.0, 3.0), (0.0, 1.0), (0.0, 1.0), tol());
    let to = |x: f64, y: f64, z: f64| Affine3::translation(Vec3::new(x, y, z));
    for (back, first) in [(false, false), (true, false), (false, true), (true, true)] {
        let half = Affine3::rotation_about_axis(Point3::new(1.5, 0.5, 0.0), Vec3::unit_z(), pi);
        let upper = if back {
            placed(&brick(), &half)
        } else {
            brick()
        };
        let upper = placed(&upper, &to(1.0, 1.0, 1.0));
        let parts = if first {
            [upper, brick()]
        } else {
            [brick(), upper]
        };
        let quarter = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), pi / 2.0);
        let drum = |x: f64| {
            let part = placed(&seamless_drum::<f64>(0.25, 1.0, tol()), &quarter);
            placed(&part, &to(x, 0.75, 1.0))
        };
        let [a, b] = parts;
        let mut body = a;
        let mut own: Vec<Vec<VertexKey>> = vec![body.vertices.keys().collect()];
        for part in [b, drum(1.0), drum(3.0)] {
            let before: Vec<VertexKey> = body.vertices.keys().collect();
            body = joined(body, &part);
            let new = body.vertices.keys().filter(|v| !before.contains(v));
            own.push(new.collect());
        }
        let at = |own: &[VertexKey], x: f64| {
            let mut at = body.vertex_points();
            at.find(|(v, p)| own.contains(v) && (*p - Point3::new(x, 1.0, 1.0)).norm() < 1e-4)
                .unwrap()
                .0
        };
        let (lower, upper) = (&own[usize::from(first)], &own[usize::from(!first)]);
        let ends = [
            [at(lower, 0.0), at(lower, 3.0)],
            [at(upper, 1.0), at(upper, 4.0)],
        ];
        let edge = |[v, w]: [VertexKey; 2]| {
            let mut edges = body.edges.keys();
            edges
                .find(|&e| {
                    let (a, b) = body.edge_vertices(e).unwrap();
                    (a, b) == (v, w) || (a, b) == (w, v)
                })
                .unwrap()
        };
        let edges = ends.map(edge);
        let shared = [ends[1][0], ends[0][1]];
        let ties = read_ties(
            &body,
            crate::rest_facts::RecordTies {
                vertices: vec![[at(&own[2], 1.0), shared[0]], [at(&own[3], 3.0), shared[1]]],
                on_edges: vec![(shared[0], edges[0]), (shared[1], edges[1])],
                spans: vec![crate::rest_facts::SpanTie {
                    edges,
                    ends: shared,
                }],
                ..Default::default()
            },
        );
        assert!(!ties.feet.is_empty());
        let n = tied_pieces(&body, &ties).unwrap_or_else(|e| panic!("{back} {first}: {e}"));
        assert!(n > 0, "{back} {first}: ties");
    }
}

/// **A tie at a foot is brought to the faces that hold one of its two edges, and
/// not to one that holds both** (`crate::clearance::boundary_of`): a block with a
/// hole whose corner rests inside an edge of its top face, and a tie put
/// between that edge and one of the hole's there. The block's front and the
/// hole's wall each hold it, and the top, which both edges bound, does not. Red
/// if a face is brought a tie between two edges of its own.
#[test]
fn a_tie_at_a_foot_between_a_faces_own_edges_is_not_brought() {
    use crate::test_support_fixtures as f;
    let pt = f::identity_map::<f64>;
    let mut body = Body::<f64>::new();
    let ops = f::prism_ops(
        &mut body,
        &[(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)],
        (0.0, 2.0),
        pt,
        f::FaceGeometry::Declined,
        tol(),
    );
    let hole = |z: f64| {
        [
            pt(1.0, 0.0, z),
            pt(1.5, 0.5, z),
            pt(1.0, 1.0, z),
            pt(0.5, 0.5, z),
        ]
    };
    let entry = ops.sides[0].he_plus;
    f::drill_hole(
        &mut body,
        entry,
        ops.bottom.face,
        &hole(2.0),
        &hole(0.0),
        tol(),
    );
    f::plane_every_face(&mut body, tol());
    let at = |x: f64, y: f64| {
        let mut at = body.vertex_points();
        at.find(|(_, p)| (*p - Point3::new(x, y, 2.0)).norm() < 1e-9)
            .unwrap()
            .0
    };
    let edge = |v: VertexKey, w: VertexKey| {
        let mut edges = body.edges.keys();
        edges
            .find(|&e| {
                let (a, b) = body.edge_vertices(e).unwrap();
                (a, b) == (v, w) || (a, b) == (w, v)
            })
            .unwrap()
    };
    let v = at(1.0, 0.0);
    let (front, own) = (edge(at(0.0, 0.0), at(2.0, 0.0)), edge(v, at(1.5, 0.5)));
    let (drums, w, rim) = resting::<f64>(0.5, false, HERE, 2.0);
    let foot = feet(&drums, &[(w, rim)])[0];
    let ties = crate::rest_facts::RecordTies {
        feet: vec![FootTie {
            at: v,
            tie: foot.tie.between([own, front]),
            inside: [false, true],
        }],
        ..at_rest_on(&body, &[(v, front)], false)
    };
    let ties = crate::clearance::PointTies::of_tied(&body, &ties);
    let held = |face| {
        let (_, _, named) = crate::clearance::boundary_of(&body, face, &ties).expect("it lifts");
        named.brought()
    };
    let of = |e: EdgeKey| {
        let edge = body.edge(e).unwrap();
        let r = edge.record();
        [r.he_plus, r.he_minus].map(|he| body.face_of_half_edge(he).unwrap())
    };
    let (fronts, owns) = (of(front), of(own));
    let top = *fronts.iter().find(|f| owns.contains(f)).unwrap();
    for face in fronts.into_iter().chain(owns) {
        assert_eq!(
            held(face),
            usize::from(face != top),
            "{face:?}, the top {top:?}"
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
        facts.keep_record_ties(ties);
        let [a, b] = at.map(|v| beside(&body, v)[0]);
        let gate = crate::clearance::GATE_BUDGETS;
        let got = walked_over(&body, facts, (a, b), gate).verdict;
        assert!(
            !matches!(got, crate::clearance::Embedding::Embedded),
            "{what}: {got:?}"
        );
    }
}

/// A block with the circle of radius 1 about `(0, 0, 0)` imprinted on its top
/// `z = 0`, its vertex at `(1, 0, 0)`, and the top's face outside the circle.
fn block_with_a_circle() -> (Body<f64>, FaceKey) {
    let mut block =
        crate::test_support_fixtures::brick::<f64>((-3.0, 3.0), (-3.0, 3.0), (-1.0, 0.0), tol());
    // The block's top, by its plane's height, and a half-edge of its loop.
    let flat = |f| match block.proven_face(f).surface() {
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
            crate::EdgeCurveSpec::arc_of_circle(
                geom_brep::StatedCurve::new(circle),
                0.0,
                core::f64::consts::TAU,
            )
            .unwrap(),
            crate::euler::FaceSurface::New {
                surface,
                sense: host.sense,
            },
            tol(),
        )
        .unwrap();
    (block, top)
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
    let (block, top) = block_with_a_circle();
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
        facts.keep_record_ties(ties);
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

/// The confirmed record of `v` and `w`, alone.
fn record([v, w]: [VertexKey; 2]) -> crate::ContactRecords {
    [crate::Cited::new(
        crate::Contact::of(crate::Cell::Vertex(v), crate::Cell::Vertex(w)).unwrap(),
        crate::Cites::decided(0),
    )]
    .into_iter()
    .collect()
}

/// **A tie on a point key excuses no side**: the sides at two vertices on one
/// point key are read where no record reaches them. A drum on its side inside
/// the unit drum, its rim's top touching the unit rim from below, stands in the
/// unit's own material: its rim is tied to the unit's, and the sides refuse the
/// point, with no record in the solid and with one at a touch elsewhere in it.
/// They refuse it undecided, the two being tangent there; a corner whose sides
/// decide is `census::self_touch`'s (`the_gate_reads_the_sides_at_every_tied_point`).
/// So do they where a drum stands on the unit drum inside its rim, its own rim
/// lying in the unit's top face.
/// A drum outside the unit circle is let through at the sides, and the whole
/// solid is then embedded by its ties. Red if the gate keeps the tie of two
/// vertices whose sides it does not read.
#[test]
fn a_tie_on_a_point_key_does_not_excuse_its_sides() {
    let turn = Affine3::rotation_about_axis(
        Point3::origin(),
        Vec3::unit_y(),
        -core::f64::consts::FRAC_PI_2,
    );
    let on_side = placed(
        &placed(&seamless_drum::<f64>(0.25, 1.0, tol()), &turn),
        &Affine3::translation(Vec3::new(1.0, 0.0, 0.75)),
    );
    let within = joined(seamless_drum::<f64>(1.0, 1.0, tol()), &on_side);
    let at = at_touch(&within, [1.0, 0.0, 1.0]);
    // A drum hung under the unit one, touching its lower rim: a touch of its
    // own, recorded.
    let hung = placed(
        &seamless_drum::<f64>(0.5, 1.0, tol()),
        &Affine3::translation(Vec3::new(1.5, 0.0, -1.0)),
    );
    let half_turn = Affine3::rotation_about_axis(
        Point3::new(1.5, 0.0, 0.0),
        Vec3::unit_z(),
        core::f64::consts::PI,
    );
    let also = joined(within.clone(), &placed(&hung, &half_turn));
    let below = at_touch(&also, [1.0, 0.0, 0.0]);

    let sides = |body: &Body<f64>, records: &crate::ContactRecords, v: VertexKey| {
        let read = crate::census::self_ties(body, records, false, band());
        assert!(read.ties.across.contains_key(v), "a tie at the point");
        assert!(read.unread.is_empty(), "every record reads");
        read.sides
    };
    let (standing, on_top) = drums::<f64>(0.5, false, HERE);
    for (what, body, at, records) in [
        ("no record", within, at, Default::default()),
        ("a record elsewhere", also, at, record(below)),
        ("standing on it", standing, on_top, Default::default()),
    ] {
        let got = sides(&on_one_key(body, at[0], at[1]), &records, at[0]);
        assert!(
            matches!(
                got[..],
                [crate::ValidationError::BoundaryCrossesItselfUndecided { .. }]
            ),
            "within, {what}: {got:?}"
        );
    }

    let (beside, pair) = drums::<f64>(0.5, true, HERE);
    let beside = on_one_key(beside, pair[0], pair[1]);
    assert_eq!(sides(&beside, &Default::default(), pair[0]), [], "beside");
    let of = crate::Geometric::new(&beside, std::sync::Arc::new(facts(&beside, &[], true)));
    let solid = beside.solids().map(|(s, _)| s).next().unwrap();
    let got = crate::clearance::embedded_at_rest(
        &of,
        beside.faces_of_solid(solid).unwrap(),
        crate::clearance::Asked::Every,
        band(),
        crate::clearance::GATE_BUDGETS,
    )
    .verdict;
    assert!(
        matches!(got, crate::clearance::Embedding::Embedded),
        "beside: {got:?}"
    );
}

/// A unit brick standing on one edge at `(1, 0, 0)`, neither of its faces there
/// along `z = 0`, that edge leaving along `y` and rising by `slope`, turned
/// about the vertical through its end by `half`.
fn blade(slope: f64, half: f64) -> Body<f64> {
    let about = |axis, by| Affine3::rotation_about_axis(Point3::origin(), axis, by);
    let part =
        crate::test_support_fixtures::brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol());
    let part = placed(&part, &about(Vec3::unit_y(), -core::f64::consts::FRAC_PI_4));
    let part = placed(&part, &about(Vec3::unit_x(), slope));
    let part = placed(&part, &about(Vec3::unit_z(), half));
    placed(&part, &Affine3::translation(Vec3::new(1.0, 0.0, 0.0)))
}

/// The slopes a [`blade`]'s edge leaves the top at, and what the sides at its
/// tied end say: whether a tie is kept, and the one finding there. Off the top by
/// half the band is at the far end of the metre's edge. From the band's upper
/// level, ten times its zero, the angle is past what a tie admits, and the sides
/// still do not decide it.
fn slopes() -> [(f64, (bool, &'static str)); 15] {
    let zero = band().zero();
    let half_band = 0.5 * zero;
    [
        (0.0, (true, "undecided")),
        (1e-16, (true, "undecided")),
        (-1e-16, (true, "undecided")),
        (half_band, (true, "undecided")),
        (-half_band, (true, "undecided")),
        (1.1 * zero, (true, "undecided")),
        (-1.1 * zero, (true, "undecided")),
        (2.0 * zero, (true, "undecided")),
        (-2.0 * zero, (true, "undecided")),
        (10.0 * zero, (false, "undecided")),
        (-10.0 * zero, (false, "undecided")),
        (11.0 * zero, (false, "undecided")),
        (-11.0 * zero, (false, "undecided")),
        (0.3, (false, "rests")),
        (-0.3, (false, "crosses")),
    ]
}

/// What tier 3′'s reading of the sides says, by a word.
fn said(sides: &[crate::ValidationError]) -> &'static str {
    use crate::ValidationError as E;
    match sides {
        [E::BoundaryCrossesItselfUndecided { .. }] => "undecided",
        [E::BoundaryCrossesItself { .. }] => "crosses",
        [] => "rests",
        _ => "more than one finding",
    }
}

/// The turn the rows of a [`blade`] stand a body off the axes by.
fn off_axes() -> Affine3<f64> {
    let axis = Vec3::new(1.0, 2.0, 3.0).normalize();
    Affine3::rotation_about_axis(Point3::origin(), axis, 0.7)
}

/// **An edge that lies in a face at two tied vertices is refused at its sides**:
/// a brick standing on one edge on a block's top, neither of its faces along
/// the top, the edge leaving the vertex of a circle imprinted there along the
/// circle's tangent, so inside the top's corner outside the circle. The edge
/// is tied to the circle, by a record or on one point key, and tier 3′ refuses
/// the point: one order down the edge's point lies on the top's own sheet
/// (`link::second_order::parts`). So it does with the edge off the top by a
/// rounding, or by half the band at its far end, either way, at rest and turned, along the tangent either way. Rising
/// from the top the edge has no tie and rests; dipping into it, it crosses. Red
/// if a tie is kept of an edge in a face and the sides let the point through.
#[test]
fn an_edge_in_a_face_at_two_tied_vertices_is_refused_at_its_sides() {
    for (slope, want) in slopes() {
        for half in [0.0, core::f64::consts::PI] {
            let body = joined(block_with_a_circle().0, &blade(slope, half));
            let at = at_touch(&body, [1.0, 0.0, 0.0]);
            for body in [placed(&body, &off_axes()), body] {
                let on_key = on_one_key(body.clone(), at[0], at[1]);
                for (body, records) in [(body, record(at)), (on_key, Default::default())] {
                    let read = crate::census::self_ties(&body, &records, false, band());
                    assert!(read.unread.is_empty(), "every record reads");
                    let tied = read.ties.across.contains_key(at[0]);
                    let sides = said(&read.sides);
                    assert_eq!((tied, sides), want, "{slope}, {half}: {:?}", read.sides);
                }
            }
        }
    }
}

/// **So is one whose end rests inside the face's rim**
/// ([`ties_at_feet`]): the brick of the row above a quarter of the way round
/// the circle, its corner recorded inside the circle's one edge, over the same
/// slopes. Red if a tie is kept of an edge in a face at a foot and the sides let
/// the point through.
#[test]
fn an_edge_in_a_face_at_a_vertex_tied_inside_an_edge_is_refused_at_its_sides() {
    let quarter = Affine3::rotation_about_axis(
        Point3::origin(),
        Vec3::unit_z(),
        core::f64::consts::FRAC_PI_2,
    );
    let block = block_with_a_circle().0;
    let circle = |body: &Body<f64>| {
        let round = |&e: &EdgeKey| {
            let edge = body.edge(e).and_then(|e| e.certified());
            edge.is_some_and(|e| e.carrier().as_circle().is_some())
        };
        body.edges.keys().find(round).unwrap()
    };
    for (slope, want) in slopes() {
        for half in [0.0, core::f64::consts::PI] {
            let body = joined(block.clone(), &placed(&blade(slope, half), &quarter));
            let near = |p: Point3<f64>| about(p.x, 0.0) && about(p.y, 1.0) && about(p.z, 0.0);
            let foot = body.vertex_points().find(|&(_, p)| near(p)).unwrap().0;
            let records: crate::ContactRecords = [crate::Cited::new(
                crate::Contact::of(crate::Cell::Vertex(foot), crate::Cell::Edge(circle(&body)))
                    .unwrap(),
                crate::Cites::decided(0),
            )]
            .into_iter()
            .collect();
            for body in [placed(&body, &off_axes()), body] {
                let read = crate::census::self_ties(&body, &records, false, band());
                assert!(read.unread.is_empty(), "every record reads");
                let tied = !read.ties.feet.is_empty();
                let sides = said(&read.sides);
                assert_eq!((tied, sides), want, "{slope}, {half}: {:?}", read.sides);
            }
        }
    }
}
