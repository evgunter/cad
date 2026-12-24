//! Second-read probes of the document draft: the walk before and after
//! the fix pass over documents, and the draft's property over more bodies.
use super::*;
use editor_core::coincide::{Construction, Map, OLD_WALK, Unwalked, construction};
use editor_core::{Bodies, Formula, Spell, VarId};
use std::collections::BTreeMap;
use std::sync::atomic::Ordering;

type Said = Result<Construction, Unwalked>;

fn both(doc: &ProfileDoc, read: VarId, name: &StableName) -> (Said, Said) {
    OLD_WALK.store(true, Ordering::SeqCst);
    let old = construction(doc, read, name, Tol::witness());
    OLD_WALK.store(false, Ordering::SeqCst);
    (old, construction(doc, read, name, Tol::witness()))
}

fn kind_of(s: &Said) -> String {
    match s {
        Ok(_) => "ok".into(),
        Err(e) => format!("{e:?}")
            .split(['(', ' '])
            .next()
            .unwrap()
            .to_owned(),
    }
}

/// Every cell of every body variable of `doc`, walked both ways.
fn compare(what: &str, doc: &ProfileDoc, tally: &mut BTreeMap<String, usize>) -> usize {
    let ev = eval::<f64>(doc);
    let mut n = 0;
    let mut shown = 0;
    for &var in doc.vars().keys() {
        let picked = doc.pick(var).is_some();
        if !doc.holds_body(var) && !picked {
            continue;
        }
        let Some(table) = ev.table_at(if picked {
            doc.pick(var).unwrap().placement
        } else {
            var
        }) else {
            continue;
        };
        for (name, _) in table.iter() {
            if name.kind == EntityKind::Body {
                continue;
            }
            n += 1;
            let (old, new) = both(doc, var, name);
            *tally
                .entry(format!(
                    "{} -> {}{}",
                    kind_of(&old),
                    kind_of(&new),
                    if old == new { "" } else { " CHANGED" }
                ))
                .or_default() += 1;
            if old != new && shown < 3 {
                shown += 1;
                println!("{what}: {name}\n   old {old:?}\n   new {new:?}");
            }
        }
    }
    println!("{what}: {n} cells");
    n
}

fn place(
    doc: ProfileDoc,
    read: impl Into<BodyRead<Formula>>,
    at: [f64; 3],
) -> (ProfileDoc, RecipeNodeId) {
    let (doc, copy) = fixture::insert(doc, fixture::stood(read));
    let at = editor_core::Frame {
        columns: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        translation: at,
    };
    (fixture::pin(doc, copy, &at, &EvalOptions::default()), copy)
}

fn gather(doc: ProfileDoc, of: &[RecipeNodeId]) -> (ProfileDoc, RecipeNodeId) {
    let one = |&id: &RecipeNodeId| Spell::One(BodyRead::plain(Operand::output(id, 0)));
    fixture::insert(
        doc,
        Node::Assemble {
            members: Bodies::Spelled(of.iter().map(one).collect()),
        },
    )
}

/// A sub-assembly held twice in one assembly, that copied: two picks of
/// one bolt through its two copies.
fn nested() -> (ProfileDoc, RecipeNodeId, RecipeNodeId, [Operand; 2]) {
    let (doc, bolt) = block();
    let (doc, plate) = slab(doc, vec![rect((10.0, 12.0), (0.0, 1.0))], 1.0);
    let (doc, b) = place(doc, Operand::output(bolt, 0), [0.0; 3]);
    let (doc, p) = place(doc, Operand::output(plate, 0), [0.0; 3]);
    let (doc, inner) = gather(doc, &[b, p]);
    let (doc, one) = place(doc, Operand::output(inner, 0), [0.0; 3]);
    let (doc, two) = place(doc, Operand::output(inner, 0), [0.0, 20.0, 7.0]);
    let (doc, outer) = gather(doc, &[one, two]);
    let (doc, copy) = place(doc, Operand::output(outer, 0), [0.0; 3]);
    let v = |id| doc.output(id, 0).unwrap();
    let picks = [one, two].map(|c| Operand::pick(Operand::Node(copy), vec![v(c), v(b)]));
    (doc, bolt, copy, picks)
}

