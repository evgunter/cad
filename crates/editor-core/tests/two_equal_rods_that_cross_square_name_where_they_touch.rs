//! **Two equal round rods that cross at right angles** meet in a body whose
//! walls touch at two points, square to both axes, and every seam between the
//! walls runs through both.
//!
//! Each point is named by the seams that meet there, as any vertex of a
//! finished intersect is (`crates/editor-core/src/names/README.md`, N2). A
//! seam's sense says which of its two faces has its boundary running into the
//! point along it. So where the walls stand in pieces that a seam between two
//! of them starts at one point and ends at the other, the two have names of
//! their own. Where the pieces that meet are the same both ways round, nothing
//! tells the points apart, and they are one tied name (N4).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::{BTreeMap, BTreeSet};

use crate::a_notch_that_touches_a_top_names_in_every_order::{alike, placed};
use crate::blocks::{failure, run};
use crate::corpus::body_of;
use crate::fixture::{self, axes_at, in_world, insert, len, step, table};

use editor_core::test_support::{len2, scl};
use editor_core::{
    Bodies, BodyRead, Dimension, DocEdit, EvalOptions, Evaluation, Formula, FreeValue, FreeVar,
    LoopProgram, Node, Operand, ProfileDoc, ProgramArcData, ProgramStep, ProgramTarget,
    RecipeNodeId, RoleSeg, UnitSym, VarDecl, VarName,
    names::{EntityKey, Entry, Sense, StableName},
    pose::{PoseRole, RoleRead},
};
use geom_core::Tol;

/// The rods' radius, and where their axes meet.
const R: f64 = 0.6;
const Z: f64 = 1.0;

/// How far the seams of the rod along z, and of the one along y, are turned
/// from the two points, in degrees.
const TURNS: [(f64, f64); 12] = [
    (0.0, 0.0),
    (0.0, 45.0),
    (0.0, 90.0),
    (180.0, 0.0),
    (1.0, 0.0),
    (45.0, 0.0),
    (89.0, 0.0),
    (90.0, 0.0),
    (45.0, 45.0),
    (90.0, 90.0),
    (90.0, 45.0),
    (20.0, 70.0),
];

/// Two rods in one document, their radii `rz` and `ry` and the first's length
/// `hz` its variables.
struct Rods {
    doc: ProfileDoc,
    along_z: RecipeNodeId,
    along_y: RecipeNodeId,
}

fn declared(doc: ProfileDoc, name: &'static str, value: f64) -> ProfileDoc {
    let def = VarDecl::Free(FreeVar::Continuous {
        dim: Dimension::Length,
        value,
        display_unit: UnitSym::canonical_for(Dimension::Length),
        distribution: None,
    });
    let name = VarName::from_static(name);
    step(doc, DocEdit::DeclareVar { name, def }).0
}

fn set(doc: &ProfileDoc, name: &'static str, value: f64) -> ProfileDoc {
    let var = doc.var_named(name).expect("declared").into();
    let value = FreeValue::Continuous(value);
    step(doc.clone(), DocEdit::SetVarValue { var, value }).0
}

fn length(name: &'static str) -> Formula {
    Formula::named(VarName::from_static(name), Dimension::Length)
}

/// Where the rod along z stands, from `z = from`, its seams turned by `degrees`.
fn upright(from: f64, degrees: f64) -> geom_core::RigidMotion<f64> {
    let (s, c) = degrees.to_radians().sin_cos();
    axes_at([0.0, 0.0, from], [c, s, 0.0], [-s, c, 0.0])
}

