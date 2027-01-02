//! **`GeomPred::Offset`** (`docs/SELECT-DESIGN.md` §1, "An entity is where
//! all its points are"): a face, an edge, a vertex or a body is picked by
//! how far its points are from a plane of the body, every one of them, and
//! what ε leaves undecided refuses.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{self, ang, insert, len};
use editor_core::{
    BooleanValue, CancelToken, CapEnd, Cmp, EntityKind, EvalOptions, Evaluation, Formula, GeomPred,
    LoopProgram, NamePat, Node, OffsetIs, ProfileDoc, ProfileProgram, ProgramArcData, ProgramStep,
    ProgramTarget, RecipeNodeId, SegPat, SegTag, SelectRefusal, SelectionRead, Selector,
    StableName, StationMove, ValuePayload, evaluate, face_carrier_kind, face_frame, select_where,
    test_support::{cap_role, in_world, selected, shift},
};
use geom::SurfaceKind;
use geom_core::{Band, Interval, Point3, Tol, UnitVec3, Vec3, test_support::StandIn};
use topo::query::{OffsetOf, offsets};

use Cmp::{Approx, Greater, Less};
use OffsetIs::{At, Max, Min};

fn doc() -> ProfileDoc {
    ProfileDoc::empty_derived("a-selection-by-offset", Tol::witness())
}

fn eval(doc: &ProfileDoc) -> Evaluation<f64> {
    fixture::run(doc, &EvalOptions::default())
}

fn eval_boxed(doc: &ProfileDoc) -> Evaluation<Interval> {
    evaluate::<Interval>(
        doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    )
    .expect("nothing cancels the run")
}

fn every(kind: EntityKind) -> Selector {
    Selector::of(NamePat::of_kind(kind))
}

/// What of `among` is offset so from `from`.
fn ask<T: topo::AtRestPolicy + geom_core::Decide>(
    ev: &Evaluation<T>,
    at: RecipeNodeId,
    from: &StableName,
    among: &Selector,
    is: OffsetIs<f64>,
) -> Result<Vec<StableName>, SelectRefusal> {
    let is = match is {
        At(v) => At(len(v)),
        Min(cmp, v) => Min(cmp, len(v)),
        Max(cmp, v) => Max(cmp, len(v)),
    };
    let from = from.clone();
    select_where(
        ev,
        at,
        among,
        &[GeomPred::Offset { from, is }],
        &doc().var_env::<T>(),
        Tol::witness(),
    )
}

/// `loop_` as a profile, extruded `by`, and its cap at the start.
fn extruded(loop_: LoopProgram<Formula>, by: f64) -> (ProfileDoc, RecipeNodeId, StableName) {
    let (doc, profile) = insert(doc(), profile(loop_));
    let (doc, at) = insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(by),
            slide: editor_core::straight(),
        },
    );
    let start = cap_role(&doc, at, CapEnd::Start, Tol::witness());
    (doc, at, fixture::fname(at, start))
}

fn profile(loop_: LoopProgram<Formula>) -> editor_core::AuthoredNode {
    Node::Profile(ProfileProgram {
        loops: vec![loop_.into()],
        ids: Vec::new(),
        on: None,
    })
}

/// A 1 m cube on its floor.
fn cube() -> (ProfileDoc, RecipeNodeId, StableName) {
    extruded(LoopProgram::rectangle(0.0, 0.0, 1.0, 1.0).unwrap(), 1.0)
}

/// **Every point answers, at both scalars.** Of a cube on its floor, whose
/// normal points down and out of it, each question of its faces, its edges,
/// its corners and the whole of it finds as many as there are.
#[test]
fn every_point_of_a_cube_answers() {
    let (doc, cube, floor) = cube();
    let (plain, boxed) = (eval(&doc), eval_boxed(&doc));
    use EntityKind::{Body, Edge, Face, Vertex};
    for (is, [faces, edges, corners, bodies], what) in [
        (At(0.0), [1, 4, 4, 0], "the floor"),
        (At(-1.0), [1, 4, 4, 0], "the top"),
        // The walls run through it and do not lie there.
        (At(-0.5), [0, 0, 0, 0], "half way up"),
        (Min(Approx, -1.0), [5, 8, 4, 1], "reaches up to the top"),
        (Max(Approx, 0.0), [5, 8, 4, 1], "stands on the floor"),
        (Min(Greater, -1.0), [1, 4, 4, 0], "all of it below the top"),
        (Max(Greater, -1.0), [5, 8, 4, 1], "some of it below the top"),
        (Min(Less, 0.0), [5, 8, 4, 1], "some of it above the floor"),
        (Max(Less, 0.0), [1, 4, 4, 0], "all of it above the floor"),
        (Max(Less, -0.5), [1, 4, 4, 0], "all of it in the top half"),
        (Min(Less, -0.5), [5, 8, 4, 1], "some of it in the top half"),
        (Max(Greater, 0.0), [0; 4], "some of it below the floor"),
    ] {
        for (kind, many) in [
            (Face, faces),
            (Edge, edges),
            (Vertex, corners),
            (Body, bodies),
        ] {
            let found = ask(&plain, cube, &floor, &every(kind), is).unwrap();
            assert_eq!(found.len(), many, "{kind:?}: {what}");
            let boxed = ask(&boxed, cube, &floor, &every(kind), is).unwrap();
            assert_eq!(boxed, found, "{kind:?}, boxed: {what}");
        }
    }
}