fn split_at(
    doc: ProfileDoc,
    read: impl Into<BodyRead<Formula>>,
    plane: RoleRead<Operand>,
) -> (ProfileDoc, RecipeNodeId) {
    fixture::insert(
        doc,
        Node::Split {
            target: read.into(),
            tool: plane,
        },
    )
}

/// One test, since the switch is one static.
#[test]
fn r1_the_walk_before_and_after() {
    let mut tally = BTreeMap::new();
    let mut n = 0;
    let mut docs = crate::corpus::documents();
    docs.extend([
        crate::corpus::cup::document(),
        crate::corpus::vessel::document(),
        crate::corpus::drafted_box::document(),
    ]);
    for d in &docs {
        n += compare(d.name, &d.doc, &mut tally);
    }
    println!("CORPUS {n} cells {tally:#?}");

    let mut tally = BTreeMap::new();
    // Splits, mirrors, drafts and copies of a pick, and of a nested one.
    let (doc, bolt, _, [one, two]) = nested();
    let mut doc = doc;
    let mut halves = Vec::new();
    for pick in [one, two] {
        let (d, c) = fixture::insert(doc, fixture::stood(pick.clone()));
        // A level plane read off the copy just made.
        let mid = fixture::plane_on(&d, Operand::output(c, 0), top_mid(&d, c), [0.0, 0.0, 1.0]);
        let (d, s) = split_at(d, Operand::output(c, 0), mid);
        let strut = fixture::prism_edges(&d, bolt, 4)[2].clone();
        let (d, f) = fixture::insert(d, Node::chamfer(pick, len(0.2), vec![strut]));
        halves.push((c, s, f));
        doc = d;
    }
    compare("nested picks", &doc, &mut tally);
    println!("SYNTHETIC {tally:#?}");
    let cap = fname(bolt, RoleSeg::Cap(CapEnd::End));
    let say = |id: RecipeNodeId, port: u8| both(&doc, doc.output(id, port).unwrap(), &cap);
    for (i, what) in ["copy", "chamfer"].iter().enumerate() {
        let at = |h: &(RecipeNodeId, RecipeNodeId, RecipeNodeId)| if i == 0 { h.0 } else { h.2 };
        let (a, b) = (say(at(&halves[0]), 0), say(at(&halves[1]), 0));
        println!(
            "{what} of the bolt through one sub-assembly and the other, z = 2 and z = 9:\n  old same {}\n  new same {}\n  {:?}\n  {:?}",
            a.0.is_ok() && a.0 == b.0,
            a.1.is_ok() && a.1 == b.1,
            a.1,
            b.1
        );
    }
}

fn top_mid(doc: &ProfileDoc, c: RecipeNodeId) -> [f64; 3] {
    let zs: Vec<f64> = planes(doc, c)
        .iter()
        .filter(|(_, p)| p[2] > 0.9)
        .map(|(_, p)| p[3])
        .collect();
    [0.0, 0.0, zs[0] - 1.0]
}

/// A scene whose walls and caps are found by geometry on a copy of `read`.
fn found(
    what: &'static str,
    doc: ProfileDoc,
    read: BodyRead<Formula>,
    bare: impl Fn(StableName) -> StableName,
) -> Scene {
    let (d, c) = fixture::insert(doc.clone(), fixture::stood(read.clone()));
    let faces = planes(&d, c);
    let by = |axis: usize, sign: f64| {
        let mut hit: Vec<_> = faces
            .iter()
            .filter(|(_, p)| p[axis] * sign > 0.99)
            .collect();
        hit.sort_by(|a, b| b.1[3].total_cmp(&a.1[3]));
        bare(
            hit.first()
                .unwrap_or_else(|| panic!("{what}: no face {axis} {sign}"))
                .0
                .clone(),
        )
    };
    println!("{what}: walls {} | {}", by(0, 1.0), by(1, -1.0));
    Scene::new(
        what,
        doc,
        read,
        vec![by(0, 1.0), by(1, -1.0)],
        [by(2, -1.0), by(2, 1.0)],
    )
}

