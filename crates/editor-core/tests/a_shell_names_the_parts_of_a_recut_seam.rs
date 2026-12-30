//! **A document shells a cross-drilled rod whose seams the inset carries
//! into the hole**, has it measured and meshed, and names every part.
//!
//! The rod's radius is 10 mm and the hole's 6 mm, its seams at 40.1° from
//! the hole's axis: clear of it on the rod, and on the walls inset by 1 mm
//! run into by it (`9·sin 40.1° = 5.80 < 7`). Each seam of the cavity is in
//! two pieces, which no edge of the rod is.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::corpus::{self, body_of, eval, failures};
use crate::fixture::{self, ang, len, len2, minted};
use editor_core::pose::{PoseRole, RoleRead};
use editor_core::test_support::{axes_at, frame_on};
use editor_core::{
    Bodies, CapEnd, DocEdit, EntityKind, LoopProgram, MeasurePrimitive, Node, NodeErrorKind,
    Operand, ProfileDoc, ProfileProgram, RecipeNodeId, Resolution, ResolveError, RoleSeg, SlotId,
    StableName, ValuePayload,
    names::{EntityKey, Entry, Qualifier, Sense},
    program::DrawnOn,
};
use geom_core::Tol;
use topo::{Opening, OpeningMode};

const ROD: f64 = 0.010;
const HOLE: f64 = 0.006;
const LONG: f64 = 0.060;

/// The rod, its outline in `arcs` arcs from `phase` degrees round, less a
/// hole of radius `hole`, shelled by `t`, and the distance between the
/// cavity's two flat ends: the rod, the cut, the shell and the measure.
fn document(t: f64, outline: (u32, f64), hole: f64) -> (ProfileDoc, [RecipeNodeId; 4]) {
    let (mut r, [rod, cut]) = drilled(outline, hole, &[0.0]);
    let shell = r.insert(Node::shell(Operand::output(cut, 0), len(t), None));
    let ends = [CapEnd::Start, CapEnd::End].map(|end| {
        minted(
            EntityKind::Face,
            shell,
            RoleSeg::Inner(cap(rod, end).into()),
        )
    });
    let (doc, measure) = fixture::measure_node(
        &r.doc,
        MeasurePrimitive::Distance { a: 0, b: 1 },
        ends.map(fixture::sited_ref).to_vec(),
    );
    (doc, [rod, cut, shell, measure])
}

/// The flat face at `end` of the extrusion `rod`.
fn cap(rod: RecipeNodeId, end: CapEnd) -> StableName {
    minted(EntityKind::Face, rod, RoleSeg::Cap(end))
}

/// Both flat ends of the extrusion `rod`.
fn caps(rod: RecipeNodeId) -> [StableName; 2] {
    [CapEnd::Start, CapEnd::End].map(|end| cap(rod, end))
}

/// [`document`]'s rod with a hole at each of the heights `at` over its middle:
/// the rod, and the last of the cuts.
fn drilled(
    (arcs, phase): (u32, f64),
    hole: f64,
    at: &[f64],
) -> (corpus::Recorder, [RecipeNodeId; 2]) {
    let mut r = corpus::Recorder::new();
    let extruded = |r: &mut corpus::Recorder, outline: LoopProgram<editor_core::Formula>, on| {
        let profile = r.insert(Node::Profile(ProfileProgram {
            loops: vec![outline.into()],
            ids: Vec::new(),
            on,
        }));
        r.insert(Node::Extrude {
            profile: profile.into(),
            distance: len(LONG),
            slide: editor_core::straight(),
        })
    };
    let round = LoopProgram::CircleSplit {
        centre: len2([0.0, 0.0]),
        radius: len(ROD),
        n: arcs,
        phase: ang(phase.to_radians()),
    };
    let rod = extruded(&mut r, round, None);
    let mut cut = rod;
    for up in at {
        let across = axes_at(
            [-LONG / 2.0, 0.0, LONG / 2.0 + up],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
        );
        let frame = frame_on(&r.doc, &Operand::output(rod, 0), &across, Tol::witness());
        let bit = extruded(
            &mut r,
            LoopProgram::circle(0.0, 0.0, hole).unwrap(),
            Some(DrawnOn {
                frame,
                faces: Vec::new(),
            }),
        );
        cut = r.insert(Node::Subtract {
            from: cut.into(),
            tool: bit.into(),
        });
    }
    (r, [rod, cut])
}

