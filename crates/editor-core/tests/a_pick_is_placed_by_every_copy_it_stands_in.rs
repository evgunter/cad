//! **A picked piece is placed by every copy it stands in**
//! (`coincide::construction`): a pick reaches its piece through the
//! copy, and through each placement that holds the piece inside it, and
//! the coincidence walk names them all. So two picks are one
//! construction only where the piece is placed alike whatever the
//! variables are.
//!
//! The fixture: a bolt and a plate assembled (`inner`), that assembly
//! placed twice in another (`outer`), the second time `s` along `x` and
//! further along `y`, and `outer` placed in the world, once by itself and once by
//! a copy of a copy `t` along `x`. At `s = t = 0` the two bolts' walls
//! across `x` lie on one plane, and at no other value.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::a_pick_of_a_pick_reaches_the_copy_it_reads::{block, evaluate};
use crate::fixture::{self, ang, fname, insert, len, step, stood};
use editor_core::coincide::{Construction, Proof, Rung, Unwalked, construction};
use editor_core::names::{EntityKey, EntityRef};
use editor_core::pose::{PoseDef, PoseRole, RoleRead};
use editor_core::{
    Bodies, BodyRead, CapEnd, Coord, Dimension, DocEdit, EditError, Evaluation, Formula, FreeValue,
    FreeVar, Node, Operand, PersistError, Placed, ProfileDoc, RecipeNodeId, SnapshotError,
    StableName, TargetAxis, UnitSym, VarDecl, VarId, VarName,
};
use geom_core::Tol;

const VARIABLES: [&str; 2] = ["s", "t"];

/// A copy of `body` in the world, slid `x` along `x` and `y` along `y`.
fn slid(doc: ProfileDoc, body: RecipeNodeId, x: Formula, y: f64) -> (ProfileDoc, RecipeNodeId) {
    let slides = vec![
        (Coord::slide(TargetAxis::X), x),
        (Coord::slide(TargetAxis::Y), len(y)),
    ];
    let bundle = Placed::of(&doc, Vec::new(), slides).bundle();
    let node = fixture::place_node(&doc, BodyRead::plain(Operand::output(body, 0)), bundle);
    insert(doc, node)
}

fn assembled(doc: ProfileDoc, of: [RecipeNodeId; 2]) -> (ProfileDoc, RecipeNodeId) {
    let members = Bodies::spelled(of.map(Into::into).to_vec());
    insert(doc, Node::Assemble { members })
}

/// The module's fixture.
struct Nested {
    doc: ProfileDoc,
    bolt: RecipeNodeId,
    /// The bolt's placement in `inner`.
    held: RecipeNodeId,
    inner: RecipeNodeId,
    /// `inner`'s two placements in `outer`.
    twice: [RecipeNodeId; 2],
    outer: RecipeNodeId,
    /// `outer`'s copy, and the copy of its copy `t` along.
    copies: [RecipeNodeId; 2],
}

/// The fixture, the second bolt `beyond` along `y` from the first.
fn nested(label: &str, beyond: f64) -> Nested {
    let mut doc = ProfileDoc::empty_derived(label, Tol::witness());
    for name in VARIABLES {
        let edit = DocEdit::DeclareVar {
            name: VarName::from_static(name),
            def: VarDecl::Free(FreeVar::Continuous {
                dim: Dimension::Length,
                value: 0.0,
                display_unit: UnitSym::canonical_for(Dimension::Length),
                distribution: None,
            }),
        };
        doc = step(doc, edit).0;
    }
    let [s, t] = VARIABLES.map(|v| Formula::named(VarName::from_static(v), Dimension::Length));
    let (doc, bolt) = block(doc, 0.5, len(1.0));
    let (doc, plate) = block(doc, 0.25, len(0.5));
    let (doc, held) = slid(doc, bolt, len(0.0), 0.0);
    let (doc, beside) = slid(doc, plate, len(5.0), 0.0);
    let (doc, inner) = assembled(doc, [held, beside]);
    let (doc, one) = slid(doc, inner, len(0.0), 0.0);
    let (doc, two) = slid(doc, inner, s, beyond);
    let (doc, outer) = assembled(doc, [one, two]);
    let (doc, copy) = slid(doc, outer, len(0.0), 0.0);
    let (doc, between) = slid(doc, outer, t, 0.0);
    let (doc, copied) = slid(doc, between, len(0.0), 0.0);
    Nested {
        doc,
        bolt,
        held,
        inner,
        twice: [one, two],
        outer,
        copies: [copy, copied],
    }
}

