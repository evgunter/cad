//! Review probes of PR 12264, through the panel's own picks.

use super::*;
use pncad::document::pose::PoseValue;
use pncad::prelude::EntityKind;
use viewer::session::{EdgeSelection, FaceSelection, VertexSelection};

struct Rng(u64);
impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) % n as u64) as usize
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum What {
    Flat,
    Edge,
    Rim,
    Wall,
    Corner,
}

/// Every entity of `body` that a pick of `what` takes, with its pose.
fn entities(scene: &Scene, body: usize, what: What) -> Vec<(MatePick, PoseValue<f64>)> {
    let (_, ev) = scene.session.landed_pair().expect("landed");
    let (node, copy, tol) = (scene.bodies[body], scene.copies[body], scene.session.tol());
    let names = match what {
        What::Flat | What::Wall => pncad::select::all_faces(ev, node),
        What::Edge | What::Rim => pncad::select::all_edges(ev, node),
        What::Corner => pncad::select::all_vertices(ev, node),
    };
    names
        .into_iter()
        .filter_map(|name| {
            let read = |kind| match pncad::select::entity_pose(ev, node, &name, kind, tol) {
                Ok(Ok(Some(pose))) => Some(pose),
                _ => None,
            };
            let pose = match what {
                What::Flat => read(VarKind::Plane)?,
                What::Wall if read(VarKind::Plane).is_none() => read(VarKind::Axis)?,
                What::Wall => return None,
                What::Rim => read(VarKind::Pivot)?,
                What::Edge if read(VarKind::Pivot).is_none() => read(VarKind::Axis)?,
                What::Edge => return None,
                What::Corner => read(VarKind::Point)?,
            };
            let pick: MatePick = match name.kind {
                EntityKind::Face => FaceSelection {
                    name,
                    node: copy,
                    body: 0,
                }
                .into(),
                EntityKind::Edge => EdgeSelection {
                    name,
                    node: copy,
                    body: 0,
                }
                .into(),
                _ => VertexSelection {
                    name,
                    node: copy,
                    body: 0,
                }
                .into(),
            };
            Some((pick, pose))
        })
        .collect()
}

/// `(angle between lines, distance)` of the two where they stand.
fn apart(
    on: &PoseValue<f64>,
    at: &Affine3<f64>,
    to: &PoseValue<f64>,
    base: &Affine3<f64>,
) -> (f64, f64) {
    let parts = |pose: &PoseValue<f64>, m: &Affine3<f64>| {
        let (p, d) = match pose {
            PoseValue::Plane { normal, offset } => (
                Point3::origin() + normal.get() * *offset,
                Some(normal.get()),
            ),
            PoseValue::Axis(line) => (line.foot(), Some(line.dir().get())),
            PoseValue::Pivot { point, dir } => (*point, Some(dir.get())),
            PoseValue::Point { position } => (*position, None),
            other => panic!("{other:?}"),
        };
        (m.transform_point(p), d.map(|d| m.linear * d))
    };
    let ((p, d), (q, e)) = (parts(on, at), parts(to, base));
    let angle = match (d, e) {
        (Some(d), Some(e)) => d.cross(e).norm().atan2(d.dot(e).abs()),
        _ => 0.0,
    };
    let off = p - q;
    let distance = match (on, e) {
        (PoseValue::Plane { .. }, Some(e)) => off.dot(e).abs(),
        (PoseValue::Axis(_), Some(e)) => off.cross(e).norm(),
        _ => off.norm(),
    };
    (angle, distance)
}

/// Two parts that differ a little everywhere.
fn uneven(same: bool) -> Scene {
    let plate = vec![
        [-0.03, -0.025],
        [0.025, -0.025],
        [0.028, 0.02],
        [-0.03, 0.026],
    ];
    let part = if same {
        plate.clone()
    } else {
        vec![
            [-0.012, -0.009],
            [0.02, -0.009],
            [0.022, 0.012],
            [-0.012, 0.013],
        ]
    };
    Scene::of([
        &holed(plate, vec![[0.0, 0.0], [0.014, 0.0]]),
        &holed(part, vec![[0.0, 0.0], [0.012, 0.0]]),
    ])
}