/// `body` shelled by `t`, with its two flat `ends` open or not: the document,
/// and the shell. Each open end's rim is that face's `Rim`, one
/// thing.
fn shelled(
    mut r: corpus::Recorder,
    (body, ends): (RecipeNodeId, [StableName; 2]),
    t: f64,
    open: bool,
) -> (ProfileDoc, RecipeNodeId, editor_core::Evaluation<f64>) {
    let opened = open.then(|| Opening::of(ends.clone(), OpeningMode::Flat));
    let shell = r.insert(Node::shell(Operand::output(body, 0), len(t), opened));
    let ev = eval::<f64>(&r.doc);
    let bad = failures(&ev);
    assert!(bad.is_empty(), "open: {open}:\n{}", bad.join("\n"));
    let table = ev.table_at(shell).expect("evaluated");
    for end in ends {
        let rim = minted(EntityKind::Face, shell, RoleSeg::Rim(end.clone().into()));
        let twin = minted(EntityKind::Face, shell, RoleSeg::Inner(end.into()));
        let held = [rim, twin].map(|name| matches!(table.lookup(&name), Some(Entry::Unique(_))));
        assert_eq!(held, [open, !open], "a rim, or a twin");
    }
    (r.doc, shell, ev)
}

/// What a rod of radius `r` and one of radius `hole`, their axes crossing
/// square, have in common: `∫ 4·h(y)·√(r² − y²) dy` over the thinner's disc.
fn common(r: f64, hole: f64) -> f64 {
    let n = 4000;
    let step = core::f64::consts::PI / f64::from(n);
    (0..n)
        .map(|i| {
            let (sin, cos) = ((f64::from(i) + 0.5) * step).sin_cos();
            4.0 * (hole * sin).powi(2) * (r * r - (hole * cos).powi(2)).sqrt() * step
        })
        .sum()
}

/// The rod less the hole, inset by `by`, whose hole is grown by it.
fn volume(by: f64) -> f64 {
    let r = ROD - by;
    core::f64::consts::PI * r * r * (LONG - 2.0 * by) - common(r, HOLE + by)
}

/// **The pieces of a cavity's seam are named for the seam and by their
/// ends**, and the corners the hole made by the seam and the hole's wall,
/// the two of one seam told apart by its sense there. The part measures and
/// meshes, and with a wall too thin to bring the seams to the hole each
/// seam's twin has the seam's name alone.
#[test]
fn a_recut_seams_pieces_are_named_measured_and_meshed() {
    let t = 0.001;
    let (doc, [_, cut, shell, measure]) = document(t, (2, 40.1), HOLE);
    let ev = eval::<f64>(&doc);
    let bad = failures(&ev);
    assert!(bad.is_empty(), "the shelled rod:\n{}", bad.join("\n"));

    let table = ev.table_at(shell).expect("evaluated");
    let mut pieces: std::collections::BTreeMap<StableName, usize> = Default::default();
    let mut senses = Vec::new();
    for (name, entry) in table.iter() {
        assert!(matches!(entry, Entry::Unique(_)), "{name:?} is one thing");
        // The rod and its hole keep the names they had.
        if name.node != shell {
            continue;
        }
        match &name.path[..] {
            // A piece of a loop's twin is one too: its line lies on the hole.
            [RoleSeg::Inner(of), RoleSeg::Fragment(Qualifier::Ends(ends))]
                if ends.iter().any(|v| matches!(v.path[0], RoleSeg::Inner(_)))
                    && ends
                        .iter()
                        .any(|v| matches!(v.path[0], RoleSeg::Crossing { .. })) =>
            {
                *pieces.entry(of.name().clone()).or_default() += 1;
            }
            [RoleSeg::Crossing { edge, face, sense }] => {
                assert!(matches!(edge.name().path[0], RoleSeg::Inner(_)), "{name:?}");
                assert!(matches!(face.name().path[0], RoleSeg::Inner(_)), "{name:?}");
                senses.push((edge.name().clone(), sense.clone()));
            }
            _ => {}
        }
    }
    senses.sort();
    let seams: Vec<StableName> = senses.iter().map(|s| s.0.clone()).collect();
    assert_eq!(senses.len(), 4, "two seams, each cut once: {senses:?}");
    assert_eq!(seams[0], seams[1]);
    assert_eq!(seams[2], seams[3]);
    for pair in senses.chunks(2) {
        assert_eq!([&pair[0].1, &pair[1].1], [&Sense::Enters, &Sense::Leaves]);
    }
    for seam in [&seams[0], &seams[2]] {
        let RoleSeg::Inner(of) = &seam.path[0] else {
            unreachable!("read above")
        };
        assert_eq!(pieces.get(of.name()), Some(&2), "{of:?} is in two pieces");
        assert!(ev.table_at(cut).unwrap().lookup(of.name()).is_some());
        assert!(
            table.lookup(seam).is_none(),
            "no one edge is the whole seam"
        );
    }

    let tol = Tol::witness();
    let body = topo::test_support::finished("the shell", body_of(&ev, shell).clone(), tol);
    let read = topo::mass_properties(&body, tol, topo::test_support::pinned_resolution(tol))
        .expect("it measures")
        .enclosure;
    let want = volume(0.0) - volume(t);
    // The loops are fits, within ε of walls of 6e-3 m².
    let pad = 1e-9 * want + 6e-3 * tol.eps();
    assert!(
        (read.volume - want).abs() <= pad,
        "{}, want {want}",
        read.volume
    );
    match &ev.usable(measure).unwrap().payload {
        ValuePayload::Measure { value, .. } => {
            assert!((value - (LONG - 2.0 * t)).abs() <= 1e-12, "{value}");
        }
        other => panic!("a measure is a {}", other.kind_name()),
    }
    let mesh = mesh::tessellate(&body, 1e-4, tol).expect("it meshes");
    assert_eq!(mesh::validate::check_mesh(&mesh), Ok(()));
    mesh::validate::check_volume(&mesh, want, read.surface_area, 1e-4).expect("its volume");

    let thin = DocEdit::SetParam {
        node: shell,
        slot: SlotId::ShellThickness,
        value: len(0.0001).into(),
        fresh: Vec::new(),
    };
    let (doc, _) = fixture::step(doc, thin);
    let ev = eval::<f64>(&doc);
    let table = ev.table_at(shell).expect("evaluated");
    for seam in [&seams[0], &seams[2]] {
        assert!(table.lookup(seam).is_some(), "the whole seam's twin");
    }
}