impl Nested {
    fn out(&self, node: RecipeNodeId) -> VarId {
        self.doc.output(node, 0).expect("a body")
    }

    /// The bolt out of copy `c`, through `inner`'s placement `i`: by one
    /// pick, and by a pick of a pick.
    fn picks(&self, c: usize, i: usize) -> [Operand; 2] {
        let copy = || Operand::Node(self.copies[c]);
        let (via, bolt) = (self.out(self.twice[i]), self.out(self.held));
        [
            Operand::pick(copy(), vec![via, bolt]),
            Operand::pick(Operand::pick(copy(), vec![via]), vec![bolt]),
        ]
    }

    /// The bolt's name `name` as `outer` and its copies hold it, through
    /// `inner`'s placement `i`.
    fn whole(&self, i: usize, name: StableName) -> StableName {
        let inner = fixture::member_name(&self.doc, self.inner, self.held, name);
        fixture::member_name(&self.doc, self.outer, self.twice[i], inner)
    }
}

/// What reads a pick.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Verb {
    Nothing,
    Draft,
    Chamfer,
    Split,
}

const VERBS: [Verb; 4] = [Verb::Nothing, Verb::Draft, Verb::Chamfer, Verb::Split];

/// `pick` with `verb` over it: what reads the body made.
fn over(doc: ProfileDoc, bolt: RecipeNodeId, pick: &Operand, verb: Verb) -> (ProfileDoc, Operand) {
    // The poses are read off a copy of the piece, which stands where the
    // piece does.
    let (doc, here) = insert(doc, stood(BodyRead::plain(pick.clone())));
    let base = fname(
        bolt,
        editor_core::test_support::cap_role(&doc, bolt, CapEnd::Start, geom_core::Tol::witness()),
    );
    let base = fixture::plane(Operand::select(Operand::output(here, 0), vec![base]));
    let normal = RoleRead::through(base.clone(), PoseRole::Normal);
    let node = match verb {
        Verb::Nothing => return (doc, pick.clone()),
        Verb::Draft => {
            let wall = fname(bolt, fixture::wall(&doc, bolt, 0));
            let read = BodyRead::plain(pick.clone());
            Node::draft(read, vec![wall], RoleRead::plain(base), normal, ang(0.05))
        }
        Verb::Chamfer => {
            let strut = fixture::prism_edges(&doc, bolt, 4)[8].clone();
            Node::chamfer(pick.clone(), len(0.1), vec![strut])
        }
        Verb::Split => {
            let half = Operand::Pose(Box::new(PoseDef::Slide {
                pose: RoleRead::plain(base),
                along: normal,
                by: len(-0.5),
            }));
            Node::Split {
                target: BodyRead::plain(pick.clone()),
                tool: RoleRead::plain(half),
            }
        }
    };
    let (doc, made) = insert(doc, node);
    (doc, Operand::output(made, 0))
}

/// `doc` with `s` and `t` at `at`.
fn moved(mut doc: ProfileDoc, at: [f64; 2]) -> ProfileDoc {
    for (name, value) in VARIABLES.into_iter().zip(at) {
        let var = doc.var_named(name).expect("declared").into();
        let value = FreeValue::Continuous(value);
        doc = step(doc, DocEdit::SetVarValue { var, value }).0;
    }
    doc
}

/// The faces of `copy`'s body by name, each with its plane where it
/// stands.
fn planes(ev: &Evaluation<f64>, copy: RecipeNodeId) -> Vec<(StableName, [f64; 4])> {
    let value = ev.usable(copy).unwrap_or_else(|_| {
        let why = ev.node_error(copy).map(|e| e.kind.to_string());
        panic!("{copy:?} builds: {why:?}")
    });
    let solid = &fixture::in_space(value.payload.output_body(0).expect("one body"));
    let table = ev.table_at(copy).expect("a table");
    let mut named: Vec<_> = solid
        .faces()
        .map(|(face, _)| {
            let p = topo::face_normal::face_plane(solid, face).expect("a plane face");
            let [x, y, z] = p.normal.to_array();
            let off = (p.origin - geom_core::Point3::origin()).dot(p.normal);
            let key = EntityKey::Face(face);
            let name = table.name_of(&EntityRef { body: 0, key });
            (name.expect("every face is named").clone(), [x, y, z, off])
        })
        .collect();
    named.sort_by(|a, b| a.0.cmp(&b.0));
    named
}

/// One face of one body: how it is constructed, and its plane at each
/// value of the variables.
struct Seen {
    at: Result<Construction, Unwalked>,
    planes: Vec<[f64; 4]>,
}