fn rods((z_turn, y_turn): (f64, f64)) -> Rods {
    let mut doc = ProfileDoc::empty_derived("two equal rods", Tol::witness());
    for (name, value) in [("rz", R), ("ry", R), ("hz", 4.0)] {
        doc = declared(doc, name, value);
    }
    let mut rod = |radius: &'static str, h: Formula, at: &geom_core::RigidMotion<f64>| {
        let mut profile = fixture::desc(Vec::new());
        profile.loops = vec![
            LoopProgram::Circle {
                centre: [len(0.0), len(0.0)],
                radius: length(radius),
            }
            .into(),
        ];
        let (d, p) = insert(doc.clone(), Node::Profile(profile));
        let (d, body) = insert(
            d,
            Node::Extrude {
                profile: p.into(),
                distance: h,
                slide: editor_core::straight(),
            },
        );
        let (d, placed) = in_world(d, body, at);
        doc = d;
        placed
    };
    let along_z = rod("rz", length("hz"), &upright(-1.0, z_turn));
    // Turned from +y, extruded toward −y.
    let (s, c) = y_turn.to_radians().sin_cos();
    let across = axes_at([0.0, 3.0, Z], [c, 0.0, s], [-s, 0.0, c]);
    let along_y = rod("ry", len(6.0), &across);
    Rods {
        doc,
        along_z,
        along_y,
    }
}

fn intersected(doc: ProfileDoc, members: [RecipeNodeId; 2]) -> (ProfileDoc, RecipeNodeId) {
    insert(
        doc,
        Node::Intersect {
            members: Bodies::spelled(members.map(Into::into).to_vec()),
        },
    )
}

/// `16/3 · r³`, which no turn of the seams changes.
fn has_the_volume(doc: &ProfileDoc, members: [RecipeNodeId; 2], label: &str) {
    let (doc, met) = intersected(doc.clone(), members);
    let body = body_of(&run(&doc), met);
    let tol = Tol::witness();
    let measured = topo::test_support::finished(label, body, tol);
    let got = topo::test_support::pinned_volume(label, &measured, tol);
    let want = 16.0 / 3.0 * R.powi(3);
    let band = topo::test_support::pinned_len(tol);
    topo::test_support::assert_volume_near(label, got.volume, got.volume_pad, want, band);
}

/// The names of `table` that a vertex at one of the two points has, with
/// where each stands.
fn at_the_touches(
    table: &BTreeMap<String, Vec<Vec<String>>>,
) -> BTreeMap<&String, &Vec<Vec<String>>> {
    let ends = [-R, R].map(|x| vec![format!("{:?}", [x, 0.0, Z])]);
    table
        .iter()
        .filter(|(_, stands)| ends.iter().any(|end| stands.contains(end)))
        .collect()
}

/// How many vertices each of [`at_the_touches`] holds.
fn held(table: &BTreeMap<String, Vec<Vec<String>>>) -> Vec<usize> {
    at_the_touches(table).values().map(|s| s.len()).collect()
}

#[test]
fn the_two_points_are_named_apart_or_tied_in_both_orders() {
    for turns in TURNS {
        let label = format!("{turns:?}");
        let s = rods(turns);
        let table = alike(&label, &s.doc, &[s.along_z, s.along_y]);
        let held = held(&table);
        match turns {
            (0.0, 0.0) | (180.0, 0.0) => assert_eq!(held, [1, 1], "{label}"),
            (0.0, 45.0) | (45.0, 0.0) | (45.0, 45.0) | (90.0, 0.0) => {
                assert_eq!(held, [2], "{label}");
            }
            _ => assert!(held == [1, 1] || held == [2], "{label}: {held:?}"),
        }
        has_the_volume(&s.doc, [s.along_z, s.along_y], &label);
    }
}

/// `section` extruded by `height`, placed by `at`.
fn prism(
    doc: ProfileDoc,
    section: LoopProgram<Formula>,
    height: f64,
    at: &geom_core::RigidMotion<f64>,
) -> (ProfileDoc, RecipeNodeId) {
    let mut profile = fixture::desc(Vec::new());
    profile.loops = vec![section.into()];
    let (doc, p) = insert(doc, Node::Profile(profile));
    let (doc, body) = insert(
        doc,
        Node::Extrude {
            profile: p.into(),
            distance: len(height),
            slide: editor_core::straight(),
        },
    );
    in_world(doc, body, at)
}