/// **A rod drawn in three arcs shells with a hole through it**, where the
/// inset brings the hole to more than one of the arcs' corners: the wall's
/// three faces are three on the cavity, each named for its own.
#[test]
fn a_drilled_rod_of_three_arcs_shells_with_its_names() {
    let (doc, [_, cut, shell, _]) = document(0.001, (3, -30.0), 0.0045);
    let ev = eval::<f64>(&doc);
    let bad = failures(&ev);
    assert!(bad.is_empty(), "the shelled rod:\n{}", bad.join("\n"));
    let faces = |node| {
        let entries = ev.table_at(node).expect("evaluated").iter();
        entries
            .filter(|(name, entry)| {
                assert!(matches!(entry, Entry::Unique(_)), "{name:?} is one thing");
                name.kind == EntityKind::Face
            })
            .count()
    };
    assert_eq!(faces(shell), 2 * faces(cut));
}

/// **A run cut in two and united again, a branch over the joint, shells by a
/// wall that uncovers a seam there.** The union keeps the circle that the
/// halves meet at. On the cavity a seam that the branch covered ends on that
/// circle, and the corner is named by the seam's twin and the twin of the
/// other half's wall.
///
/// The seam is `10·sin 35° = 5.74` mm off the branch's axis, inside its 6 mm,
/// and on the inset walls `9·sin 35° = 5.16`, outside its 5.
#[test]
fn a_seam_that_ends_on_a_joint_of_two_lengths_has_a_corner_named_for_both() {
    let t = 0.001;
    let mut r = corpus::Recorder::new();
    let rod = |r: &mut corpus::Recorder, radius, phase: f64, long, on| {
        let round = LoopProgram::CircleSplit {
            centre: len2([0.0, 0.0]),
            radius: len(radius),
            n: 2,
            phase: ang(phase.to_radians()),
        };
        let profile = r.insert(Node::Profile(ProfileProgram {
            loops: vec![round.into()],
            ids: Vec::new(),
            on,
        }));
        r.insert(Node::Extrude {
            profile: profile.into(),
            distance: len(long),
            slide: editor_core::straight(),
        })
    };
    let half = LONG / 2.0;
    let whole = rod(&mut r, ROD, 35.0, LONG, None);
    let on_run = Operand::output(whole, 0);
    let (x, y, z) = ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]);
    let middle = frame_on(
        &r.doc,
        &on_run,
        &axes_at([0.0, 0.0, half], x, y),
        Tol::witness(),
    );
    let split = r.insert(Node::Split {
        target: whole.into(),
        tool: RoleRead::through(middle, PoseRole::Xy),
    });
    let out = frame_on(
        &r.doc,
        &on_run,
        &axes_at([0.0, 0.0, half], y, z),
        Tol::witness(),
    );
    let drawn = DrawnOn {
        frame: out,
        faces: Vec::new(),
    };
    let branch = rod(&mut r, HOLE, -13.0, half, Some(drawn));
    let members = [0, 1].map(|i| Operand::output(split, i).into());
    let run = r.insert(Node::Union {
        members: Bodies::spelled(members.to_vec()),
    });
    let tee = r.insert(Node::Union {
        members: Bodies::spelled(vec![run.into(), branch.into()]),
    });
    let shell = r.insert(Node::shell(Operand::output(tee, 0), len(t), None));
    let ev = eval::<f64>(&r.doc);
    let undecided = |kind: &NodeErrorKind| match kind {
        NodeErrorKind::Boolean { error, .. } => {
            matches!(**error, topo::BooleanError::Escalated(_))
        }
        _ => false,
    };
    if Tol::witness().eps() > 1e-7 && ev.node_error(tee).is_some_and(|e| undecided(&e.kind)) {
        test_utils::vacuity::stood_down("the shelled run", "its union is undecided");
        return;
    }
    let bad = failures(&ev);
    assert!(bad.is_empty(), "the shelled run:\n{}", bad.join("\n"));

    let table = ev.table_at(shell).expect("evaluated");
    let source = ev.table_at(tee).expect("evaluated");
    let mut crossings = 0;
    for (name, entry) in table.iter() {
        assert!(matches!(entry, Entry::Unique(_)), "{name:?} is one thing");
        if name.node != shell {
            continue;
        }
        let [RoleSeg::Crossing { edge, face, .. }] = &name.path[..] else {
            continue;
        };
        for of in [edge.name(), face.name()] {
            let [RoleSeg::Inner(of)] = &of.path[..] else {
                panic!("{name:?} is made of twins")
            };
            assert!(source.lookup(of.name()).is_some(), "{name:?}");
            assert_ne!(of.name().node, branch, "both are the run's: {name:?}");
        }
        assert!(table.lookup(face.name()).is_some(), "{name:?}");
        crossings += 1;
    }
    assert!(crossings > 0, "a seam has an end that no old corner is");

    let tol = Tol::witness();
    let body = topo::test_support::finished("the shell", body_of(&ev, shell).clone(), tol);
    let read = topo::mass_properties(&body, tol, topo::test_support::pinned_resolution(tol))
        .expect("it measures")
        .enclosure;
    let solid = |by: f64| {
        let (r, b) = (ROD - by, HOLE - by);
        core::f64::consts::PI * (r * r * (LONG - 2.0 * by) + b * b * (half - by))
            - common(r, b) / 2.0
    };
    let want = solid(0.0) - solid(t);
    let pad = 1e-9 * want + 6e-3 * tol.eps();
    assert!(
        (read.volume - want).abs() <= pad,
        "{}, want {want}",
        read.volume
    );
}