fn on_one_plane(a: &Seen, b: &Seen, at: usize) -> bool {
    a.planes[at]
        .iter()
        .zip(&b.planes[at])
        .all(|(a, b)| (a - b).abs() < 1e-9)
}

/// Two bodies' faces against each other.
struct Pair {
    of: [usize; 2],
    /// How many pairs of faces are one construction.
    one: usize,
    /// How many are on one plane at `s = t = 0` alone.
    only_here: usize,
}

/// **Every pair of `copies`, each the copy of a body read**, with every
/// face of either held to the property: one construction is one plane at
/// every value of the variables.
fn pairs(doc: &ProfileDoc, copies: &[RecipeNodeId]) -> Vec<Pair> {
    let at: Vec<Evaluation<f64>> = [[0.0, 0.0], [0.5, 0.25]]
        .into_iter()
        .map(|at| evaluate(&moved(doc.clone(), at), None, true))
        .collect();
    let seen = |&copy: &RecipeNodeId| -> Vec<Seen> {
        let Some(Node::Place { source, .. }) = doc.node(copy) else {
            panic!("a copy")
        };
        let read = doc.through_sources(source.read).read;
        let faces: Vec<_> = at.iter().map(|ev| planes(ev, copy)).collect();
        let one = |f: usize| {
            let name = &faces[0][f].0;
            let planes = faces.iter().map(|faces| {
                assert_eq!(faces[f].0, *name, "one name at every value");
                faces[f].1
            });
            Seen {
                at: construction(doc, read, name, Tol::witness()),
                planes: planes.collect(),
            }
        };
        (0..faces[0].len()).map(one).collect()
    };
    let seen: Vec<Vec<Seen>> = copies.iter().map(seen).collect();
    let mut out = Vec::new();
    for i in 0..seen.len() {
        for j in i + 1..seen.len() {
            let mut pair = Pair {
                of: [i, j],
                one: 0,
                only_here: 0,
            };
            for (a, b) in seen[i]
                .iter()
                .flat_map(|a| seen[j].iter().map(move |b| (a, b)))
            {
                let together = (0..at.len()).all(|k| on_one_plane(a, b, k));
                pair.only_here += usize::from(on_one_plane(a, b, 0) && !together);
                if a.at.is_ok() && a.at == b.at {
                    assert!(together, "bodies {i} and {j}: {:?}", a.at);
                    pair.one += 1;
                }
            }
            out.push(pair);
        }
    }
    out
}

/// **Two faces of picked pieces are one construction only where they stay
/// on one plane when every variable moves**, over every pair of picks of
/// the bolt (by one path and by two, by one pick and by a pick of a pick,
/// out of a copy and out of a copy of a copy), read as they are and under
/// a draft, a chamfer and a split. The faces of two picks by one path are
/// one construction wherever no verb made them.
#[test]
fn faces_of_two_picks_are_one_construction_only_where_they_move_together() {
    for verb in VERBS {
        let n = nested("picks_move_together", 3.0);
        let mut doc = n.doc.clone();
        let mut bodies = Vec::new();
        for (c, i) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
            for pick in n.picks(c, i) {
                let (next, read) = over(doc, n.bolt, &pick, verb);
                let (next, copy) = insert(next, stood(BodyRead::plain(read)));
                doc = next;
                bodies.push(((c, i), copy));
            }
        }
        let copies: Vec<_> = bodies.iter().map(|&(_, copy)| copy).collect();
        let pairs = pairs(&doc, &copies);
        for pair in &pairs {
            let [(path, _), (other, _)] = pair.of.map(|i| bodies[i]);
            // A draft turned one wall, a chamfer minted a face, and a
            // split made a section on a plane read off its own copy.
            let shared = match verb {
                Verb::Nothing | Verb::Chamfer => 6,
                Verb::Draft | Verb::Split => 5,
            };
            let want = if path == other { shared } else { 0 };
            assert_eq!(pair.one, want, "{verb:?}, {path:?} and {other:?}");
        }
        let here = pairs.iter().any(|pair| pair.only_here > 0);
        assert!(here, "{verb:?}: faces line up at s = t = 0 alone");
    }
}