/// The rod along z united from two halves, their joints on its seams.
fn halved(s: &Rods, z_turn: f64) -> (ProfileDoc, RecipeNodeId) {
    let half = |from: f64| {
        LoopProgram::Chain(vec![
            ProgramStep::Start(len2([from, 0.0])),
            ProgramStep::ArcTo(ProgramArcData::Bulge {
                target: ProgramTarget::Point(len2([-from, 0.0])),
                b: scl(1.0),
            }),
            ProgramStep::LineTo(ProgramTarget::Start),
        ])
    };
    let at = upright(-1.0, z_turn);
    let (doc, one) = prism(s.doc.clone(), half(R), 4.0, &at);
    let (doc, other) = prism(doc, half(-R), 4.0, &at);
    insert(
        doc,
        Node::Union {
            members: Bodies::spelled(vec![one.into(), other.into()]),
        },
    )
}

/// The rod along z with a slot through it, clear of the rod along y.
fn slotted(s: &Rods, z_turn: f64) -> (ProfileDoc, RecipeNodeId) {
    let across = [(-0.1, -2.0), (0.1, -2.0), (0.1, 2.0), (-0.1, 2.0)];
    let section = LoopProgram::polygon(across).unwrap();
    let (doc, slot) = prism(s.doc.clone(), section, 0.3, &upright(2.0, z_turn));
    insert(
        doc,
        Node::Subtract {
            from: BodyRead::plain(s.along_z),
            tool: Bodies::spelled(vec![slot.into()]),
        },
    )
}

/// A rod that another feature made is read as one drawn whole: one with a slot
/// through it, and one united from two halves.
#[test]
fn a_rod_that_was_cut_or_united_is_named_as_a_whole_one() {
    for (turns, want) in [
        ((0.0, 0.0), &[1, 1][..]),
        ((45.0, 0.0), &[2]),
        ((0.0, 45.0), &[2]),
        ((45.0, 45.0), &[2]),
    ] {
        let s = rods(turns);
        for (what, (doc, rod)) in [
            ("slotted", slotted(&s, turns.0)),
            ("halved", halved(&s, turns.0)),
        ] {
            let label = format!("{what}, {turns:?}");
            let table = alike(&label, &doc, &[rod, s.along_y]);
            assert_eq!(held(&table), want, "{label}");
        }
    }
}

/// **A rod whose circle is three arcs**, turned right round in steps: one of
/// its edges touches at one point and none at the other, by turns. A name that
/// one of the points has alone never stands at the other a step later.
#[test]
fn no_step_of_a_turn_moves_a_name_to_the_other_point() {
    for y_turn in [0.0, 45.0] {
        let s = rods((0.0, y_turn));
        let arcs = LoopProgram::CircleSplit {
            centre: [len(0.0), len(0.0)],
            radius: len(R),
            n: 3,
            phase: editor_core::test_support::ang(0.0),
        };
        let (doc, rod) = prism(s.doc.clone(), arcs, 4.0, &upright(-1.0, 0.0));
        let (doc, met) = intersected(doc, [rod, s.along_y]);
        let mut last: BTreeMap<StableName, Vec<f64>> = BTreeMap::new();
        for turn in (0..=360).step_by(10) {
            let at = upright(-1.0, f64::from(turn));
            let ev = run(&fixture::pin(
                doc.clone(),
                rod,
                &at,
                &EvalOptions::default(),
            ));
            assert!(
                failure(&ev, met).is_none(),
                "{turn}: {:?}",
                failure(&ev, met)
            );
            let now = vertices(&ev, met);
            for (name, xs) in &now {
                if let ([x], Some([was])) = (&xs[..], last.get(name).map(Vec::as_slice)) {
                    assert!(x * was > 0.0, "{y_turn}, to {turn}: {name}");
                }
            }
            last = now;
        }
    }
}