/// A flat of half-width 0.6, 0.8 under the centre, closed by the unit arc
/// over the top of it.
fn keyhole() -> LoopProgram<Formula> {
    let pt = |x: f64, y: f64| [len(x), len(y)];
    LoopProgram::Chain(vec![
        ProgramStep::Start(pt(-0.6, -0.8).into()),
        ProgramStep::LineTo(ProgramTarget::Point(pt(0.6, -0.8).into())),
        ProgramStep::ArcTo(ProgramArcData::Center {
            c: pt(0.0, 0.0).into(),
            winding: profile::ArcSweep::Ccw,
            target: ProgramTarget::Start,
        }),
    ])
}

/// The planar face whose outward normal is `dir`, the first of them.
fn facing(ev: &Evaluation<f64>, at: RecipeNodeId, dir: [f64; 3]) -> StableName {
    selected(ev, at, &every(EntityKind::Face))
        .into_iter()
        .filter(|f| face_carrier_kind(ev, at, f) == Ok(SurfaceKind::Plane))
        .find(|f| {
            let pose = face_frame(ev, at, f).unwrap();
            let n = pose.axis * pose.sense.signed(1.0);
            (n - Vec3::new(dir[0], dir[1], dir[2])).norm_squared() < 1e-12
        })
        .unwrap_or_else(|| panic!("a face facing {dir:?}"))
}

/// **A round face or edge reaches past its corners.** A round wall over a
/// flat stands 1.8 m off it, and is widest between its ends. A dome's
/// round wall reaches its pole. Both scalars answer alike.
#[test]
fn a_round_entity_reaches_past_its_corners() {
    let curved = |ev: &Evaluation<f64>, at, found: Vec<StableName>| {
        found
            .into_iter()
            .filter(|f| face_carrier_kind(ev, at, f) != Ok(SurfaceKind::Plane))
            .count()
    };
    let (doc, rod, _) = extruded(keyhole(), 2.0);
    let (plain, boxed) = (eval(&doc), eval_boxed(&doc));
    let flat = facing(&plain, rod, [0.0, -1.0, 0.0]);
    let faces = every(EntityKind::Face);
    let edges = every(EntityKind::Edge);
    for (among, is, many, what) in [
        (&faces, At(0.0), 1, "the flat"),
        (
            &faces,
            Min(Approx, -1.8),
            3,
            "the wall, and both caps' rims",
        ),
        (&faces, Min(Less, -1.8), 0, "past the crest"),
        (&edges, Min(Approx, -1.8), 2, "the two arcs"),
        // The corners of either arc are on the flat.
        (&edges, At(0.0), 4, "the flat's own"),
    ] {
        let found = ask(&plain, rod, &flat, among, is).unwrap();
        assert_eq!(found.len(), many, "{what}");
        assert_eq!(ask(&boxed, rod, &flat, among, is).unwrap(), found, "{what}");
    }

    let pt = |x: f64, y: f64| [len(x), len(y)];
    let quarter = LoopProgram::Chain(vec![
        ProgramStep::Start(pt(0.0, 0.0).into()),
        ProgramStep::LineTo(ProgramTarget::Point(pt(1.0, 0.0).into())),
        ProgramStep::ArcTo(ProgramArcData::Center {
            c: pt(0.0, 0.0).into(),
            winding: profile::ArcSweep::Ccw,
            target: ProgramTarget::Point(pt(0.0, 1.0).into()),
        }),
        ProgramStep::LineTo(ProgramTarget::Start),
    ]);
    let (doc, half) = insert(self::doc(), profile(quarter));
    let (doc, dome) = insert(
        doc,
        fixture::revolve_about(
            half,
            (0.0, 0.0),
            fixture::along_y(),
            ang(core::f64::consts::TAU),
        ),
    );
    let (plain, boxed) = (eval(&doc), eval_boxed(&doc));
    let disc = facing(&plain, dome, [0.0, -1.0, 0.0]);
    let found = ask(&plain, dome, &disc, &faces, Min(Approx, -1.0)).unwrap();
    assert!(!found.is_empty(), "the dome reaches its pole");
    assert_eq!(
        ask(&boxed, dome, &disc, &faces, Min(Approx, -1.0)).unwrap(),
        found
    );
    assert_eq!(curved(&plain, dome, found.clone()), found.len());
}