/// **A face that the inset parts is two on the cavity, each its twin's name
/// and the edges it keeps**, and never the twin's name alone. The rod's four
/// corners are at 45° to the hole, `10·sin 45° = 7.07` clear of its 6 mm on the
/// rod and `9·sin 45° = 6.36` inside its 7 on the inset walls, so the two faces
/// that the hole goes through are in two pieces each, one to an end of the rod.
#[test]
fn a_parted_faces_pieces_are_named_for_the_edges_they_keep() {
    for open in [false, true] {
        parted_faces_are_named(open);
    }
}

fn parted_faces_are_named(open: bool) {
    let (r, [rod, cut]) = drilled((4, 45.0), HOLE, &[0.0]);
    let (_, shell, ev) = shelled(r, (cut, caps(rod)), 0.001, open);
    let table = ev.table_at(shell).expect("evaluated");
    let source = ev.table_at(cut).expect("evaluated");
    let mut pieces: std::collections::BTreeMap<StableName, Vec<Vec<StableName>>> =
        Default::default();
    for (name, entry) in table.iter() {
        assert!(matches!(entry, Entry::Unique(_)), "{name:?} is one thing");
        if name.node != shell || name.kind != EntityKind::Face {
            continue;
        }
        match &name.path[..] {
            [RoleSeg::Inner(of)] => assert!(source.lookup(of.name()).is_some(), "{name:?}"),
            [
                RoleSeg::Inner(of),
                RoleSeg::Fragment(Qualifier::Keeps(lines)),
            ] => {
                assert!(source.lookup(of.name()).is_some(), "{name:?}");
                pieces
                    .entry(of.name().clone())
                    .or_default()
                    .push(lines.clone());
            }
            [RoleSeg::Rim(_)] => {}
            _ => panic!("{name:?} is a twin or a piece of one"),
        }
    }
    assert_eq!(pieces.len(), 2, "{pieces:#?}");
    for (of, kept) in &pieces {
        assert_eq!(kept.len(), 2, "{of:?}");
        // The two seams bound both, and the rim of one end of the rod each.
        let both = kept[0].iter().filter(|line| kept[1].contains(line));
        assert!(both.count() >= 2, "{kept:#?}");
        assert!(
            kept[0].iter().any(|line| !kept[1].contains(line))
                && kept[1].iter().any(|line| !kept[0].contains(line)),
            "{kept:#?}"
        );
        let whole = minted(EntityKind::Face, shell, RoleSeg::Inner(of.clone().into()));
        assert!(table.lookup(&whole).is_none(), "no one face is the twin");
    }
}

/// **Two faces that the inset makes one have one twin, their `Merged` set.**
/// The rod's corners at 30° either side of the branch run into it on the rod,
/// `10·sin 30° = 5` inside its 5.3 mm, and past it on the inset walls, `4.5`
/// outside its 4.3. So the faces between them at the branch's two ends are
/// one round it.
#[test]
fn a_joined_faces_twin_is_named_for_both() {
    for open in [false, true] {
        joined_faces_are_named(open);
    }
}