/// The unit's own property, over bodies its test does not hold.
#[test]
fn r2_the_property_over_more_bodies() {
    let mut out = Vec::new();
    let undo = |name: StableName| match &name.path[0] {
        RoleSeg::Member { of, .. } => (**of).clone(),
        _ => name.clone(),
    };
    let id = |n: StableName| n;
    // A family of families.
    let (doc, k) = fixture::index(empty("nested_family"), "k", 2);
    let (doc, j) = fixture::index_of(doc, "j", Formula::count(2), Some(k));
    let (doc, profile) = fixture::insert(
        doc,
        Node::Profile(fixture::desc(vec![rect((0.0, 4.0), (0.0, 3.0))])),
    );
    let part = |v, by| Formula::mul(fixture::scalar_of(v), len(by)).unwrap();
    let h = Formula::add(Formula::add(len(2.0), part(k, 0.5)).unwrap(), part(j, 0.25)).unwrap();
    let (doc, fam) = fixture::insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: h,
        },
    );
    let doc = fixture::yielded(doc, fam);
    out.push(found(
        "a family of families",
        doc.clone(),
        BodyRead::member(fam, &[1, 0]),
        undo,
    ));
    // A member through a source is a further spelling of one body.
    let (doc, fam) = blocks();
    // A member under a pick.
    let (doc, m) = place(doc, BodyRead::member(fam, &[1]), [0.0; 3]);
    let (doc, other) = slab(doc, vec![rect((10.0, 12.0), (0.0, 1.0))], 1.0);
    let (doc, o) = place(doc, Operand::output(other, 0), [0.0; 3]);
    let (doc, pair) = gather(doc, &[m, o]);
    let (doc, copy) = place(doc, Operand::output(pair, 0), [1.0, 2.0, 3.0]);
    let piece = doc.output(m, 0).unwrap();
    let pick = Operand::pick(Operand::Node(copy), vec![piece]);
    let s = found(
        "a member under a pick",
        doc,
        BodyRead::plain(pick.clone()),
        id,
    );
    // Poses off a pick take the whole copy's spelling.
    let (d, c) = fixture::insert(s.doc.clone(), fixture::stood(pick.clone()));
    let caps: Vec<_> = [-1.0, 1.0]
        .iter()
        .map(|s| {
            planes(&d, c)
                .into_iter()
                .find(|(_, p)| p[2] * s > 0.9)
                .unwrap()
                .0
        })
        .map(|n| fixture::member_name(&d, pair, m, n))
        .collect();
    let [a, b]: [StableName; 2] = caps.try_into().unwrap();
    out.push(Scene::new(
        "a member under a pick",
        s.doc,
        s.read,
        s.walls,
        [a, b],
    ));
    // A nested pick.
    let (doc, bolt, _, [_, two]) = nested();
    let (d, c) = fixture::insert(doc.clone(), fixture::stood(two.clone()));
    let level = fixture::plane_on(&d, Operand::output(c, 0), top_mid(&d, c), [0.0, 0.0, 1.0]);
    let walls = sides(&doc, bolt)[1..3].to_vec();
    // its poses are read off a copy of it, so they stand in its space
    out.push(Scene {
        what: "a nested pick",
        doc: d,
        read: BodyRead::plain(two),
        walls,
        neutral: level.clone(),
        pull: RoleRead::through(level.read, PoseRole::Normal),
    });
    // A split's half.
    for port in [0, 1] {
        let (doc, b) = block();
        let mid = fixture::plane_on(
            &doc,
            Operand::output(b, 0),
            [0.0, 0.0, 1.0],
            [0.0, 0.0, 1.0],
        );
        let (doc, s) = split_at(doc, Operand::output(b, 0), mid);
        out.push(found(
            "a split's half",
            doc,
            BodyRead::plain(Operand::output(s, port)),
            id,
        ));
    }
    // A split's half that cuts a wall in two: along x.
    let (doc, b) = block();
    let mid = fixture::plane_on(
        &doc,
        Operand::output(b, 0),
        [2.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
    );
    let (doc, s) = split_at(doc, Operand::output(b, 0), mid);
    out.push(found(
        "half across the walls",
        doc,
        BodyRead::plain(Operand::output(s, 0)),
        id,
    ));
    // A mirror whose plane is a wall: a cell on it is the source's.
    let (doc, b) = block();
    let wall = facing(&doc, b, [1.0, 0.0, 0.0], [4.0, 1.5, 1.0]);
    let plane = fixture::plane(Operand::select(Operand::output(b, 0), vec![wall]));
    let (doc, mir) = fixture::insert(
        doc,
        Node::Mirror {
            body: Operand::output(b, 0).into(),
            plane: plane.into(),
        },
    );
    out.push(found(
        "a mirror",
        doc,
        BodyRead::plain(Operand::output(mir, 0)),
        id,
    ));
    // A merged face: two boxes flush on y = 0 and on both caps.
    let (doc, a) = block();
    let (doc, b) = slab(doc, vec![rect((4.0, 7.0), (0.0, 1.0))], 2.0);
    let (doc, a) = place(doc, Operand::output(a, 0), [0.0; 3]);
    let (doc, b) = place(doc, Operand::output(b, 0), [0.0; 3]);
    let (doc, u) = fixture::insert(
        doc,
        Node::Union {
            members: Bodies::spelled(vec![
                Operand::output(a, 0).into(),
                Operand::output(b, 0).into(),
            ]),
        },
    );
    out.push(found(
        "a merged face",
        doc,
        BodyRead::plain(Operand::output(u, 0)),
        id,
    ));
    for scene in out {
        let what = scene.what;
        let (doc, source) = fixture::insert(scene.doc.clone(), fixture::stood(scene.read.clone()));
        let (doc, draft) = scene.drafted(doc, TWO);
        let ev = eval::<f64>(&doc);
        if ev.value(draft).is_none() {
            println!(
                "{what}: DOES NOT BUILD {:?}",
                ev.node_error(draft).map(|e| e.kind.to_string())
            );
            continue;
        }
        let was = planes(&doc, source);
        let read = doc.output(draft, 0).unwrap();
        let (mut turned, mut bad) = (0, 0);
        for (name, is) in planes(&doc, draft) {
            let Some((_, before)) = was.iter().find(|(held, _)| *held == name) else {
                println!("{what}: {name} is no face of what it read");
                continue;
            };
            let left = before.iter().zip(is).all(|(a, b)| (a - b).abs() < 1e-9);
            turned += usize::from(!left);
            match construction(&doc, read, &name, Tol::witness()) {
                Ok(w) if w.maps.contains(&Map::Drafted(draft)) != left => {
                    let s =
                        construction(&doc, doc.output(source, 0).unwrap(), &name, Tol::witness());
                    if s.as_ref().map(|s| &s.origin) != Ok(&w.origin) {
                        println!("{what}: {name}: origin {w:?} against {s:?}");
                    }
                }
                other => {
                    bad += 1;
                    println!("{what}: WRONG {name}: left {left}, walk {other:?}");
                }
            }
        }
        println!("{what}: turned {turned}, wrong {bad}");
    }
}