/// Random pairs of picks landed as the panel lands them: what a landed pair
/// does not hold is said in some row.
#[test]
fn rv_nothing_a_landed_pair_leaves_apart_goes_unsaid() {
    let mut silent = std::collections::BTreeMap::<String, (usize, String)>::new();
    let mut fault = std::collections::BTreeMap::<String, (usize, String)>::new();
    let mut words = std::collections::BTreeMap::<String, (usize, String)>::new();
    let (mut landed, mut held) = (0, 0);
    let cases: u64 = std::env::var("RV_CASES")
        .ok()
        .and_then(|n| n.parse().ok())
        .unwrap_or(60);
    for seed in 0..cases {
        let mut rng = Rng(seed * 31 + 1);
        let mut scene = uneven(seed % 4 == 3);
        let start = scene.bundle();
        for _ in 0..3 {
            while scene.bundle() != start {
                scene.undone();
            }
            let mut tool = scene.editor();
            let mut pairs: Vec<(What, PoseValue<f64>, PoseValue<f64>)> = Vec::new();
            for nth in 0..3 {
                let kinds = [
                    What::Flat,
                    What::Flat,
                    What::Edge,
                    What::Rim,
                    What::Wall,
                    What::Corner,
                ];
                let first = [
                    What::Rim,
                    What::Wall,
                    What::Flat,
                    What::Edge,
                    What::Rim,
                    What::Wall,
                ];
                let what = if nth == 0 {
                    first[rng.below(6)]
                } else {
                    kinds[rng.below(6)]
                };
                let [on, to] = [PART, PLATE].map(|body| {
                    let mut all = entities(&scene, body, what);
                    let k = rng.below(all.len());
                    all.swap_remove(k)
                });
                let before = scene.bundle();
                scene.give(&mut tool, vec![on.0, to.0]);
                if !scene.offered(&mut tool) {
                    held += 1;
                    assert_eq!(scene.bundle(), before);
                    let way = scene.session.way_out(&tool);
                    let was: Vec<_> = pairs.iter().map(|p| p.0).collect();
                    let said = way
                        .why
                        .map(|w| w.to_string())
                        .or(way.opposite.map(|w| w.to_string()));
                    let key = format!(
                        "{was:?}+{what:?}: {}",
                        way.one.as_ref().map_or("-".into(), |o| o.label())
                    );
                    fault
                        .entry(key)
                        .or_insert((0, said.unwrap_or_else(|| format!("{:?}", tool.pending()))))
                        .0 += 1;
                    break;
                }
                landed += 1;
                pairs.push((what, on.1, to.1));
                let (at, base) = (scene.stands(), scene.plate());
                let told = scene.told(&tool);
                for (row, (what, on, to)) in pairs.iter().enumerate() {
                    let (angle, distance) = apart(on, &at, to, &base);
                    let said: Vec<_> = told.iter().filter(|(r, _)| *r == row).collect();
                    let was: Vec<_> = pairs.iter().map(|p| p.0).collect();
                    let kind = tool.rows().get(row).map(|r| r.kind());
                    let off = (angle > 1e-7, distance > 1e-8);
                    if (off.0 || off.1) && said.is_empty() {
                        let key = format!(
                            "{was:?} row {row} {what:?} as {kind:?} angle {} dist {}",
                            off.0, off.1
                        );
                        silent
                            .entry(key)
                            .or_insert((
                                0,
                                format!(
                                    "seed {seed}: {:.3} deg {:.4} mm; told {told:?}",
                                    angle.to_degrees(),
                                    distance * 1e3
                                ),
                            ))
                            .0 += 1;
                    }
                    if !(off.0 || off.1) && !said.is_empty() {
                        let key = format!("FALSE {was:?} row {row} {what:?}");
                        silent.entry(key).or_insert((0, format!("{said:?}"))).0 += 1;
                    }
                    for (_, text) in said {
                        let key = format!(
                            "{was:?} row {row} {what:?} as {kind:?} angle {} dist {}",
                            off.0, off.1
                        );
                        words
                            .entry(key)
                            .or_insert((
                                0,
                                format!(
                                    "{:.3} deg {:.4} mm: {text}",
                                    angle.to_degrees(),
                                    distance * 1e3
                                ),
                            ))
                            .0 += 1;
                    }
                }
            }
        }
    }
    eprintln!("landed {landed}, held {held}");
    for (k, (n, eg)) in &silent {
        eprintln!("SILENT x{n} {k}\n      {eg}");
    }
    for (k, (n, eg)) in &words {
        eprintln!("SAID x{n} {k}\n      {eg}");
    }
    for (k, (n, eg)) in &fault {
        eprintln!("HELD x{n} {k}\n      {eg}");
    }
}