fn joined_faces_are_named(open: bool) {
    let mut r = corpus::Recorder::new();
    let rod = |r: &mut corpus::Recorder, radius, (n, phase): (u32, f64), long, on| {
        let round = LoopProgram::CircleSplit {
            centre: len2([0.0, 0.0]),
            radius: len(radius),
            n,
            phase: ang(phase.to_radians()),
        };
        let profile = r.insert(Node::Profile(ProfileProgram {
            loops: vec![round.into()],
            ids: Vec::new(),
            on,
        }));
        r.insert(Node::Extrude {
            profile: profile.into(),
            distance: len(long),
            slide: editor_core::straight(),
        })
    };
    let run = rod(&mut r, ROD, (6, 30.0), LONG, None);
    let out = frame_on(
        &r.doc,
        &Operand::output(run, 0),
        &axes_at([0.0, 0.0, LONG / 2.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]),
        Tol::witness(),
    );
    let drawn = DrawnOn {
        frame: out,
        faces: Vec::new(),
    };
    let branch = rod(&mut r, 0.0053, (2, -13.0), LONG / 2.0, Some(drawn));
    let tee = r.insert(Node::Union {
        members: Bodies::spelled(vec![run.into(), branch.into()]),
    });
    let member = r.doc.output(run, 0).expect("the run's body");
    let ends = caps(run).map(|end| fixture::member_face(tee, member, end));
    let (_, shell, ev) = shelled(r, (tee, ends), 0.001, open);
    let table = ev.table_at(shell).expect("evaluated");
    let source = ev.table_at(tee).expect("evaluated");
    let mut joined = Vec::new();
    for (name, entry) in table.iter() {
        assert!(matches!(entry, Entry::Unique(_)), "{name:?} is one thing");
        if name.node != shell || name.kind != EntityKind::Face {
            continue;
        }
        match &name.path[..] {
            [RoleSeg::Inner(of)] => assert!(source.lookup(of.name()).is_some(), "{name:?}"),
            [RoleSeg::Merged(of)] => joined.push(of.clone()),
            [RoleSeg::Rim(_)] => {}
            _ => panic!("{name:?} is a twin or a set of them"),
        }
    }
    let [of] = &joined[..] else {
        panic!("one face is two: {joined:#?}")
    };
    assert_eq!(of.len(), 2, "{of:#?}");
    for twin in of.iter() {
        assert!(table.lookup(twin).is_none(), "{twin:?} is in the set");
        let [RoleSeg::Inner(face)] = &twin.path[..] else {
            panic!("{twin:?} is a twin")
        };
        assert!(source.lookup(face.name()).is_some(), "{twin:?}");
    }
}

/// **A part of a face that a hole cuts through is told by its edges, some of
/// which the face never had.** The rod is in 36 arcs, their corners 10° apart
/// from 8° round, and its hole of 6 mm reaches 36.9° up it. The hole of 7 mm in
/// the inset walls reaches 51.1°, over arcs that it did not touch, and parts them.
/// Both parts of such an arc border the hole's one wall. The edges that bound
/// each are its own, and one of them is where the hole met the arc's neighbour.
#[test]
fn a_face_that_a_hole_grows_over_is_parted_into_two_names() {
    let (r, [rod, cut]) = drilled((36, 8.0), HOLE, &[0.0]);
    let (_, shell, ev) = shelled(r, (cut, caps(rod)), 0.001, false);
    let table = ev.table_at(shell).expect("evaluated");
    let source = ev.table_at(cut).expect("evaluated");
    let body = body_of(&ev, cut);
    // The names of the edges round the face called `of`, before the shell.
    let round = |of: &StableName| -> Vec<StableName> {
        let Some(Entry::Unique(face)) = source.lookup(of) else {
            panic!("{of:?} is one face")
        };
        let EntityKey::Face(face) = face.key else {
            panic!("{of:?} is a face")
        };
        let edges = source.iter().filter(|(_, entry)| match entry {
            Entry::Unique(e) => match e.key {
                EntityKey::Edge(e) => topo::edge_faces(&body, e).contains(&face),
                _ => false,
            },
            _ => false,
        });
        edges.map(|(name, _)| name.clone()).collect()
    };
    let mut parts: std::collections::BTreeMap<StableName, Vec<Vec<StableName>>> =
        Default::default();
    for (name, entry) in table.iter() {
        assert!(matches!(entry, Entry::Unique(_)), "{name:?} is one thing");
        if name.node == shell
            && name.kind == EntityKind::Face
            && let [
                RoleSeg::Inner(of),
                RoleSeg::Fragment(Qualifier::Keeps(lines)),
            ] = &name.path[..]
        {
            let of = parts.entry(of.name().clone()).or_default();
            of.push(lines.clone());
        }
    }
    assert!(!parts.is_empty());
    let mut foreign = 0;
    for (of, kept) in &parts {
        assert_eq!(kept.len(), 2, "{of:?}");
        assert_ne!(kept[0], kept[1], "{of:?}");
        let own = round(of);
        let twin_of_own = |line: &StableName| match &line.path[..] {
            // A line is cited without what says which piece of it is meant.
            [RoleSeg::Inner(edge)] => (own.iter()).any(|e| {
                let line = edge.name().path.iter();
                e.node == edge.name().node && line.zip(&e.path).all(|(a, b)| a == b)
            }),
            _ => false,
        };
        foreign += usize::from(kept.iter().flatten().any(|line| !twin_of_own(line)));
    }
    assert!(
        foreign > 0,
        "a part has an edge that its face never had: {parts:#?}"
    );
}