/// **A bare offset is a no as soon as one end is off**, whatever is
/// undecided of the other, and refuses only where neither end is off and
/// one is undecided. An end that is asked for by itself refuses where it is
/// undecided.
#[test]
fn a_bare_offset_is_a_no_once_one_end_is_off() {
    let (doc, cube, floor) = cube();
    let ev = eval(&doc);
    let tol = Tol::witness().get();
    let sliver = tol.eps * (1.0 + tol.k) / 2.0;
    let of = |tag| Selector::of(NamePat::of_kind(EntityKind::Face).seg(SegPat::tag(tag)));
    let (walls, caps) = (of(SegTag::Lateral), of(SegTag::Cap));
    let ask = |among, is| ask(&ev, cube, &floor, among, is);

    // A wall's foot is in the band of the length and its head is not.
    assert!(ask(&walls, At(sliver)).unwrap().is_empty());
    assert!(ask(&walls, At(-1.0 - sliver)).unwrap().is_empty());
    for (among, is) in [
        // Both ends of the floor are in the band.
        (&caps, At(sliver)),
        (&walls, Max(Approx, sliver)),
        (&walls, Max(Less, sliver)),
        (&walls, Min(Greater, -1.0 - sliver)),
    ] {
        let refusal = ask(among, is).unwrap_err();
        let SelectRefusal::InBand { read, name, .. } = &refusal else {
            panic!("{is:?}: {refusal:?}");
        };
        assert_eq!(*read, SelectionRead::Offset, "{is:?}");
        assert_eq!(name.kind, EntityKind::Face);
    }
}

/// **Bounds that do not close refuse where the value is between them, and
/// only there.** A square swept over an arch by a spline: nothing reads its
/// top exactly. Its spring line, which its sections state, is read all the
/// same.
#[test]
fn an_end_its_bounds_do_not_settle_refuses_as_a_straddle() {
    use core::f64::consts::{FRAC_PI_2, PI};
    let square = || profile(LoopProgram::rectangle(1.5, 0.5, 1.0, 1.0).unwrap());
    let (doc, first) = insert(doc(), square());
    let (doc, over) = insert(doc, square());
    let (doc, last) = insert(doc, square());
    let section = |profile: RecipeNodeId, by: f64| editor_core::LoftSection {
        id: None,
        profile: profile.into(),
        station: vec![StationMove::Spin {
            about: editor_core::Axis3::Y,
            by: ang(-by),
        }],
    };
    let (doc, arch) = insert(
        doc,
        Node::Loft {
            first: first.into(),
            then: vec![section(over, FRAC_PI_2), section(last, PI)],
            matching: editor_core::LoftMatch::InOrder,
            v_degree: Formula::count(2),
            first_id: None,
        },
    );
    let ev = eval(&doc);
    let foot = facing(&ev, arch, [0.0, 0.0, -1.0]);
    let body = match ev.value(arch).map(|v| &v.payload) {
        Some(ValuePayload::Body(body)) => body.body(),
        Some(ValuePayload::Boolean(BooleanValue::Body { body, .. })) => body.body(),
        _ => panic!("the arch is not one body: {:?}", ev.stand(arch)),
    };
    let band = Band::linear(Tol::witness()).unwrap();
    let down = UnitVec3::new(Vec3::new(0.0, 0.0, -1.0), StandIn::Reading, band).unwrap();
    let top = offsets(body, OffsetOf::Body, (Point3::origin(), down), band)
        .unwrap()
        .min;
    assert!(top.above - top.below > 1e-6, "a loose bound: {top:?}");
    let between = 0.5 * (top.below + top.above);

    let whole = every(EntityKind::Body);
    for is in [
        Min(Approx, between),
        Min(Less, between),
        Min(Greater, between),
    ] {
        let refusal = ask(&ev, arch, &foot, &whole, is).unwrap_err();
        let said = refusal.to_string();
        assert!(said.contains("put a kind ahead of the offset"), "{said}");
        let SelectRefusal::InBand { read, .. } = refusal else {
            panic!("a straddle: {refusal:?}");
        };
        assert_eq!(read, SelectionRead::OffsetStraddle, "{is:?}");
    }
    for (is, holds) in [
        (Min(Less, top.above + 0.01), true),
        (Min(Greater, top.above + 0.01), false),
        (Min(Approx, top.above + 0.01), false),
        (Min(Greater, top.below - 0.01), true),
        (Min(Less, top.below - 0.01), false),
        // The other end is off, so the loose one is not needed.
        (At(-1.0), false),
    ] {
        let found = ask(&ev, arch, &foot, &whole, is).unwrap();
        assert_eq!(!found.is_empty(), holds, "{is:?}");
    }
}