/// Two long edges beside a hole: what is said of the gap between them.
#[test]
fn rv_edges_beside_a_hole_say_their_distance() {
    let mut scene = levered();
    let mut tool = scene.editor();
    let holes = scene.holes();
    scene.turns(&mut tool, holes);
    let front = |body, y| scene.edge(body, scene.edge_named(body, [0.0, y, 0.0], X));
    let picks = vec![front(PART, -0.006), front(PLATE, -0.025)];
    scene.turns(&mut tool, picks);
    eprintln!("told {:?}", scene.told(&tool));
    eprintln!(
        "rows {:?}",
        tool.rows().iter().map(|r| r.kind()).collect::<Vec<_>>()
    );
}

/// An outline whose face 1 looks `by` degrees from `x`.
fn leaning(by: f64) -> Vec<[f64; 2]> {
    let r = by.to_radians();
    // Along face 1: its normal turned a quarter.
    let (s, c) = r.sin_cos();
    vec![
        [-0.02, -0.01],
        [0.03, -0.01],
        [0.03 - 0.04 * s, -0.01 + 0.04 * c],
        [-0.02, 0.02],
    ]
}

/// Beside an axis with no point, faces near 45 degrees to it: which is read,
/// and whether the parts' places change it.
#[test]
fn rv_faces_at_forty_five_degrees() {
    for (part, plate) in [
        (13.0, 10.0),
        (10.0, 10.0),
        (10.00001, 10.0),
        (45.0, 45.0),
        (44.0, 46.0),
        (46.0, 44.0),
        (45.0, 45.0),
        (44.9999999, 44.9999999),
        (45.0000001, 45.0000001),
        (44.0, 44.0),
        (46.0, 46.0),
    ] {
        let mut scene = Scene::of([
            &holed(leaning(plate), vec![[0.0; 2]]),
            &holed(leaning(part), vec![[0.0; 2]]),
        ]);
        let mut tool = scene.editor();
        let edge = |body| scene.edge(body, scene.edge_named(body, [0.0, -0.01, 0.0], X));
        let axes = vec![edge(PART), edge(PLATE)];
        scene.turns(&mut tool, axes);
        let look = |by: f64| {
            let (s, c) = by.to_radians().sin_cos();
            [c, s, 0.0]
        };
        let pick = |body: usize, by: f64| {
            scene
                .flats(body, look(by))
                .into_iter()
                .next()
                .map(|(name, _)| {
                    MatePick::from(FaceSelection {
                        name,
                        node: scene.copies[body],
                        body: 0,
                    })
                })
                .expect("a face")
        };
        let picks = vec![pick(PART, part), pick(PLATE, plate)];
        scene.give(&mut tool, picks);
        let ok = scene.offered(&mut tool);
        let kinds: Vec<_> = tool.rows().iter().map(|r| r.kind()).collect();
        eprintln!(
            "part {part} plate {plate}: landed {ok} {kinds:?} left {} {:?}",
            scene.left(),
            if ok {
                scene.told(&tool).into_iter().map(|t| t.1).collect()
            } else {
                vec![
                    scene
                        .session
                        .way_out(&tool)
                        .why
                        .map(|w| w.to_string())
                        .unwrap_or_default(),
                ]
            }
        );
        if ok && part < 45.1 && part == plate {
            let (doc, ev) = scene.session.landed_pair().expect("landed");
            let _ = ev;
            for c in scene.bundle() {
                if let Some(m) = c.mate() {
                    eprintln!(
                        "   kinds {:?} {:?} sensed {:?} on {}",
                        editor_core::mate::pin::side_kind(doc, &m.on),
                        editor_core::mate::pin::side_kind(doc, &m.to),
                        m.sensed.is_some(),
                        format!("{:?}", m.on).chars().take(300).collect::<String>()
                    );
                }
            }
        }
        // The part drawn anew at the other side of 45: does the held mate move?
        if ok {
            let was = scene.at([0.0, 0.0, 0.03]);
            scene.redraw(PLATE, &leaning(plate + 3.0));
            eprintln!(
                "   redrawn: {was:?} to {:?}, told {:?}",
                scene.at([0.0, 0.0, 0.03]),
                scene.told(&scene.editor())
            );
        }
    }
}