/// **A piece read by its pick and the same piece read in the whole copy
/// are one construction**, at every depth and through a copy of a copy.
#[test]
fn a_pick_is_the_construction_the_whole_copy_holds() {
    let n = nested("a_pick_in_place", 3.0);
    for (c, i) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
        for pick in n.picks(c, i) {
            let (doc, copy) = insert(n.doc.clone(), stood(BodyRead::plain(pick)));
            let Some(Node::Place { source, .. }) = doc.node(copy) else {
                panic!("a copy")
            };
            for wall in 0..4 {
                let name = fname(n.bolt, fixture::wall(&doc, n.bolt, wall));
                let walk = |read, name: &StableName| {
                    construction(&doc, read, name, Tol::witness()).expect("the cell walks")
                };
                assert_eq!(
                    walk(doc.through_sources(source.read).read, &name),
                    walk(n.out(n.copies[c]), &n.whole(i, name.clone())),
                    "copy {c}, placement {i}: {name}"
                );
            }
        }
    }
}

/// **Two picks that line up only at the values are reported**: the two
/// bolts of one copy, side by side, are united, and their walls across
/// `x` are one plane at `s = 0` alone, so no row between them is proven
/// one construction, and theirs are proven by nothing.
#[test]
fn a_union_of_two_picks_proves_no_wall_that_lines_up_at_the_values() {
    for verb in [Verb::Nothing, Verb::Split] {
        let n = nested("picks_united", 1.0);
        let mut doc = n.doc.clone();
        let mut members = Vec::new();
        for i in [0, 1] {
            let [pick, _] = n.picks(0, i);
            let (next, read) = over(doc, n.bolt, &pick, verb);
            doc = next;
            members.push(BodyRead::plain(read));
        }
        let members = Bodies::spelled(members);
        let (doc, union) = insert(doc, Node::Union { members });
        let walls = |doc: &ProfileDoc| -> Vec<Proof> {
            let ev = evaluate(doc, None, false);
            assert!(ev.usable(union).is_ok(), "{:?}", ev.node_error(union));
            crate::coincidence_door::proved_rows(doc, &ev)
                .into_iter()
                .filter(|(node, ..)| *node == union)
                .flat_map(|(_, rows, proofs)| rows.into_iter().zip(proofs))
                .filter(|(row, _)| row.relation == topo::Relation::SameOriented)
                .map(|(_, proof)| proof)
                .collect()
        };
        let here = walls(&doc);
        let one = |p: &&Proof| matches!(p, Proof::Structural(Rung::SameConstruction));
        assert_eq!(here.iter().filter(one).count(), 0, "{verb:?}: {here:?}");
        let unproven = |proofs: &[Proof]| {
            let left = |p: &&Proof| matches!(p, Proof::Unproven { .. });
            proofs.iter().filter(left).count()
        };
        let apart = walls(&moved(doc, [0.5, 0.0]));
        assert_eq!(
            unproven(&here) - unproven(&apart),
            here.len() - apart.len(),
            "{verb:?}: every row that the values made is unproven: {here:?}"
        );
        assert!(here.len() > apart.len(), "{verb:?}: the walls line up");
    }
}

/// `n` with a third assembly over `inner`'s two placements, which it
/// reads by names, and that assembly copied.
struct Named {
    n: Nested,
    /// The names.
    names: [VarId; 2],
    /// Four copies of the bolt, picked by the first name, the second, the
    /// first and the second.
    bolts: Vec<RecipeNodeId>,
}

fn named(label: &str) -> Named {
    let mut n = nested(label, 3.0);
    let mut doc = n.doc.clone();
    let names = [("one", n.twice[0]), ("two", n.twice[1])].map(|(name, body)| {
        let edit = DocEdit::DeclareVar {
            name: VarName::from_static(name),
            def: VarDecl::source(Operand::Node(body)),
        };
        doc = step(doc.clone(), edit).0;
        doc.var_named(name).expect("declared")
    });
    let members = Bodies::spelled(names.map(|var| BodyRead::plain(Operand::Var(var))).to_vec());
    let (doc, both) = insert(doc, Node::Assemble { members });
    let (mut doc, copy) = slid(doc, both, len(0.0), 0.0);
    let mut bolts = Vec::new();
    for var in [names[0], names[1], names[0], names[1]] {
        let pick = Operand::pick(Operand::Node(copy), vec![var, n.out(n.held)]);
        let (next, bolt) = insert(doc, stood(BodyRead::plain(pick)));
        doc = next;
        bolts.push(bolt);
    }
    n.doc = doc;
    Named { n, names, bolts }
}

fn redefined(var: VarId, body: RecipeNodeId) -> DocEdit<editor_core::ProfileProgram> {
    DocEdit::DefineVar {
        var: var.into(),
        def: VarDecl::source(Operand::Node(body)),
        fresh: Vec::new(),
    }
}