/// **A name goes with the piece of wall that it cites**: a rod turned half way
/// round, or drawn from its other end, has each half of its wall on the other
/// side, and the two points change names with them.
#[test]
fn a_name_goes_with_the_halves_that_it_cites() {
    let s = rods((0.0, 0.0));
    let (doc, met) = intersected(s.doc.clone(), [s.along_z, s.along_y]);
    let before = vertices(&run(&doc), met);
    assert_eq!(before.len(), 2, "{before:?}");
    let from_above = axes_at([0.0, 0.0, 3.0], [1.0, 0.0, 0.0], [0.0, -1.0, 0.0]);
    for (label, at) in [
        ("turned half way round", upright(-1.0, 180.0)),
        ("drawn from its other end", from_above),
    ] {
        let doc = fixture::pin(doc.clone(), s.along_z, &at, &EvalOptions::default());
        let after = vertices(&run(&doc), met);
        for (name, xs) in &before {
            let now = after.get(name).unwrap_or_else(|| panic!("{label}: {name}"));
            assert!(
                xs.len() == 1 && now.len() == 1 && xs[0] * now[0] < 0.0,
                "{label}: {xs:?}, {now:?}"
            );
        }
    }
}

/// The wall piece a face's name comes down to, through what it was read by.
fn wall(face: &StableName) -> String {
    match face.path.first() {
        Some(RoleSeg::From { of, .. }) => wall(of),
        Some(RoleSeg::Lateral(piece)) => format!("{piece:?}"),
        other => panic!("a piece of a rod's wall: {other:?}"),
    }
}

/// What the name of a touch point says: of each seam there, its two walls and
/// the one whose boundary runs into the point along it.
fn said(name: &StableName) -> BTreeSet<([String; 2], Vec<String>)> {
    let [RoleSeg::EdgeCrossing(run)] = &name.path[..] else {
        panic!("a run of seams: {name}")
    };
    run.iter()
        .map(|line| {
            let [RoleSeg::Seam { a, b }] = &line.line.path[..] else {
                panic!("a seam: {}", line.line)
            };
            let mut walls = [wall(a), wall(b)];
            walls.sort();
            let Sense::Through { entering } = &line.sense else {
                panic!("a seam that ends here: {name}")
            };
            (walls, entering.iter().map(|f| wall(f)).collect())
        })
        .collect()
}

/// **A mirrored rod names as the rod does**: the mirror leaves each half of its
/// wall on its side, so the same boundaries run into the same point, whichever
/// of the rods is an image. The names tell the two points apart by hand, and
/// the image of one point has the other's.
#[test]
fn a_mirrored_rod_names_the_points_as_the_rod_does() {
    let s = rods((0.0, 0.0));
    let bundle = editor_core::Placed::of(&s.doc, Vec::new(), Vec::new()).bundle();
    let world = Operand::Var(editor_core::VarId::WORLD);
    let (doc, datum) = insert(s.doc.clone(), Node::datum(world, bundle));
    let frame = doc.output(datum, 0).expect("a datum's frame");
    let across = |doc: ProfileDoc, rod: RecipeNodeId| {
        let plane = RoleRead::through(Operand::Var(frame), PoseRole::Yz);
        let body = Operand::output(rod, 0).into();
        insert(doc, Node::Mirror { body, plane })
    };
    let (doc, z) = across(doc, s.along_z);
    let (doc, y) = across(doc, s.along_y);
    let read = |members: [RecipeNodeId; 2]| {
        let (doc, met) = intersected(doc.clone(), members);
        let held = vertices(&run(&doc), met);
        assert_eq!(held.len(), 2, "{held:?}");
        let mut at: Vec<_> = held
            .iter()
            .map(|(name, xs)| (xs[0] > 0.0, said(name)))
            .collect();
        at.sort();
        at
    };
    let plain = read([s.along_z, s.along_y]);
    assert_ne!(
        plain[0].1, plain[1].1,
        "the two points say different things"
    );
    for members in [[z, y], [z, s.along_y], [s.along_z, y]] {
        assert_eq!(read(members), plain);
    }
}