/// Two drafts one on the other in one binder, over a member of another
/// family: the member is one step down.
#[test]
fn r3_a_draft_of_a_draft_in_a_family() {
    let count = |k| Formula::var(k, editor_core::Dimension::Count);
    let (doc, fam) = blocks();
    let (doc, j) = fixture::index(doc, "j", 2);
    let read = BodyRead::indexed(Operand::output(fam, 0), vec![count(j)]);
    let walls = sides(&doc, fam);
    let scene = Scene::new("first", doc, read, walls[1..2].to_vec(), caps(fam));
    let (doc, first) = scene.drafted(scene.doc.clone(), TWO);
    // The same wall again, in the spellings a member's cell may have.
    let (d, one) = fixture::insert(
        fixture::yielded(doc.clone(), first),
        fixture::stood(BodyRead::member(first, &[1])),
    );
    let said = planes(&d, one)
        .into_iter()
        .find(|(n, _)| {
            let w = construction(&d, d.output(one, 0).unwrap(), n, Tol::witness()).unwrap();
            w.maps.contains(&Map::Drafted(first))
        })
        .unwrap()
        .0;
    let RoleSeg::Member { of: inner, .. } = &said.path[0] else {
        panic!("{said:?}")
    };
    let RoleSeg::Member { of: bare, .. } = &inner.path[0] else {
        panic!("{inner:?}")
    };
    let pick = [(**inner).clone(), (**bare).clone()]
        .into_iter()
        .find_map(|w| {
            let node = Node::draft(
                Operand::output(first, 0),
                vec![w.clone()],
                scene.neutral.clone(),
                scene.pull.clone(),
                ang(2.0 * TWO),
            );
            let (d, second) = fixture::insert(doc.clone(), node);
            let y = fixture::yielded(d.clone(), second);
            let (y, one) = fixture::insert(y, fixture::stood(BodyRead::member(second, &[1])));
            let e = eval::<f64>(&y).node_error(one).map(|e| e.kind.to_string());
            println!("second draft by {w}: {e:?}");
            e.is_none().then_some((d, second))
        });
    let Some((doc, second)) = pick else { return };
    // The second selects nothing by name here: its walk is what is asked.
    let doc = fixture::yielded(fixture::yielded(doc, first), second);
    for (fam_of, what) in [(first, "one draft"), (second, "a draft of it")] {
        let (d, one) = fixture::insert(doc.clone(), fixture::stood(BodyRead::member(fam_of, &[1])));
        let ev = eval::<f64>(&d);
        println!(
            "{what}: {:?}",
            ev.node_error(one).map(|e| e.kind.to_string())
        );
        let Some(t) = eval::<f64>(&d)
            .table_at(d.output(one, 0).unwrap())
            .map(|t| t.iter().map(|(n, _)| n.clone()).collect::<Vec<_>>())
        else {
            continue;
        };
        for n in t.iter().filter(|n| n.kind == EntityKind::Face) {
            println!(
                "   {n}: {:?}",
                construction(&d, d.output(one, 0).unwrap(), n, Tol::witness()).map(|c| c.maps)
            );
        }
    }
}