/// `hold mate 2 first` where the first pair has a typed offset, where a
/// third mate stands beside it, and undone and redone.
#[test]
fn rv_hold_first_and_what_depends_on_mate_one() {
    // A typed offset.
    let mut scene = levered();
    let mut tool = scene.editor();
    let flats = vec![
        scene.flat(PART, FRONT, 0.006),
        scene.flat(PLATE, REAR, INNER),
    ];
    scene.turns(&mut tool, flats);
    tool.set_offset(0, Some(len(0.005)));
    scene.lands(&mut tool);
    let offset = scene.bundle();
    eprintln!("offset row: {:?}", tool.rows()[0].offset());
    let walls = vec![scene.wall(PART), scene.wall(PLATE)];
    scene.give(&mut tool, walls);
    assert!(!scene.offered(&mut tool));
    let way = scene.session.way_out(&tool);
    let one = way.one.expect("a press");
    eprintln!(
        "press: {} | {} | {}",
        way.why.expect("why"),
        one.label(),
        one.hover()
    );
    one.put(&mut tool);
    scene.lands(&mut tool);
    eprintln!(
        "after: rows {:?} offsets {:?} told {:?}",
        tool.rows().iter().map(|r| r.kind()).collect::<Vec<_>>(),
        tool.rows()
            .iter()
            .map(|r| r.offset().cloned())
            .collect::<Vec<_>>(),
        scene.told(&tool)
    );
    let after = scene.bundle();
    scene.undone();
    assert_eq!(scene.bundle(), offset, "undo gives the offset back");
    let redo = scene.session.perform(SessionOp::Redo);
    assert!(redo.refusal.is_none());
    scene.session.pump();
    assert_eq!(scene.bundle(), after, "redo");

    // Two pairs held as a flag, and then the axes.
    let mut scene = levered();
    let mut tool = scene.editor();
    for picks in [
        vec![
            scene.flat(PART, FRONT, 0.006),
            scene.flat(PLATE, REAR, INNER),
        ],
        scene.rest(),
    ] {
        scene.turns(&mut tool, picks);
    }
    let walls = vec![scene.wall(PART), scene.wall(PLATE)];
    scene.give(&mut tool, walls);
    let ok = scene.offered(&mut tool);
    let way = scene.session.way_out(&tool);
    eprintln!(
        "a flag and then walls: landed {ok}; told {:?}; why {:?}; one {:?}",
        scene.told(&tool),
        way.why.map(|w| w.to_string()),
        way.one.map(|o| o.label())
    );
}

/// Offsets that a pair read for the way it looks no longer holds: typed on
/// the new row before its picks, and a variable's on the first pair.
#[test]
fn rv_an_offset_a_turning_pair_drops_is_said() {
    use pncad::document::{Dimension, FreeVar, VarName};
    let mut scene = levered();
    let declared = scene.session.perform(SessionOp::DeclareVar {
        name: VarName::new("gap").expect("a name"),
        value: FreeVar::continuous(Dimension::Length, 0.004),
    });
    assert!(declared.refusal.is_none());
    scene.session.pump();
    let gap = Formula::named(VarName::new("gap").expect("a name"), Dimension::Length);
    let lets_go = |scene: &Scene, tool: &PlacementEditor| {
        let (doc, ev) = scene.session.landed_pair().expect("landed");
        tool.proposal(doc, ev, scene.session.tol())
            .map(|p| p.lets_go(doc).len())
            .ok()
    };
    // A new plane row with an offset, beside the pivot.
    let mut tool = scene.editor();
    for pair in [scene.holes(), scene.rest()] {
        scene.turns(&mut tool, pair);
    }
    tool.add_mate(VarKind::Plane);
    let row = tool.rows().len() - 1;
    tool.set_offset(row, Some(gap.clone()));
    let picks = vec![
        scene.flat(PART, FRONT, 0.006),
        scene.flat(PLATE, REAR, INNER),
    ];
    scene.give(&mut tool, picks);
    eprintln!(
        "new row with an offset: offset before {:?}, lets go {:?}",
        tool.rows()[row].offset().is_some(),
        lets_go(&scene, &tool)
    );
    let ok = scene.offered(&mut tool);
    eprintln!(
        "   landed {ok}; rows {:?}, offsets {:?}, told {:?}",
        tool.rows().iter().map(|r| r.kind()).collect::<Vec<_>>(),
        tool.rows()
            .iter()
            .map(|r| r.offset().is_some())
            .collect::<Vec<_>>(),
        if ok { scene.told(&tool) } else { vec![] }
    );
    // The first pair's.
    while scene.bundle().iter().any(|c| c.mate().is_some()) {
        scene.undone();
    }
    let mut tool = scene.editor();
    let flats = vec![
        scene.flat(PART, FRONT, 0.006),
        scene.flat(PLATE, REAR, INNER),
    ];
    scene.turns(&mut tool, flats);
    tool.set_offset(0, Some(gap));
    scene.lands(&mut tool);
    let walls = vec![scene.wall(PART), scene.wall(PLATE)];
    scene.give(&mut tool, walls);
    assert!(!scene.offered(&mut tool));
    let one = scene.session.way_out(&tool).one.expect("a press");
    one.put(&mut tool);
    eprintln!(
        "held second, the first stood off by `gap`: lets go {:?}",
        lets_go(&scene, &tool)
    );
    let ok = scene.offered(&mut tool);
    eprintln!(
        "   landed {ok}; offsets {:?}, told {:?}",
        tool.rows()
            .iter()
            .map(|r| r.offset().is_some())
            .collect::<Vec<_>>(),
        scene.told(&tool)
    );
}