/// **A step a name defines is walked as far as the name reads**: a
/// placement, and a copy of a pick out of a further copy.
#[test]
fn a_step_that_a_name_defines_is_walked_as_far_as_it_reads() {
    for again in [false, true] {
        let at = named("picks_through_names");
        let mut doc = at.n.doc.clone();
        if again {
            for (var, held) in at.names.into_iter().zip(at.n.twice) {
                let whole = Operand::Node(at.n.copies[0]);
                let pick = Operand::pick(whole, vec![at.n.out(held)]);
                let (next, copy) = insert(doc, stood(BodyRead::plain(pick)));
                doc = step(next, redefined(var, copy)).0;
            }
        }
        for pair in pairs(&doc, &at.bolts) {
            let [i, j] = pair.of;
            let alike = i % 2 == j % 2;
            assert_eq!(pair.one, if alike { 6 } else { 0 }, "{again}: {i} and {j}");
            assert_eq!(pair.only_here > 0, !alike, "{again}: {i} and {j}");
        }
    }
}

/// **A path through anything but an assembly and a copy of one is
/// refused**, so the walk meets none: a name that a pick's path takes is
/// not redefined as a union of one body, nor as a cut, though the value of
/// either keeps its operand's pieces.
#[test]
fn a_name_a_pick_passes_is_not_redefined_as_what_is_no_copy() {
    let at = named("picks_through_no_copy");
    let held = at.n.twice[0];
    let members = Bodies::spelled(vec![held.into()]);
    let (doc, union) = insert(at.n.doc.clone(), Node::Union { members });
    let (doc, tool) = block(doc, 0.1, len(0.25));
    let (doc, tool) = slid(doc, tool, len(5.25), 0.0);
    let cut = Node::Subtract {
        from: held.into(),
        tool: tool.into(),
    };
    let (doc, cut) = insert(doc, cut);
    let ev = evaluate(&doc, None, true);
    for body in [union, cut] {
        assert!(ev.value(body).is_some(), "premise: {:?}", ev.stand(body));
        let refused = doc
            .apply(&redefined(at.names[0], body), Tol::witness())
            .expect_err("the pick's second step has no assembly to be read in");
        assert!(
            matches!(
                &refused,
                EditError::SourceReaderRefused { reader, .. }
                    if matches!(**reader, PersistError::Snapshot(SnapshotError::PickPath { at: Some(1), .. }))
            ),
            "{refused:?}"
        );
    }
}

/// **A path into an instance's part is left at the instance**: the part's
/// placements are in its own document. A host that minted the part's ids
/// spells such a path with a body of its own.
#[test]
fn a_pick_into_an_instances_part_is_left_at_the_instance() {
    let seat = |label: &str| {
        let doc = ProfileDoc::empty_derived(label, Tol::witness());
        let (doc, bolt) = block(doc, 0.5, len(1.0));
        let (doc, bolt) = insert(doc, stood(bolt));
        let (doc, plate) = block(doc, 0.5, len(0.25));
        let (doc, plate) = slid(doc, plate, len(3.0), 0.0);
        (doc, bolt, plate)
    };
    let (part, bolt, plate) = seat("a_pick_into_a_part");
    let (part, both) = assembled(part, [bolt, plate]);
    let product = DocEdit::SetProduct {
        product: Some(Operand::Node(both)),
    };
    let part = step(part, product).0;
    let (doc, own, _) = seat("a_pick_into_a_part_host");
    let inside = doc.output(own, 0).expect("the bolt's copy");
    assert_eq!(part.output(bolt, 0), Some(inside), "premise: one id");
    let mut store = fixture::resolver::PartStore::default();
    let part = store.insert(part, Tol::witness());
    let opts = fixture::resolver::with_resolver(store);
    let stand = editor_core::stand().bundle();
    let instance = Node::instantiate_part(part, Operand::Var(VarId::WORLD), stand);
    let (doc, instance) = insert(doc, instance);
    let (doc, copy) = insert(doc, stood(instance));
    let pick = Operand::pick(Operand::Node(copy), vec![inside]);
    let (doc, picked) = insert(doc, stood(BodyRead::plain(pick)));
    let ev = fixture::run(&doc, &opts);
    let Some(Node::Place { source, .. }) = doc.node(picked) else {
        panic!("a copy")
    };
    let read = doc.through_sources(source.read).read;
    for (name, _) in planes(&ev, picked) {
        assert_eq!(
            construction(&doc, read, &name, Tol::witness()),
            Err(Unwalked::InAPart(instance)),
            "{name}"
        );
    }
}