/// The filed row's first case: a chamfer under a draft whose pull is a
/// plane's normal, deleted by the gesture; and the same with a split and
/// a mirror, which no draft is in.
#[test]
fn r4_the_delete_gesture_and_a_role() {
    let read = |n| Operand::output(n, 0);
    for case in [
        "draft",
        "mirror of a frame's xy",
        "split by a plane",
        "chamfer alone",
    ] {
        let (doc, b) = block();
        let near = fixture::prism_edges(&doc, b, 4)[2].clone();
        let (doc, first) = fixture::insert(doc, Node::chamfer(read(b), len(0.5), vec![near]));
        let cap = |i: usize| {
            fixture::plane(Operand::select(
                read(first),
                vec![fixture::member_name(&doc, first, b, caps(b)[i].clone())],
            ))
        };
        let (doc, last) = match case {
            "draft" => {
                let walls = sides(&doc, b)
                    .into_iter()
                    .map(|w| fixture::member_name(&doc, first, b, w))
                    .collect::<Vec<_>>();
                let node = Node::draft(
                    read(first),
                    walls,
                    cap(0),
                    RoleRead::through(cap(1), PoseRole::Normal),
                    ang(TWO),
                );
                fixture::insert(doc.clone(), node)
            }
            "mirror of a frame's xy" => {
                let plane = framed(&doc, first);
                fixture::insert(
                    doc.clone(),
                    Node::Mirror {
                        body: read(first).into(),
                        plane,
                    },
                )
            }
            "split by a plane" => {
                let plane = fixture::plane_on(&doc, read(first), [0.0, 0.0, 1.0], [0.0, 0.0, 1.0]);
                fixture::insert(
                    doc.clone(),
                    Node::Split {
                        target: read(first).into(),
                        tool: plane,
                    },
                )
            }
            _ => (doc.clone(), first),
        };
        println!(
            "{case}: builds before {:?}",
            eval::<f64>(&doc)
                .node_error(last)
                .map(|e| e.kind.to_string())
        );
        match editor_core::continuation::splice(&doc, first) {
            Ok(Some(s)) => {
                let mut run = editor_core::Recording::start(&doc, Tol::witness());
                match s.apply(&mut run) {
                    Ok(_) => {
                        let doc = run.finish().expect("finishes").doc;
                        println!(
                            "{case}: DELETED, after: {:?}",
                            eval::<f64>(&doc)
                                .node_error(last)
                                .map(|e| e.kind.to_string())
                        );
                    }
                    Err(e) => println!("{case}: REFUSED {e}"),
                }
            }
            other => println!("{case}: {:?}", other.map(|o| o.is_some())),
        }
    }
}