/// **A corner beside two faces that the inset makes one is named for both.**
/// The run is in two lengths. The upper is in six arcs with corners at 30°, and
/// a branch of 5.3 mm on it runs over two of them, so the faces between those at
/// the branch's two ends are one on the inset walls. A second branch covers the
/// circle where the lengths meet. The lower length's cut, at 29.2°, ends in that
/// branch, and on the inset walls, `9·sin 29.2° = 4.39` past its 4.3, runs on to
/// the circle, where it meets those two faces in one.
#[test]
fn a_corner_beside_a_joined_face_is_named_for_both() {
    let mut r = corpus::Recorder::new();
    let rod = |r: &mut corpus::Recorder, radius, (n, phase): (u32, f64), long, on| {
        let round = LoopProgram::CircleSplit {
            centre: len2([0.0, 0.0]),
            radius: len(radius),
            n,
            phase: ang(phase.to_radians()),
        };
        let profile = r.insert(Node::Profile(ProfileProgram {
            loops: vec![round.into()],
            ids: Vec::new(),
            on,
        }));
        r.insert(Node::Extrude {
            profile: profile.into(),
            distance: len(long),
            slide: editor_core::straight(),
        })
    };
    let half = LONG / 2.0;
    let (x, y, z) = ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]);
    let lower = rod(&mut r, ROD, (2, 29.2), half, None);
    let on = |r: &corpus::Recorder, up, a, b| DrawnOn {
        frame: frame_on(
            &r.doc,
            &Operand::output(lower, 0),
            &axes_at([0.0, 0.0, up], a, b),
            Tol::witness(),
        ),
        faces: Vec::new(),
    };
    let top = on(&r, half, x, y);
    let upper = rod(&mut r, ROD, (6, 30.0), half, Some(top));
    let mut members = vec![lower.into(), upper.into()];
    for up in [half, half + 0.014] {
        let out = on(&r, up, y, z);
        members.push(rod(&mut r, 0.0053, (2, -13.0), half, Some(out)).into());
    }
    let run = r.insert(Node::Union {
        members: Bodies::spelled(members),
    });
    let shell = r.insert(Node::shell(Operand::output(run, 0), len(0.001), None));
    let ev = eval::<f64>(&r.doc);
    let bad = failures(&ev);
    assert!(bad.is_empty(), "{}", bad.join("\n"));
    let table = ev.table_at(shell).expect("evaluated");
    let mut both = 0;
    for (name, entry) in table.iter() {
        assert!(matches!(entry, Entry::Unique(_)), "{name:?} is one thing");
        if name.node == shell
            && let [RoleSeg::Crossing { face, .. }] = &name.path[..]
        {
            assert!(
                table.lookup(face.name()).is_some(),
                "{name:?}: a face of it"
            );
            both += usize::from(matches!(face.name().path[..], [RoleSeg::Merged(_)]));
        }
    }
    assert!(both > 0, "a corner is on the face that is two");
}