/// **The plane is read into the candidate's own frame.** A family read
/// whole holds each copy in a frame of its own, so one copy's wall stands
/// turned to the others. Of three boxes a third of a turn apart, from the
/// outer wall of one, the others stand where the turn puts them.
#[test]
fn a_plane_turns_into_each_copys_own_frame() {
    let (doc, block, _) = extruded(LoopProgram::rectangle(1.5, 0.5, 1.0, 1.0).unwrap(), 1.0);
    let (doc, _, ring) = fixture::ring(doc, block, ("k", 3), editor_core::TargetAxis::Z);
    let ev = eval(&doc);
    let outer = facing(&ev, ring, [1.0, 0.0, 0.0]);
    let bodies = every(EntityKind::Body);
    // The two others' offsets run from −(2 + 1 + √3⁄2) to −(2 + ½), and
    // from −(2 + 1) to −(2 + ½ − √3⁄2).
    let rise = 0.75_f64.sqrt();
    for (is, many) in [
        (Max(Approx, 0.0), 1),
        (Min(Approx, -1.0), 1),
        (Min(Approx, -3.0 - rise), 1),
        (Max(Approx, -2.5), 1),
        (Min(Approx, -3.0), 1),
        (Max(Approx, -2.5 + rise), 1),
        (Max(Less, -1.0), 2),
    ] {
        let found = ask(&ev, ring, &outer, &bodies, is).unwrap();
        assert_eq!(found.len(), many, "{is:?}");
    }
}

/// **A wall is told from the wall beside it by where all of it is**, on a
/// body whose far side is cut away: of the two faces that face out along
/// `x` in an L-shaped block, the step's is the one 1 m behind the outer.
#[test]
fn a_step_is_found_by_its_offset_from_the_outer_wall() {
    let step = LoopProgram::polygon([
        (0.0, 0.0),
        (3.0, 0.0),
        (3.0, 1.0),
        (2.0, 1.0),
        (2.0, 2.0),
        (0.0, 2.0),
    ])
    .unwrap();
    let (doc, at, _) = extruded(step, 1.0);
    let ev = eval(&doc);
    let outer = facing(&ev, at, [1.0, 0.0, 0.0]);
    let faces = every(EntityKind::Face);
    let out = selected(&ev, at, &faces)
        .into_iter()
        .filter(|f| {
            let pose = face_frame(&ev, at, f).unwrap();
            (pose.axis * pose.sense.signed(1.0)).x > 0.5
        })
        .collect::<Vec<_>>();
    assert_eq!(out.len(), 2, "the outer wall and the step's");
    let found = ask(&ev, at, &outer, &faces, At(-1.0)).unwrap();
    assert_eq!(found.len(), 1);
    assert!(out.contains(&found[0]) && found[0] != outer);
}

/// `loops`, each extruded `by` and set at its place, and their union.
fn union(parts: [(LoopProgram<Formula>, f64, [f64; 3]); 2]) -> (ProfileDoc, RecipeNodeId) {
    let mut doc = doc();
    let members = parts.map(|(loop_, by, at)| {
        let (next, drawn) = insert(doc.clone(), profile(loop_));
        let (next, made) = insert(
            next,
            Node::Extrude {
                profile: drawn.into(),
                distance: len(by),
                slide: editor_core::straight(),
            },
        );
        let made = editor_core::Operand::output(made, 0);
        let (next, put) = in_world(next, made, &shift(at), Tol::witness());
        doc = next;
        put.into()
    });
    insert(
        doc,
        Node::Union {
            members: editor_core::Bodies::spelled(members.to_vec()),
        },
    )
}