fn framed(doc: &ProfileDoc, b: RecipeNodeId) -> RoleRead<Operand> {
    fixture::plane_on_frame(doc, Operand::output(b, 0), [0.0, 0.0, 1.0], [0.0, 0.0, 1.0])
}

/// The neighbouring row's first case: three chamfers, the first deleted.
#[test]
fn r5_the_delete_gesture_and_a_name_two_steps_on() {
    let read = |n| Operand::output(n, 0);
    let (doc, b) = block();
    let struts = fixture::prism_edges(&doc, b, 4);
    let (doc, f1) = fixture::insert(
        doc,
        Node::chamfer(read(b), len(0.3), vec![struts[2].clone()]),
    );
    let n2 = fixture::member_name(&doc, f1, b, struts[5].clone());
    let (doc, f2) = fixture::insert(doc, Node::chamfer(read(f1), len(0.3), vec![n2]));
    let n3 = fixture::member_name(
        &doc,
        f2,
        f1,
        fixture::member_name(&doc, f1, b, struts[8].clone()),
    );
    let (doc, f3) = fixture::insert(doc, Node::chamfer(read(f2), len(0.3), vec![n3]));
    println!(
        "three chamfers: before {:?}",
        eval::<f64>(&doc).node_error(f3).map(|e| e.kind.to_string())
    );
    let s = editor_core::continuation::splice(&doc, f1)
        .unwrap()
        .unwrap();
    let mut run = editor_core::Recording::start(&doc, Tol::witness());
    match s.apply(&mut run) {
        Ok(_) => {
            let doc = run.finish().unwrap().doc;
            println!(
                "three chamfers: after {:?}",
                eval::<f64>(&doc).node_error(f3).map(|e| e.kind.to_string())
            );
        }
        Err(e) => println!("three chamfers: REFUSED {e}"),
    }
}

/// A block and two drafts of it in one binder: each selects one wall.
#[test]
fn r6_a_block_and_two_drafts_in_one_binder() {
    let (doc, k) = fixture::index(empty("chain"), "k", 2);
    let (doc, profile) = fixture::insert(
        doc,
        Node::Profile(fixture::desc(vec![rect((0.0, 4.0), (0.0, 3.0))])),
    );
    let h = Formula::add(
        len(2.0),
        Formula::mul(fixture::scalar_of(k), len(0.5)).unwrap(),
    )
    .unwrap();
    let (doc, e) = fixture::insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: h,
        },
    );
    let walls = sides(&doc, e);
    let scene = Scene::new(
        "chain",
        doc,
        BodyRead::plain(Operand::output(e, 0)),
        walls[..1].to_vec(),
        caps(e),
    );
    let (doc, first) = scene.drafted(scene.doc.clone(), TWO);
    let node = Node::draft(
        Operand::output(first, 0),
        walls[1..2].to_vec(),
        scene.neutral.clone(),
        scene.pull.clone(),
        ang(TWO),
    );
    let (doc, second) = fixture::insert(doc, node);
    let doc = fixture::yielded(doc, second);
    // What the member k = 1 was drafted from: the same block, 2.5 tall.
    let (doc, alone) = slab(doc, vec![rect((0.0, 4.0), (0.0, 3.0))], 2.5);
    let (doc, plain) = fixture::insert(doc, fixture::stood(Operand::output(alone, 0)));
    let (doc, one) = fixture::insert(doc, fixture::stood(BodyRead::member(second, &[1])));
    let ev = eval::<f64>(&doc);
    println!(
        "chain: {:?}",
        ev.node_error(one).map(|e| e.kind.to_string())
    );
    let was = planes(&doc, plain);
    for (n, p) in planes(&doc, one) {
        let left = was
            .iter()
            .any(|(_, q)| q.iter().zip(p).all(|(a, b)| (a - b).abs() < 1e-9));
        let w = construction(&doc, doc.output(one, 0).unwrap(), &n, Tol::witness());
        let d = w.as_ref().map(|w| {
            w.maps
                .iter()
                .filter(|m| matches!(m, Map::Drafted(_)))
                .count()
        });
        println!("  left {left} drafted maps {d:?} | {n}");
    }
}