/// The box from `lo` to `hi`.
fn slab(doc: ProfileDoc, lo: [f64; 3], hi: [f64; 3]) -> (ProfileDoc, RecipeNodeId) {
    let [w, d, h] = std::array::from_fn(|i| hi[i] - lo[i]);
    let section = LoopProgram::polygon([(0.0, 0.0), (w, 0.0), (w, d), (0.0, d)]).unwrap();
    prism(
        doc,
        section,
        h,
        &axes_at(lo, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
    )
}

/// **A block that keeps one of the two points, or both.** Every order of the
/// three that names gives the points the same names, and one that does not
/// refuses for want of a rule
/// (`work/borders/rods-and-a-block-refuse-a-face-of-several-parents-in-some-orders.md`).
#[test]
fn a_block_beside_the_points_leaves_them_the_same_names_in_every_order() {
    let one_side = ([0.0, -5.0, -5.0], [5.0; 3]);
    let both = ([-5.0, -0.3, -5.0], [5.0; 3]);
    for (turns, kept, want, refuse) in [
        ((0.0, 0.0), one_side, &[1][..], 0),
        ((0.0, 30.0), one_side, &[1], 0),
        ((0.0, 45.0), one_side, &[1], 0),
        ((45.0, 0.0), one_side, &[1], 0),
        ((180.0, 30.0), one_side, &[1], 0),
        ((45.0, 45.0), one_side, &[1], 2),
        ((0.0, 0.0), both, &[1, 1], 0),
        ((45.0, 0.0), both, &[1, 1], 0),
        ((0.0, 45.0), both, &[2], 2),
    ] {
        let s = rods(turns);
        let (mut doc, block) = slab(s.doc.clone(), kept.0, kept.1);
        let label = format!("{turns:?}, from {:?}", kept.0);
        let all = [s.along_z, s.along_y, block];
        let mut nodes = Vec::new();
        for order in [
            [0, 1, 2],
            [0, 2, 1],
            [1, 0, 2],
            [1, 2, 0],
            [2, 0, 1],
            [2, 1, 0],
        ] {
            let members = order.map(|i: usize| all[i].into()).to_vec();
            let members = Bodies::spelled(members);
            let (next, met) = insert(doc, Node::Intersect { members });
            doc = next;
            nodes.push((order, met));
        }
        let ev = run(&doc);
        let mut named = Vec::new();
        for (order, met) in nodes {
            match failure(&ev, met).map(ToString::to_string) {
                None => named.push((order, placed(&ev, met))),
                Some(why) => {
                    assert!(why.contains("no naming rule"), "{label}, {order:?}: {why}");
                }
            }
        }
        assert_eq!(named.len(), 6 - refuse, "{label}");
        let first = at_the_touches(&named[0].1);
        for (order, table) in &named {
            assert_eq!(held(table), want, "{label}, {order:?}");
            assert_eq!(at_the_touches(table), first, "{label}, {order:?}");
        }
    }
}

/// The same three as two intersects: the block and either rod first.
#[test]
fn a_block_that_keeps_one_side_names_the_point_as_two_steps() {
    for turns in [(0.0, 0.0), (0.0, 45.0), (45.0, 0.0)] {
        let s = rods(turns);
        let (doc, block) = slab(s.doc.clone(), [0.0, -5.0, -5.0], [5.0; 3]);
        let [z, y] = [s.along_z, s.along_y];
        for [a, b, last] in [[z, block, y], [block, z, y], [y, block, z], [block, y, z]] {
            let (doc, first) = intersected(doc.clone(), [a, b]);
            let label = format!("{turns:?}: {a} and {b}, then {last}");
            let table = alike(&label, &doc, &[first, last]);
            assert_eq!(held(&table), [1], "{label}");
        }
    }
}

/// **A block moved from one side to the other** leaves the other point. In most
/// poses it has another name than the first had. With one rod's seams a quarter
/// turn from the other's it has the same one, untied, where the block's side
/// stands off the middle and both halves of each wall are left. A selection of
/// the first point goes to it then and nothing says so: today's behaviour, and
/// a fault
/// (`work/borders/a-touch-point-whose-twin-is-cut-away-has-a-name-that-can-stand-at-the-twin.md`).
#[test]
fn a_block_moved_to_the_other_side_carries_a_name_across_at_a_quarter_turn() {
    for (turns, carried) in [
        ((0.0, 0.0), false),
        ((0.0, 45.0), false),
        ((45.0, 0.0), false),
        ((45.0, 45.0), false),
        ((0.0, 90.0), true),
        ((90.0, 0.0), true),
    ] {
        let s = rods(turns);
        let (doc, block) = slab(s.doc.clone(), [-0.3, -5.0, -5.0], [5.0; 3]);
        // An order that names in the pose: not both rods first at 45,45, nor
        // the unturned rod and the block first at a quarter turn.
        let [z, y] = [s.along_z, s.along_y];
        let first = if turns == (0.0, 90.0) {
            [y, block, z]
        } else {
            [z, block, y]
        };
        let members = first.map(Into::into).to_vec();
        let members = Bodies::spelled(members);
        let (doc, met) = insert(doc, Node::Intersect { members });
        let [right, left] = [-0.3, -5.0].map(|x| {
            let at = axes_at([x, -5.0, -5.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
            let doc = fixture::pin(doc.clone(), block, &at, &EvalOptions::default());
            let held = vertices(&run(&doc), met);
            let there = |xs: &[f64]| matches!(xs, [x] if (x.abs() - R).abs() < 1e-3);
            let mut names = held.into_iter().filter(|(_, xs)| there(xs));
            let (name, xs) = names.next().expect("the point left is named");
            assert!(names.next().is_none(), "{turns:?}: one point left");
            (name, xs[0])
        });
        assert!(right.1 > 0.0 && left.1 < 0.0, "{turns:?}");
        assert_eq!(right.0 == left.0, carried, "{turns:?}");
    }
}

/// Each name of a vertex → the x of every vertex it holds.
fn vertices(ev: &Evaluation<f64>, node: RecipeNodeId) -> BTreeMap<StableName, Vec<f64>> {
    let body = body_of(ev, node);
    table(ev, node)
        .iter()
        .filter_map(|(name, entry)| {
            let held = match entry {
                Entry::Unique(e) => std::slice::from_ref(e),
                Entry::Tied(es) => es,
            };
            let xs: Vec<f64> = held
                .iter()
                .filter_map(|e| match e.key {
                    EntityKey::Vertex(v) => Some(topo::readback::vertex_point(&body, v).unwrap().x),
                    _ => None,
                })
                .collect();
            (!xs.is_empty()).then(|| (name.clone(), xs))
        })
        .collect()
}

/// **An edit leaves each name at its point**, or takes it away: never at the
/// other point. A rod made longer or moved along its axis, and both made
/// thicker, keep both; one made thinner than the other parts each point.
#[test]
fn an_edit_never_moves_a_name_to_the_other_point() {
    let s = rods((0.0, 0.0));
    let (doc, met) = intersected(s.doc.clone(), [s.along_z, s.along_y]);
    let before = vertices(&run(&doc), met);
    assert_eq!(before.len(), 2, "{before:?}");
    let moved = fixture::pin(
        doc.clone(),
        s.along_z,
        &upright(-1.5, 0.0),
        &EvalOptions::default(),
    );
    let thicker = set(&set(&doc, "rz", 0.7), "ry", 0.7);
    for (label, edited, stays) in [
        ("longer", set(&doc, "hz", 5.0), true),
        ("moved along its axis", moved, true),
        ("both thicker", thicker, true),
        ("the rod along y thinner", set(&doc, "ry", 0.59), false),
        ("the rod along z thinner", set(&doc, "rz", 0.59), false),
    ] {
        let ev = run(&edited);
        assert!(failure(&ev, met).is_none(), "{label}");
        let after = vertices(&ev, met);
        for (name, xs) in &before {
            match after.get(name) {
                Some(now) => assert!(
                    now.iter().all(|x| x * xs[0] > 0.0),
                    "{label}: {name} was at {xs:?} and is at {now:?}"
                ),
                None => assert!(!stays, "{label}: {name} is gone"),
            }
        }
    }
}
