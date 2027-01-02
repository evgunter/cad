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
    Operand, ProfileDoc, ProfileProgram, RecipeNodeId, RoleSeg, SlotId, StableName, ValuePayload,
    names::{Entry, Qualifier, Sense},
    program::DrawnOn,
};
use geom_core::Tol;

const ROD: f64 = 0.010;
const HOLE: f64 = 0.006;
const LONG: f64 = 0.060;

/// The rod, its outline in `arcs` arcs from `phase` degrees round, less a
/// hole of radius `hole`, shelled by `t`, and the distance between the
/// cavity's two flat ends: the rod, the cut, the shell and the measure.
fn document(t: f64, (arcs, phase): (u32, f64), hole: f64) -> (ProfileDoc, [RecipeNodeId; 4]) {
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
        centre: len2([0.0, 0.0]).into(),
        radius: len(ROD),
        n: arcs,
        phase: ang(phase.to_radians()),
    };
    let rod = extruded(&mut r, round, None);
    let across = axes_at(
        [-LONG / 2.0, 0.0, LONG / 2.0],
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
    let cut = r.insert(Node::Subtract {
        from: rod.into(),
        tool: bit.into(),
    });
    let shell = r.insert(Node::shell(Operand::output(cut, 0), len(t), None));
    let ends = [CapEnd::Start, CapEnd::End].map(|end| {
        let cap = minted(
            EntityKind::Face,
            rod,
            editor_core::test_support::cap_role(&r.doc, rod, end, geom_core::Tol::witness()),
        );
        minted(EntityKind::Face, shell, RoleSeg::Inner(cap.into()))
    });
    let (doc, measure) = fixture::measure_node(
        &r.doc,
        MeasurePrimitive::Distance { a: 0, b: 1 },
        ends.map(fixture::sited_ref).to_vec(),
    );
    (doc, [rod, cut, shell, measure])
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
            centre: len2([0.0, 0.0]).into(),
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
        centre: len2([0.0, 0.0]).into(),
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