/// **The order in which a union was written is not where its faces are.** A
/// 2 m box answers as one block and as its two halves, whichever is listed
/// first.
#[test]
fn a_unions_order_moves_no_answer() {
    let half = |x| {
        let square = LoopProgram::rectangle(0.0, 0.0, 1.0, 1.0).unwrap();
        (square, 1.0, [x, 0.0, 0.0])
    };
    let whole = extruded(LoopProgram::rectangle(0.0, 0.0, 2.0, 1.0).unwrap(), 1.0);
    for (doc, at) in [
        (whole.0, whole.1),
        union([half(0.5), half(1.5)]),
        union([half(1.5), half(0.5)]),
    ] {
        let ev = eval(&doc);
        let end = facing(&ev, at, [-1.0, 0.0, 0.0]);
        for (kind, is, many) in [
            (EntityKind::Face, Max(Less, -0.5), 1),
            (EntityKind::Face, Min(Less, -0.5), 5),
            (EntityKind::Edge, Max(Less, -0.5), 4),
            (EntityKind::Edge, Min(Less, -0.5), 8),
        ] {
            let found = ask(&ev, at, &end, &every(kind), is).unwrap();
            assert_eq!(found.len(), many, "{kind:?} {is:?}");
        }
    }
}

/// Two rods stacked answer alike, whichever is listed first.
#[test]
fn a_stacks_order_moves_no_answer() {
    let rod = |z| {
        let circle = LoopProgram::circle(0.0, 0.0, 0.5).unwrap();
        (circle, 1.0, [0.0, 0.0, z])
    };
    let [up, down] = [[rod(0.0), rod(1.0)], [rod(1.0), rod(0.0)]].map(|parts| {
        let (doc, at) = union(parts);
        let ev = eval(&doc);
        let floor = facing(&ev, at, [0.0, 0.0, -1.0]);
        [
            (Max(Approx, 0.0), 2),
            (Min(Approx, -2.0), 2),
            (Min(Greater, -0.5), 1),
            (Max(Less, -0.5), 1),
        ]
        .map(|(is, least)| {
            let found = ask(&ev, at, &floor, &every(EntityKind::Face), is)
                .unwrap()
                .len();
            assert!(found >= least, "{is:?}: {found}");
            found
        })
    });
    assert_eq!(up, down);
}

/// **A cut's face is where its edges end it**, and not where the cut's plane
/// was stored: a 10 m block cut in half answers alike wherever it stands.
#[test]
fn a_splits_cut_face_answers_alike_wherever_the_part_stands() {
    for x in [-40.0, 0.0, 10.0] {
        let square = LoopProgram::rectangle(x, 10.0, 10.0, 10.0).unwrap();
        let (doc, block, _) = extruded(square, 10.0);
        let tool = fixture::plane_on_frame(&doc, block, [x, 0.0, 0.0], [1.0, 0.0, 0.0]);
        let (doc, split) = insert(
            doc,
            Node::Split {
                target: block.into(),
                tool,
            },
        );
        let ev = eval(&doc);
        let halves = [0, 1].map(|half| {
            let out = doc.output(split, half).unwrap();
            let faces = selected(&ev, out, &every(EntityKind::Face));
            let facing = |dir: [f64; 3]| {
                let is = |f: &&StableName| {
                    let pose = face_frame(&ev, out, f).unwrap();
                    let n = pose.axis * pose.sense.signed(1.0);
                    (n - Vec3::new(dir[0], dir[1], dir[2])).norm_squared() < 1e-12
                };
                faces.iter().find(is).unwrap().clone()
            };
            let side = facing([0.0, -1.0, 0.0]);
            let ends = [facing([1.0, 0.0, 0.0]), facing([-1.0, 0.0, 0.0])];
            let among = every(EntityKind::Face);
            let ask = |is: OffsetIs<f64>| {
                let value = match is {
                    At(v) => At(len(v)),
                    Min(cmp, v) => Min(cmp, len(v)),
                    Max(cmp, v) => Max(cmp, len(v)),
                };
                let atom = GeomPred::Offset {
                    from: side.clone(),
                    is: value,
                };
                let params = self::doc().var_env::<f64>();
                select_where(&ev, out, &among, &[atom], &params, Tol::witness()).unwrap()
            };
            for (is, holds) in [
                (Max(Approx, 0.0), true),
                (Min(Approx, -10.0), true),
                (At(0.0), false),
                (At(-5.0), false),
            ] {
                let found = ask(is);
                for end in &ends {
                    assert_eq!(found.contains(end), holds, "{x} {is:?}");
                }
            }
            faces.len()
        });
        assert_eq!(halves, [6, 6]);
    }
}