/// **A small face that every cut of it is covered at keeps its name.** The
/// rod is in 18 arcs, its corners at 10° either side of two branches of 4 mm,
/// and between the branches they bound a small face. A hole beside each of
/// those two corners is 0.3 mm clear of it, and with a wall of 1 mm is over all
/// that the cut there had. The face's middle is left, and the reference to it
/// goes to its twin.
#[test]
fn a_small_face_whose_cuts_are_covered_keeps_its_name() {
    let mut r = corpus::Recorder::new();
    let rod = |r: &mut corpus::Recorder, outline: LoopProgram<editor_core::Formula>, long, on| {
        let profile = r.insert(Node::Profile(ProfileProgram {
            loops: vec![outline.into()],
            ids: Vec::new(),
            on,
        }));
        r.insert(Node::Extrude {
            profile: profile.into(),
            distance: len(long),
            slide: editor_core::straight(),
        })
    };
    let round = LoopProgram::CircleSplit {
        centre: len2([0.0, 0.0]),
        radius: len(ROD),
        n: 18,
        phase: ang(10.0_f64.to_radians()),
    };
    let run = rod(&mut r, round, LONG, None);
    // A circle across the run, `off` it and `up` from its middle, drawn from
    // `out` along it.
    let across = |r: &mut corpus::Recorder, (out, off, up): (f64, f64, f64), radius, long| {
        let axes = axes_at(
            [out, off, LONG / 2.0 + up],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
        );
        let frame = frame_on(&r.doc, &Operand::output(run, 0), &axes, Tol::witness());
        let drawn = DrawnOn {
            frame,
            faces: Vec::new(),
        };
        let circle = LoopProgram::circle(0.0, 0.0, radius).unwrap();
        rod(r, circle, long, Some(drawn))
    };
    let branches = [-0.0052, 0.0052].map(|up| across(&mut r, (0.0, 0.0, up), 0.004, 0.030));
    let mut cut = r.insert(Node::Union {
        members: Bodies::spelled(vec![run.into(), branches[0].into(), branches[1].into()]),
    });
    for off in [-0.0046, 0.0046] {
        let bit = across(&mut r, (-LONG / 2.0, off, 0.0), 0.0026, LONG);
        cut = r.insert(Node::Subtract {
            from: cut.into(),
            tool: bit.into(),
        });
    }
    let shell = r.insert(Node::shell(Operand::output(cut, 0), len(0.001), None));
    let ev = eval::<f64>(&r.doc);
    let bad = failures(&ev);
    assert!(bad.is_empty(), "{}", bad.join("\n"));

    // The face of the run that is over the middle: no corner of it is far off.
    let body = body_of(&ev, cut);
    let off_the_middle = |f| {
        let ends = (body.edges())
            .filter(|&(e, _)| topo::edge_faces(&body, e).contains(&f))
            .filter_map(|(e, _)| body.edge_vertices(e))
            .flat_map(|(a, b)| [a, b])
            .map(|v| topo::readback::vertex_point(&body, v).unwrap());
        ends.map(|p| (p.z - LONG / 2.0).abs()).fold(0.0, f64::max)
    };
    let small: Vec<StableName> = (ev.table_at(cut).expect("evaluated").iter())
        .filter(|(name, _)| name.kind == EntityKind::Face)
        .filter(|(_, entry)| match entry {
            Entry::Unique(of) => match of.key {
                EntityKey::Face(f) => {
                    matches!(
                        body.face_surface(f),
                        Ok(geom::Surface::Cylinder { radius, .. })
                            if (radius.get() - ROD).abs() < 1e-9
                    ) && off_the_middle(f) < 0.004
                        && body.edges().any(|(e, _)| {
                            topo::edge_faces(&body, e).contains(&f)
                                && (body.edge_vertices(e)).is_some_and(|(a, _)| {
                                    topo::readback::vertex_point(&body, a).unwrap().x > 0.0
                                })
                        })
                }
                _ => false,
            },
            _ => false,
        })
        .map(|(name, _)| name.clone())
        .collect();
    let [small] = &small[..] else {
        panic!("one small face: {small:#?}")
    };
    let twin = minted(
        EntityKind::Face,
        shell,
        RoleSeg::Inner(small.clone().into()),
    );
    let table = ev.table_at(shell).expect("evaluated");
    assert!(
        matches!(table.lookup(&twin), Some(Entry::Unique(_))),
        "{twin:?}: {:?}",
        table.lookup(&twin)
    );
    let run = editor_core::RunCtx {
        doc: &r.doc,
        eval: &ev,
    };
    let at = r.doc.output(shell, 0).expect("the shell's body");
    let got = editor_core::resolve(run, at, &twin).unwrap();
    assert!(matches!(got, Resolution::Resolved(_)), "{got:?}");
}

/// **A name for a piece of a face goes where a thicker wall leaves the face
/// one**, and names nothing else. Two holes of 6 mm stand 9 mm apart along the
/// rod, whose seams are 6.5 mm off its middle. With a wall of 1 mm the loops
/// cross 5.36 off and the seam is at 5.85, so each half of the wall is two: most
/// of it, and a small face between the holes. With one of 1.5 mm they cross at
/// 6.0, past the seam at 5.53: the small faces are used up, and what is left of
/// each half is its twin.
#[test]
fn a_piece_that_a_thicker_wall_uses_up_goes_and_names_nothing_else() {
    for open in [false, true] {
        a_used_up_piece_goes(open);
    }
}