/// Two round walls of a quarter turn each, beside an axis that they cross:
/// how far apart the row says they stand, beside how far their axes do.
#[test]
fn rv_round_walls_say_how_far_their_axes_are() {
    for n in [2, 4, 3] {
        let part = move |[x, y]: [f64; 2]| {
            let corners = [[-0.02, -0.01], [0.03, -0.01], [0.03, 0.03], [-0.02, 0.03]];
            let outline = LoopProgram::polygon(corners.map(|[a, b]| (x + a, y + b)).to_vec())
                .expect("finite");
            Node::Profile(ProfileProgram {
                loops: vec![
                    outline.into(),
                    LoopProgram::CircleSplit {
                        centre: [len(x), len(y + 0.01)],
                        radius: len(HOLE),
                        n,
                        phase: ang(0.0),
                    }
                    .into(),
                ],
                ids: Vec::new(),
                on: None,
            })
        };
        let mut scene = Scene::of([&part, &part]);
        let mut tool = scene.editor();
        let front = |body| scene.edge(body, scene.edge_named(body, [0.0, -0.01, 0.0], X));
        let fronts = vec![front(PART), front(PLATE)];
        scene.turns(&mut tool, fronts);
        let walls: Vec<_> = [PART, PLATE]
            .map(|body| entities(&scene, body, What::Wall)[0].0.clone())
            .to_vec();
        scene.give(&mut tool, walls);
        let ok = scene.offered(&mut tool);
        let (own, met) = (scene.at([0.0, 0.01, 0.0]), [0.0, 0.01]);
        eprintln!(
            "n {n}: landed {ok} {:?}, the holes' middles at {own:?} and {met:?}; told {:?}",
            tool.rows().iter().map(|r| r.kind()).collect::<Vec<_>>(),
            if ok {
                scene.told(&tool)
            } else {
                vec![(9, format!("{:?}", scene.session.way_out(&tool).why))]
            }
        );
    }
}

/// Every pair of leans, each way round: which kind it lands as, and what is
/// said beside how the two faces stand.
#[test]
fn rv_leans_each_way_round() {
    for (part, plate) in [
        (10.0, 10.0),
        (10.00001, 10.0),
        (13.0, 10.0),
        (10.0, -10.0),
        (45.0, 45.0),
        (44.0, 46.0),
        (46.0, 44.0),
        (44.9999, 45.0),
        (45.0, 44.9999),
        (2.0, 60.0),
        (60.0, 2.0),
        (28.0, 60.0),
        (32.0, 60.0),
        (60.0, 32.0),
        (0.0, 60.0),
        (1e-8, 5.0),
        (1e-5, 5.0),
        (6e-5, 11e-5),
        (6e-5, 6e-5),
    ] {
        let (mut scene, mut tool, picks) = by_their_sides([plate, part]);
        scene.give(&mut tool, picks);
        let ok = scene.offered(&mut tool);
        let turned = |by: f64| {
            let (s, c) = by.to_radians().sin_cos();
            [c, s, 0.0]
        };
        let looks = scene.stands().linear * Vec3::from_array(turned(part));
        let off = looks.dot(Vec3::from_array(turned(plate))).clamp(-1.0, 1.0);
        eprintln!(
            "part {part} plate {plate}: landed {ok} {:?} faces {:.4} deg; {:?}",
            tool.rows().iter().map(|r| r.kind()).collect::<Vec<_>>(),
            off.acos().to_degrees(),
            if ok {
                scene.told(&tool)
            } else {
                vec![(
                    9,
                    scene
                        .session
                        .way_out(&tool)
                        .why
                        .map(|w| w.to_string())
                        .unwrap_or_default(),
                )]
            }
        );
    }
}