fn a_used_up_piece_goes(open: bool) {
    let phase = 0.65_f64.asin().to_degrees();
    let (r, [rod, cut]) = drilled((2, phase), HOLE, &[-0.0045, 0.0045]);
    let (doc, shell, ev) = shelled(r, (cut, caps(rod)), 0.001, open);
    let mut pieces: std::collections::BTreeMap<StableName, Vec<StableName>> = Default::default();
    for (name, entry) in ev.table_at(shell).expect("evaluated").iter() {
        assert!(matches!(entry, Entry::Unique(_)), "{name:?} is one thing");
        if name.node == shell
            && name.kind == EntityKind::Face
            && let [twin, RoleSeg::Fragment(Qualifier::Keeps(_))] = &name.path[..]
        {
            let twin = minted(EntityKind::Face, shell, twin.clone());
            pieces.entry(twin).or_default().push(name.clone());
        }
    }
    assert_eq!(pieces.len(), 2, "{pieces:#?}");

    let thick = DocEdit::SetParam {
        node: shell,
        slot: SlotId::ShellThickness,
        value: len(0.0015).into(),
        fresh: Vec::new(),
    };
    let (doc, _) = fixture::step(doc, thick);
    let ev = eval::<f64>(&doc);
    let bad = failures(&ev);
    assert!(bad.is_empty(), "the thicker one:\n{}", bad.join("\n"));
    let table = ev.table_at(shell).expect("evaluated");
    let run = editor_core::RunCtx {
        doc: &doc,
        eval: &ev,
    };
    let at = doc.output(shell, 0).expect("the shell's body");
    for (twin, of) in &pieces {
        assert_eq!(of.len(), 2, "{twin:?}");
        assert!(table.lookup(twin).is_some(), "{twin:?} is one face again");
        for piece in of {
            assert!(table.lookup(piece).is_none(), "{piece:?} names a face");
            let got = editor_core::resolve(run, at, piece).unwrap();
            let gone = match &got {
                Resolution::Failed(f) => matches!(f.error, ResolveError::Vanished { .. }),
                Resolution::Resolved(_) | Resolution::Indeterminate(_) => false,
            };
            assert!(gone, "{piece:?}: {got:?}");
        }
    }
}

/// **A keyed shaft's cavity names what the keyway cuts.** The seam stands 20°
/// from the keyway's middle: clear of it on the shaft, and on the inset wall
/// between its ends. Each end of the keyway makes a corner with it, and parts
/// its own rim there; the keyway's sides, which that seam has passed, keep
/// their edges' names.
#[test]
fn a_keyed_shafts_cavity_names_the_seam_that_its_keyway_cuts() {
    let mut r = corpus::Recorder::new();
    let extruded =
        |r: &mut corpus::Recorder, outline: LoopProgram<editor_core::Formula>, long, on| {
            let profile = r.insert(Node::Profile(ProfileProgram {
                loops: vec![outline.into()],
                ids: Vec::new(),
                on,
            }));
            r.insert(Node::Extrude {
                profile: profile.into(),
                distance: len(long),
                slide: editor_core::straight(),
            })
        };
    let round = LoopProgram::CircleSplit {
        centre: len2([0.0, 0.0]),
        radius: len(ROD),
        n: 2,
        phase: ang(20.0_f64.to_radians()),
    };
    let rod = extruded(&mut r, round, LONG, None);
    let lifted = axes_at([0.0, 0.0, LONG / 4.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
    let frame = frame_on(&r.doc, &Operand::output(rod, 0), &lifted, Tol::witness());
    let (floor, half, far) = (0.0065, 0.003, 2.0 * ROD);
    let keyway = [(floor, -half), (far, -half), (far, half), (floor, half)];
    let on = DrawnOn {
        frame,
        faces: Vec::new(),
    };
    let bit = extruded(
        &mut r,
        LoopProgram::polygon(keyway).unwrap(),
        LONG / 2.0,
        Some(on),
    );
    let cut = r.insert(Node::Subtract {
        from: rod.into(),
        tool: bit.into(),
    });
    let shell = r.insert(Node::shell(Operand::output(cut, 0), len(0.001), None));
    let ev = eval::<f64>(&r.doc);
    let bad = failures(&ev);
    assert!(bad.is_empty(), "the shelled shaft:\n{}", bad.join("\n"));

    let table = ev.table_at(shell).expect("evaluated");
    let (mut senses, mut parted) = (Vec::new(), std::collections::BTreeMap::new());
    for (name, entry) in table.iter() {
        assert!(matches!(entry, Entry::Unique(_)), "{name:?} is one thing");
        // The shaft and its keyway keep the names they had.
        if name.node != shell {
            continue;
        }
        match &name.path[..] {
            [RoleSeg::Crossing { edge, sense, .. }] => {
                senses.push((edge.name().clone(), sense.clone()));
            }
            [RoleSeg::Inner(of), RoleSeg::Fragment(Qualifier::Ends(_))] => {
                *parted.entry(of.name().clone()).or_insert(0) += 1;
            }
            _ => {}
        }
    }
    senses.sort();
    assert_eq!(senses.len(), 2, "one seam, cut once: {senses:?}");
    assert_eq!(senses[0].0, senses[1].0);
    assert_eq!(
        [&senses[0].1, &senses[1].1],
        [&Sense::Enters, &Sense::Leaves]
    );
    assert_eq!(
        parted.values().copied().collect::<Vec<_>>(),
        [2, 2, 2],
        "the seam and the rims of the keyway's two ends: {parted:?}"
    );
    // Every other edge of the cavity is one edge of the shaft's.
    let edges = |node| {
        let entries = ev.table_at(node).expect("evaluated").iter();
        entries
            .filter(|(name, _)| name.kind == EntityKind::Edge)
            .count()
    };
    assert_eq!(edges(shell), 2 * edges(cut) + 3);
}
