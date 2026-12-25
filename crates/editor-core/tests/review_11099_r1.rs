//! Reviewer probes for PR 11099 (R1). Not for merge as they stand.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::result_large_err)]

use crate::coincidence_door::{at_rest_rows, proof, proof_words};
use crate::fixture::{self, ang, len};
use crate::flag_and_pivot_mates::{Cells, copy_of, empty, flag, pivot, plane};
use editor_core::pose::{PoseRole, RoleRead};
use editor_core::{
    Coord, EvalOptions, Formula, LoopProgram, MateSense, NamedCell, Node, Operand, ProfileDoc,
    ProfileProgram, RecipeNodeId, TargetAxis,
};

const UP: [f64; 3] = [0.0, 0.0, 1.0];
const DOWN: [f64; 3] = [0.0, 0.0, -1.0];
const ALONG: [f64; 3] = [1.0, 0.0, 0.0];

fn extruded(doc: ProfileDoc, l: LoopProgram<Formula>, h: f64) -> (ProfileDoc, RecipeNodeId) {
    let program = ProfileProgram { loops: vec![l], ids: Vec::new(), on: None };
    let (doc, profile) = fixture::insert(doc, Node::Profile(program));
    fixture::insert(
        doc,
        Node::Extrude { profile: profile.into(), distance: len(h), slide: editor_core::straight() },
    )
}

fn bx(doc: ProfileDoc, [x, y, z]: [f64; 3]) -> (ProfileDoc, RecipeNodeId) {
    let l = LoopProgram::Rectangle {
        centre: [len(x / 2.0), len(y / 2.0)],
        width: len(x),
        height: len(y),
    };
    extruded(doc, l, z)
}

/// Whether the two faces of `row` are one plane in `ev`.
fn coplanar(doc: &ProfileDoc, ev: &editor_core::Evaluation<f64>, cells: &[NamedCell]) -> Option<bool> {
    let mut f = cells.iter().map(|c| {
        let NamedCell::Entity { input, name } = c else { return None };
        let node = doc.operation_of(*input)?;
        editor_core::face_frame(ev, node, name).ok()
    });
    let (a, b) = (f.next()??, f.next()??);
    Some(a.axis.cross(b.axis).norm() < 1e-7 && (a.origin - b.origin).dot(b.axis).abs() < 1e-7)
}

fn at_rest(doc: &ProfileDoc) -> Vec<(editor_core::NamedCoincidence, String)> {
    let ev = fixture::run(doc, &EvalOptions::default());
    assert_eq!(crate::corpus::failures(&ev), Vec::<String>::new());
    at_rest_rows(doc, &ev)
        .iter()
        .map(|(n, r)| (r.clone(), proof_words(&proof(doc, *n, r))))
        .collect()
}

fn role(pose: &Operand, role: PoseRole) -> RoleRead<Operand> {
    RoleRead::through(pose.clone(), role)
}

/// `var` at `value`.
fn set(doc: ProfileDoc, var: editor_core::VarId, value: f64) -> ProfileDoc {
    let edit = editor_core::DocEdit::SetVarValue {
        var: var.into(),
        value: editor_core::FreeValue::Continuous(value),
    };
    fixture::step(doc, edit).0
}

/// Two plinths of one height with level tops, the second's front level
/// with the first's by the number `y` alone. A block straddles both, on
/// the first's flag. On each plinth one more block sits by the flag's
/// plane alone, and on the second one by its flag.
fn plinths(linked: bool) -> (ProfileDoc, RecipeNodeId) {
    let doc = empty("r1_plinths");
    let (doc, base) = bx(doc, [6.0, 4.0, 1.0]);
    let (doc, small) = bx(doc, [2.0, 0.5, 0.5]);
    let (doc, wide) = bx(doc, [3.0, 0.7, 0.5]);
    let cb = Cells::of(&doc, base);
    let top = cb.face([0.0, 0.0, 1.0], UP);
    let front = cb.edge([0.0, 0.0, 1.0], ALONG);
    let (doc, s) = copy_of(doc, base);
    let (doc, x) = copy_of(doc, base);
    let sf = flag(s, &top, &front);
    let xf = flag(x, &top, &front);
    let m = fixture::same(plane(base, &top), role(&sf, PoseRole::Plane));
    let slides = [(Coord::slide(TargetAxis::X), len(6.0)), (Coord::slide(TargetAxis::Y), len(0.0))];
    let (doc, _) = fixture::mated(doc, x, m, &slides);
    let on = |body, doc: &ProfileDoc| {
        let c = Cells::of(doc, body);
        (c.face([0.0; 3], DOWN), c.edge([0.0; 3], ALONG))
    };
    let (wb, we) = on(wide, &doc);
    let (sb, se) = on(small, &doc);
    let by_flag = |doc: ProfileDoc, body, (b, e): (&_, &_), to: &Operand, at: f64| {
        let (doc, c) = copy_of(doc, body);
        let m = fixture::mate(flag(body, b, e), fixture::flip(to.clone()));
        (fixture::mated(doc, c, m, &[(Coord::Slide(None), len(at))]).0, c)
    };
    // The flag's slide runs its own way, so the far block is asked where it lands.
    let (mut doc, _) = by_flag(doc, wide, (&wb, &we), &sf, 4.5);
    // Against the end of the wide block, on the second plinth's own flag.
    doc = by_flag(doc, small, (&sb, &se), &xf, 7.5).0;
    if linked {
        let (d, c) = copy_of(doc, small);
        let m = fixture::opposed(plane(small, &sb), role(&xf, PoseRole::Plane));
        doc = fixture::mated(d, c, m, &[(Coord::slide(TargetAxis::X), len(9.0)), (Coord::slide(TargetAxis::Y), len(2.0))]).0;
    }
    (doc, x)
}

/// RED at the frozen head: with the flags' planes mated too, the two blocks'
/// fronts are proven one, and `y` moves them apart.
#[test]
fn a_flags_plane_mated_alone_does_not_make_the_flags_one() {
    let mut wrong = 0;
    for linked in [false, true] {
        let (at, x) = plinths(linked);
        // The one number that lays the two fronts level, moved.
        let y = fixture::value_bump(&at, x, Coord::slide(TargetAxis::Y), 0.25);
        let off = fixture::step(at.clone(), y).0;
        let ev = fixture::run(&off, &EvalOptions::default());
        assert_eq!(crate::corpus::failures(&ev), Vec::<String>::new());
        for (row, said) in at_rest(&at) {
            let still = coplanar(&off, &ev, &row.cells);
            eprintln!("linked={linked} {:?} {said} still one once y moves: {still:?}", row.relation);
            wrong += usize::from(still == Some(false) && !said.starts_with("unproven"));
        }
    }
    assert_eq!(wrong, 0, "faces proven one that a number lays level");
}

/// RED at the frozen head: the door panics (`Stated::union`'s
/// `unreachable!`). A plate and a pin on it by opposed pivots; and four small parts, each on
/// the axis or on the point of one of the two pivots.
#[test]
fn r1_a_pivots_roles_read_alone_state_no_two_senses() {
    let doc = empty("r1_pivots");
    let disc = |r: f64| LoopProgram::Circle { centre: [len(0.0), len(0.0)], radius: len(r) };
    let (doc, rod) = extruded(doc, disc(0.5), 1.0);
    let c = Cells::of(&doc, rod);
    let (lo, hi) = (c.edge([0.0; 3], UP), c.edge([0.0, 0.0, 1.0], UP));
    let (doc, s) = copy_of(doc, rod);
    let (doc, x) = copy_of(doc, rod);
    let q = pivot(s, &hi);
    let mut m = fixture::sensed(pivot(rod, &hi), q.clone(), MateSense::Opposed);
    let over = editor_core::Orientation::new(editor_core::SignedAxis::PlusX, editor_core::SignedAxis::MinusZ).unwrap();
    m.sensed.as_mut().unwrap().orient = over;
    let (mut doc, _) = fixture::mated(doc, x, m, &[(Coord::SPIN, ang(0.0))]);
    let p = pivot(x, &hi);
    for (to, z) in [(&q, 20.0), (&p, 30.0)] {
        let (d, a) = copy_of(doc, rod);
        let mut m = fixture::same(fixture::axis(crate::flag_and_pivot_mates::cell(rod, &hi)), role(to, PoseRole::Axis));
        if z == 30.0 {
            m.sensed.as_mut().unwrap().orient = over;
        }
        let (d, _) = fixture::mated(d, a, m, &[(Coord::Slide(None), len(z)), (Coord::SPIN, ang(0.0))]);
        let (d, b) = copy_of(d, rod);
        let m = editor_core::Mate {
            on: fixture::point_of(crate::flag_and_pivot_mates::cell(rod, &lo)).into(),
            to: role(to, PoseRole::Point),
            sensed: None,
        };
        doc = fixture::mated(d, b, m, &[]).0;
    }
    for (row, said) in at_rest(&doc) {
        eprintln!("{:?} {said}", row.relation);
    }
}

// ---- claim 6: random documents, every proven pair asked again elsewhere ----

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn of(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// Every number of a document, moved by its own amount where `jitter` is
/// set: a typed number is a variable. The names chosen at the nominal are
/// kept on `tape` and read back, in order, by the moved builds.
struct Build {
    pick: Rng,
}

impl Build {
    fn l(&mut self, x: f64) -> Formula {
        len(x)
    }
    fn a(&mut self, x: f64) -> Formula {
        ang(x)
    }
    fn name(&mut self, find: impl FnOnce(&mut Rng) -> editor_core::StableName) -> editor_core::StableName {
        find(&mut self.pick)
    }
}

struct Vars {
    len: Formula,
    lean: Formula,
}

fn body(doc: ProfileDoc, b: &mut Build, v: &Vars) -> (ProfileDoc, RecipeNodeId) {
    let kind = b.pick.of(4);
    let deep = if b.pick.of(2) == 0 { v.len.clone() } else { b.l(1.0) };
    let to = |x, y| editor_core::ProgramStep::LineTo(editor_core::ProgramTarget::Point([x, y]));
    let prog = match kind {
        0 | 1 => {
            let w = if b.pick.of(2) == 0 { v.len.clone() } else { b.l(1.0) };
            let h = if b.pick.of(2) == 0 { v.len.clone() } else { b.l(1.0) };
            let (cx, cy) = (b.l(0.5), b.l(0.5));
            LoopProgram::Rectangle { centre: [cx, cy], width: w, height: h }
        }
        2 => {
            let mut c = || b.l(0.0);
            let (p0, p1, p2) = ([c(), c()], [c(), c()], [c(), c()]);
            let one = |f: &Formula| Formula::add(f.clone(), len(1.0)).unwrap();
            LoopProgram::Chain(vec![
                editor_core::ProgramStep::At([p0[0].clone(), p0[1].clone()]),
                to(one(&p1[0]), p1[1].clone()),
                to(one(&p2[0]), one(&p2[1])),
                to(p1[0].clone(), one(&p0[1])),
                editor_core::ProgramStep::LineTo(editor_core::ProgramTarget::Start),
            ])
        }
        _ => {
            let half = Formula::turn_over(2).unwrap();
            let corner = match b.pick.of(4) {
                0 => Formula::turn_over(4).unwrap(),
                1 => b.a(std::f64::consts::FRAC_PI_2),
                2 => v.lean.clone(),
                _ => Formula::sub(half, v.lean.clone()).unwrap(),
            };
            let far = b.l(1.0);
            let up = b.l(1.0);
            let (x, y) = (b.l(-0.2), b.l(1.0));
            LoopProgram::Chain(vec![
                editor_core::ProgramStep::At([len(0.0), len(0.0)]),
                editor_core::ProgramStep::Angle(Formula::zero(editor_core::Dimension::Angle)),
                editor_core::ProgramStep::Line(far),
                editor_core::ProgramStep::Turn(corner),
                editor_core::ProgramStep::Line(up),
                to(x, y),
                editor_core::ProgramStep::LineTo(editor_core::ProgramTarget::Start),
            ])
        }
    };
    let program = ProfileProgram { loops: vec![prog], ids: Vec::new(), on: None };
    let (doc, profile) = fixture::insert(doc, Node::Profile(program));
    fixture::insert(
        doc,
        Node::Extrude { profile: profile.into(), distance: deep, slide: editor_core::straight() },
    )
}

/// `raw` altered: mirrored in one of its faces, a wall drafted by a typed
/// angle that may be nothing today, an edge chamfered, or gathered with a
/// slid copy of itself.
fn altered(doc: ProfileDoc, b: &mut Build, raw: RecipeNodeId) -> (ProfileDoc, RecipeNodeId) {
    let ev = fixture::run(&doc, &EvalOptions::default());
    let faces = editor_core::all_faces(&ev, raw);
    let frame = |n: &editor_core::StableName| editor_core::face_frame(&ev, raw, n).unwrap();
    let face = b.name(|r| faces[r.of(faces.len())].clone());
    match b.pick.of(7) {
        0 => fixture::insert(doc, Node::Mirror { body: Operand::output(raw, 0).into(), plane: plane(raw, &face).into() }),
        1 | 2 => {
            let walls: Vec<_> = faces.iter().filter(|n| frame(n).axis.dot(frame(&face).axis).abs() < 1e-9).cloned().collect();
            let wall = walls[b.pick.of(walls.len())].clone();
            let at = plane(raw, &face);
            let pull = role(&at, PoseRole::Normal);
            let angle = if b.pick.of(2) == 0 { 0.0 } else { 0.05 };
            fixture::insert(doc, Node::draft(Operand::output(raw, 0), vec![wall], at, pull, ang(angle)))
        }
        3 => {
            let e = editor_core::all_edges(&ev, raw);
            let edge = e[b.pick.of(e.len())].clone();
            fixture::insert(doc, Node::chamfer(Operand::output(raw, 0), len(0.1), vec![edge]))
        }
        4 => {
            let (doc, other) = fixture::copy_of(doc, raw, vec![(Coord::slide(TargetAxis::X), len(3.0))]);
            let members = editor_core::Bodies::spelled(vec![Operand::output(raw, 0).into(), Operand::output(other, 0).into()]);
            fixture::insert(doc, Node::Assemble { members })
        }
        _ => (doc, raw),
    }
}

/// A flag of `read`'s cells: a face with an edge of it, or two faces that
/// share an edge, either turned over inside the cut or not.
fn a_flag(doc: &ProfileDoc, b: &mut Build, read: RecipeNodeId) -> Operand {
    let ev = Some(fixture::run(doc, &EvalOptions::default()));
    let frame = |n: &editor_core::StableName| editor_core::face_frame(ev.as_ref().unwrap(), read, n).unwrap();
    let face = b.name(|r| {
        let f = editor_core::all_faces(ev.as_ref().unwrap(), read);
        f[r.of(f.len())].clone()
    });
    if b.pick.of(2) == 0 {
        let edge = b.name(|r| {
            let f = frame(&face);
            let e: Vec<_> = editor_core::all_edges(ev.as_ref().unwrap(), read)
                .into_iter()
                .filter(|n| {
                    let e = editor_core::edge_frame(ev.as_ref().unwrap(), read, n).unwrap();
                    e.axis.dot(f.axis).abs() < 1e-9 && (e.origin - f.origin).dot(f.axis).abs() < 1e-9
                })
                .collect();
            e[r.of(e.len())].clone()
        });
        flag(read, &face, &edge)
    } else {
        let by = b.name(|r| {
            let f = frame(&face);
            let o: Vec<_> = editor_core::all_faces(ev.as_ref().unwrap(), read)
                .into_iter()
                .filter(|n| frame(n).axis.cross(f.axis).norm() > 0.1)
                .collect();
            o[r.of(o.len())].clone()
        });
        let mut sides = [plane(read, &face), plane(read, &by)];
        for s in &mut sides {
            if b.pick.of(3) == 0 {
                *s = fixture::flip(s.clone());
            }
        }
        let [p, q] = sides;
        crate::flag_and_pivot_mates::cut(p, q)
    }
}

/// `doc` with every number it holds moved by its own amount.
fn moved(mut doc: ProfileDoc, seed: u64, by: f64) -> ProfileDoc {
    let mut r = Rng(seed);
    let free: Vec<_> = (doc.vars().iter())
        .filter_map(|(id, v)| match v.free() {
            Some(editor_core::FreeVar::Continuous { value, .. }) => Some((*id, *value)),
            _ => None,
        })
        .collect();
    for (id, value) in free {
        doc = set(doc, id, value + (r.unit() - 0.5) * by);
    }
    doc
}

fn random(seed: u64, roles: bool) -> (ProfileDoc, Vec<RecipeNodeId>) {
    let mut b = Build { pick: Rng(seed) };
    let doc = empty("r1_random");
    let (doc, len_) = crate::flag_and_pivot_mates::named(doc, "size", editor_core::Dimension::Length, 1.0);
    let right = std::f64::consts::FRAC_PI_2;
    let nominal = if b.pick.of(2) == 0 { right } else { 1.4 };
    let (mut doc, lean) = crate::flag_and_pivot_mates::named(doc, "lean", editor_core::Dimension::Angle, nominal);
    let v = Vars { len: len_, lean };
    let mut bodies = Vec::new();
    for _ in 0..1 + b.pick.of(3) {
        let (d, x) = body(doc, &mut b, &v);
        let (d, x) = if std::env::var("R1_OPS").is_ok() { altered(d, &mut b, x) } else { (d, x) };
        doc = d;
        bodies.push(x);
    }
    let (d, stood) = copy_of(doc, bodies[0]);
    let turn = [b.a(0.2), b.a(0.4)];
    let [t0, t1] = turn;
    let values = editor_core::Placed::unmated(vec![
        (Coord::spin(TargetAxis::X), t0),
        (Coord::spin(TargetAxis::Z), t1),
    ]);
    doc = fixture::write_bundle(d, stood, values.bundle()).0;
    let mut copies = vec![stood];
    for _ in 0..2 + b.pick.of(3) {
        let to = copies[b.pick.of(copies.len())];
        // A body, or a copy that already stands, copied again.
        let nested = b.pick.of(4) == 0;
        let of = if nested { copies[b.pick.of(copies.len())] } else { bodies[b.pick.of(bodies.len())] };
        let on = a_flag(&doc, &mut b, of);
        let onto = a_flag(&doc, &mut b, to);
        let (d, copy) = copy_of(doc, of);
        doc = d;
        let by = if b.pick.of(2) == 0 { b.l(0.0) } else { b.l(0.5) };
        let turned = b.pick.of(3);
        let plain = roles && b.pick.of(3) == 0;
        let mate = if plain {
            fixture::sensed(role(&on, PoseRole::Plane), role(&onto, PoseRole::Plane), if turned == 0 { MateSense::Same } else { MateSense::Opposed })
        } else {
            let (on, onto) = match turned {
                0 => (on, onto),
                1 => (fixture::flip(on), onto),
                _ => (on, fixture::flip(onto)),
            };
            fixture::mate(on, onto)
        };
        let slides = if plain { vec![(Coord::slide(TargetAxis::X), by)] } else { vec![(Coord::Slide(None), by)] };
        doc = fixture::mated(doc, copy, mate, &slides).0;
        copies.push(copy);
    }
    (doc, copies)
}

type Pairs = Vec<(editor_core::NamedCoincidence, RecipeNodeId)>;

fn pairs(doc: &ProfileDoc, copies: &[RecipeNodeId]) -> Pairs {
    let ev = fixture::run(doc, &EvalOptions::default());
    let mut out = Vec::new();
    for (i, &a) in copies.iter().enumerate() {
        for &c in &copies[i + 1..] {
            let flat = |at, f: &editor_core::StableName| editor_core::face_carrier_kind(&ev, at, f) == Ok(geom::SurfaceKind::Plane);
            for fa in editor_core::all_faces(&ev, a).into_iter().filter(|f| flat(a, f)) {
                for fb in editor_core::all_faces(&ev, c).into_iter().filter(|f| flat(c, f)) {
                    let (Ok(x), Ok(y)) = (editor_core::face_frame(&ev, a, &fa), editor_core::face_frame(&ev, c, &fb)) else { continue };
                    let (n, m) = (x.axis * x.sense.signed(1.0), y.axis * y.sense.signed(1.0));
                    if n.cross(m).norm() > 1e-9 || (x.origin - y.origin).dot(m).abs() > 1e-9 {
                        continue;
                    }
                    let cell = |p, name: &editor_core::StableName| NamedCell::Entity { input: doc.output(p, 0).unwrap(), name: name.clone() };
                    out.push((
                        editor_core::NamedCoincidence {
                            cells: vec![cell(a, &fa), cell(c, &fb)],
                            relation: if n.dot(m) > 0.0 { topo::Relation::SameOriented } else { topo::Relation::SameOpposite },
                            site: topo::DecisionSite::CensusAtRest,
                            margin: geom_core::MarginDiag::value(0.0),
                            discharge: topo::Discharge::of(geom_core::MarginDiag::value(0.0)),
                            origin: editor_core::coincide::RowOrigin::Node,
                        },
                        a,
                    ));
                }
            }
        }
    }
    out
}

/// Seeds `R1_FROM..R1_TO`, with plane mates between flags' planes among them
/// where `R1_ROLES` is set. Prints a line per seed and one per false proof.
#[test]
#[ignore = "a reviewer's sweep"]
fn r1_every_proof_holds_elsewhere() {
    let var = |n: &str, d: u64| std::env::var(n).ok().and_then(|s| s.parse().ok()).unwrap_or(d);
    let roles = var("R1_ROLES", 0) == 1;
    let [mut docs, mut asked, mut proven, mut by_flag, mut wrong, mut checks, mut missed, mut skipped, mut panics] = [0u64; 9];
    for seed in var("R1_FROM", 0)..var("R1_TO", 20) {
        let built = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let (doc, copies) = random(seed, roles);
            let mut rows = pairs(&doc, &copies);
            // The search for an edit is what an unproven row costs.
            let mut r = Rng(seed ^ 0xABCD);
            while rows.len() > var("R1_ROWS", 6) as usize {
                rows.remove(r.of(rows.len()));
            }
            (doc, copies, rows)
        }));
        let Ok((doc, _, rows)) = built else { skipped += 1; continue };
        docs += 1;
        let said = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut said = Vec::new();
            for run in rows.chunk_by(|a, b| a.1 == b.1) {
                let of: Vec<_> = run.iter().map(|(r, _)| r.clone()).collect();
                said.extend(crate::coincidence_door::proofs(&doc, run[0].1, &of).iter().map(proof_words));
            }
            said
        }));
        let Ok(said) = said else { panics += 1; eprintln!("PANIC in the door, seed {seed}"); continue };
        let mut others = Vec::new();
        for (k, by) in [(1u64, 0.04), (2, 0.04), (3, 0.3)] {
            let other = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let d = moved(doc.clone(), seed * 31 + k, by);
                let ev = fixture::run(&d, &EvalOptions::default());
                (d, ev)
            }));
            if let Ok(o) = other { others.push(o) }
        }
        for ((row, _), said) in rows.iter().zip(&said) {
            asked += 1;
            let stands: Vec<_> = others.iter().filter_map(|(d, ev)| coplanar(d, ev, &row.cells)).collect();
            checks += stands.len() as u64;
            let holds = !stands.is_empty() && stands.iter().all(|s| *s);
            if !said.starts_with("unproven") {
                proven += 1;
                by_flag += u64::from(said == "MarginIdentity");
                if stands.contains(&false) {
                    wrong += 1;
                    eprintln!("FALSE seed {seed} {:?} {said} {stands:?}\n   {:?}", row.relation, row.cells);
                }
            } else if holds {
                missed += 1;
            }
        }
    }
    println!("roles={roles} docs {docs} skipped {skipped} rows {asked} proven {proven} margin-identity {by_flag} FALSE {wrong} door-panics {panics} checks {checks} unproven-but-held {missed}");
}

/// Claim 9: every corpus document's rows, a node's and an at-rest one's, a
/// line each with what the door makes of it, for a diff against the base.
#[test]
#[ignore = "a reviewer's dump"]
fn r1_dump_the_corpus() {
    let var = |n: &str, d: usize| std::env::var(n).ok().and_then(|s| s.parse().ok()).unwrap_or(d);
    let (part, of) = (var("R1_PART", 0), var("R1_OF", 1));
    for (i, cd) in crate::corpus::documents().into_iter().enumerate() {
        if i % of != part {
            continue;
        }
        let ev = fixture::run(&cd.doc, &EvalOptions::default());
        for (node, rows, proofs) in crate::coincidence_door::proved_rows(&cd.doc, &ev) {
            for (r, p) in rows.iter().zip(&proofs) {
                println!("ROW {} {node:?} {:?} {:?} {:?} {}", cd.name, r.site, r.relation, r.cells, proof_words(p));
            }
        }
        for (node, r) in at_rest_rows(&cd.doc, &ev) {
            println!("REST {} {node:?} {:?} {:?} {}", cd.name, r.relation, r.cells, proof_words(&proof(&cd.doc, node, &r)));
        }
        println!("FINDINGS {} {}", cd.name, crate::coincidence_door::unproven(&cd.doc, &ev).len());
    }
}

/// Claim 11: the flat seat's own question, whether the two faces share an
/// area, asked of a square plate and of one with a rounded far corner.
#[test]
fn r1_where_a_rounded_corner_loses_the_seat() {
    let doc = empty("r1_rounded");
    let (doc, raw) = bx(doc, [4.0, 3.0, 1.0]);
    let (doc, foot) = bx(doc, [2.0, 1.5, 0.5]);
    let corner = Cells::of(&doc, raw).edge([4.0, 3.0, 0.0], UP);
    let (doc, round) = fixture::insert(doc, Node::fillet(Operand::output(raw, 0), len(0.25), vec![corner]));
    let ev = fixture::run(&doc, &EvalOptions::default());
    let at = |node| {
        let Some(editor_core::ValuePayload::Body(b)) = ev.value(node).map(|v| &v.payload) else { panic!("a body") };
        let body = fixture::in_space(b);
        let face = body
            .faces()
            .map(|(k, _)| k)
            .find(|&k| matches!(topo::face_normal::face_carrier_desc(&body, k), Some(geom_brep::CarrierDesc::Plane(p)) if p.normal.z < -0.9))
            .expect("a bottom");
        (body, face)
    };
    let (b, fb) = at(foot);
    let band = geom_core::Band::linear(geom_core::Tol::witness()).unwrap();
    for (what, node) in [("square", raw), ("rounded", round)] {
        let (a, fa) = at(node);
        eprintln!("{what}: {:?} / {:?}",
            topo::glued_pair_overlap(&a, fa, &b, fb, topo::CarrierPremise::Decided, band),
            topo::glued_pair_overlap(&b, fb, &a, fa, topo::CarrierPremise::Decided, band));
    }
}

// ---- claims 4 and 6 for pivots: chains of pivots, axes, points and flags' planes ----

type Desc = geom_brep::CarrierDesc<f64>;

/// The carrier of `name` on `node`'s body where it stands.
fn desc(ev: &editor_core::Evaluation<f64>, body: &topo::Body<f64>, node: RecipeNodeId, name: &editor_core::StableName) -> Option<Desc> {
    let (var, _) = ev.body_read_of(node, 0)?;
    let editor_core::names::Entry::Unique(r) = ev.table(var)?.lookup(name)? else { return None };
    let editor_core::names::EntityKey::Face(f) = r.key else { return None };
    topo::face_normal::face_carrier_desc(body, f)
}

fn placed(ev: &editor_core::Evaluation<f64>, node: RecipeNodeId) -> Option<topo::Body<f64>> {
    match ev.value(node).map(|v| &v.payload) {
        Some(editor_core::ValuePayload::Body(b)) => Some(fixture::in_space(b)),
        _ => None,
    }
}

/// How two faces lie on one carrier, within a tight eps: `None` for apart.
fn lie(a: &Desc, b: &Desc) -> Option<topo::Relation> {
    let of = |same| if same { topo::Relation::SameOriented } else { topo::Relation::SameOpposite };
    let e = 1e-8;
    match (a, b) {
        (Desc::Plane(a), Desc::Plane(b)) => {
            let one = a.normal.cross(b.normal).norm() < e && (a.origin - b.origin).dot(b.normal).abs() < e;
            one.then(|| of(a.normal.dot(b.normal) > 0.0))
        }
        (Desc::Cylinder { origin: oa, axis: da, radius: ra, outward: sa, .. }, Desc::Cylinder { origin: ob, axis: db, radius: rb, outward: sb, .. }) => {
            let one = da.get().cross(db.get()).norm() < e && (*oa - *ob).cross(db.get()).norm() < e && (ra - rb).abs() < e;
            one.then(|| of(sa == sb))
        }
        _ => None,
    }
}

fn pivots(seed: u64, roles: usize) -> Option<(ProfileDoc, Vec<RecipeNodeId>)> {
    let mut r = Rng(seed ^ 0x5151);
    let doc = empty("r1_pivots_random");
    let (doc, rad) = crate::flag_and_pivot_mates::named(doc, "r", editor_core::Dimension::Length, 0.5);
    let (mut doc, tall) = crate::flag_and_pivot_mates::named(doc, "h", editor_core::Dimension::Length, 1.0);
    let mut bodies = Vec::new();
    for _ in 0..1 + r.of(2) {
        let radius = |r: &mut Rng| if r.of(3) > 0 { rad.clone() } else { len(0.5) };
        let h = if r.of(2) == 0 { tall.clone() } else { len(1.0) };
        let disc = |centre: [f64; 2], radius| LoopProgram::Circle { centre: [len(centre[0]), len(centre[1])], radius };
        let loops = match r.of(3) {
            0 => vec![disc([0.0, 0.0], radius(&mut r))],
            1 => vec![
                LoopProgram::Rectangle { centre: [len(2.0), len(1.5)], width: len(4.0), height: len(3.0) },
                disc([2.0, 1.5], radius(&mut r)),
            ],
            // A washer: two centres typed alike.
            _ => vec![disc([0.0, 0.0], len(1.0)), disc([0.0, 0.0], radius(&mut r))],
        };
        let program = ProfileProgram { loops, ids: Vec::new(), on: None };
        let (d, profile) = fixture::insert(doc, Node::Profile(program));
        let (d, b) = fixture::insert(d, Node::Extrude { profile: profile.into(), distance: h, slide: editor_core::straight() });
        doc = d;
        bodies.push(b);
    }
    let (d, stood) = copy_of(doc, bodies[0]);
    let values = editor_core::Placed::unmated(vec![(Coord::spin(TargetAxis::X), ang(0.2)), (Coord::spin(TargetAxis::Z), ang(0.4))]);
    doc = fixture::write_bundle(d, stood, values.bundle()).0;
    let mut copies = vec![stood];
    let rim = |doc: &ProfileDoc, r: &mut Rng, read: RecipeNodeId| {
        let ev = fixture::run(doc, &EvalOptions::default());
        let e: Vec<_> = editor_core::all_edges(&ev, read)
            .into_iter()
            .filter(|n| editor_core::edge_carrier_kind(&ev, read, n) == Ok(geom::CurveKind::Circle))
            .collect();
        pivot(read, &e[r.of(e.len())])
    };
    for _ in 0..3 + r.of(4) {
        let to = copies[r.of(copies.len().min(3))];
        let nested = r.of(5) == 0;
        let of = if nested { copies[r.of(copies.len())] } else { bodies[r.of(bodies.len())] };
        let (on, onto) = (rim(&doc, &mut r, of), rim(&doc, &mut r, to));
        let (d, copy) = copy_of(doc, of);
        let kind = if roles > 0 { r.of(4) } else { 0 };
        let sense = if r.of(2) == 0 { MateSense::Same } else { MateSense::Opposed };
        let spin = (Coord::SPIN, ang(if r.of(2) == 0 { 0.0 } else { 0.3 }));
        let (on, onto): (RoleRead<Operand>, RoleRead<Operand>) = match kind {
            1 => (role(&on, PoseRole::Axis), role(&onto, PoseRole::Axis)),
            2 => (role(&on, PoseRole::Point), role(&onto, PoseRole::Point)),
            _ => (on.into(), onto.into()),
        };
        let mut done = None;
        for z in [editor_core::SignedAxis::PlusZ, editor_core::SignedAxis::MinusZ] {
            let mate = if kind == 2 {
                editor_core::Mate { on: on.clone(), to: onto.clone(), sensed: None }
            } else {
                let mut m = fixture::sensed(on.clone(), onto.clone(), sense);
                m.sensed.as_mut().unwrap().orient = editor_core::Orientation::new(editor_core::SignedAxis::PlusX, z).unwrap();
                m
            };
            let values = match kind {
                1 => vec![(Coord::Slide(None), len(0.0)), spin.clone()],
                2 => vec![],
                _ => vec![spin.clone()],
            };
            let next = fixture::mated(d.clone(), copy, mate, &values).0;
            let ev = fixture::run(&next, &EvalOptions::default());
            if crate::corpus::failures(&ev).is_empty() {
                done = Some(next);
                break;
            }
        }
        doc = done?;
        copies.push(copy);
    }
    Some((doc, copies))
}

#[test]
#[ignore = "a reviewer's sweep"]
fn r1_every_pivots_proof_holds_elsewhere() {
    let var = |n: &str, d: u64| std::env::var(n).ok().and_then(|s| s.parse().ok()).unwrap_or(d);
    let roles = var("R1_ROLES", 0) as usize;
    let [mut docs, mut asked, mut proven, mut wrong, mut panics, mut checks, mut skipped] = [0u64; 7];
    for seed in var("R1_FROM", 0)..var("R1_TO", 20) {
        let Ok(Some((doc, copies))) = std::panic::catch_unwind(|| pivots(seed, roles)) else { skipped += 1; continue };
        docs += 1;
        let look = |doc: &ProfileDoc| -> Vec<(RecipeNodeId, editor_core::StableName, Desc)> {
            let ev = fixture::run(doc, &EvalOptions::default());
            copies.iter().flat_map(|&c| {
                let body = placed(&ev, c);
                let ev = &ev;
                editor_core::all_faces(ev, c).into_iter().filter_map(move |f| Some((c, f.clone(), desc(ev, body.as_ref()?, c, &f)?)))
            }).collect()
        };
        let here = look(&doc);
        let there: Vec<_> = [(1u64, 0.04), (2, 0.04), (3, 0.2)].into_iter()
            .map(|(k, by)| look(&moved(doc.clone(), seed * 31 + k, by))).collect();
        let mut rows = Vec::new();
        for (i, a) in here.iter().enumerate() {
            for b in here[i + 1..].iter().filter(|b| b.0 != a.0) {
                let Some(relation) = lie(&a.2, &b.2) else { continue };
                let cell = |c: &(RecipeNodeId, editor_core::StableName, Desc)| NamedCell::Entity { input: doc.output(c.0, 0).unwrap(), name: c.1.clone() };
                rows.push((a, b, editor_core::NamedCoincidence {
                    cells: vec![cell(a), cell(b)],
                    relation,
                    site: topo::DecisionSite::CensusAtRest,
                    margin: geom_core::MarginDiag::value(0.0),
                    discharge: topo::Discharge::of(geom_core::MarginDiag::value(0.0)),
                    origin: editor_core::coincide::RowOrigin::Node,
                }));
            }
        }
        let mut r = Rng(seed ^ 0xABCD);
        while rows.len() > var("R1_ROWS", 10) as usize {
            rows.remove(r.of(rows.len()));
        }
        for (a, b, row) in rows {
            let said = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| proof_words(&proof(&doc, a.0, &row))));
            let Ok(said) = said else { panics += 1; eprintln!("PANIC seed {seed}"); break };
            asked += 1;
            if said.starts_with("unproven") { continue }
            proven += 1;
            for t in &there {
                let find = |c: &(RecipeNodeId, editor_core::StableName, Desc)| t.iter().find(|x| x.0 == c.0 && x.1 == c.1).map(|x| x.2);
                let (Some(x), Some(y)) = (find(a), find(b)) else { continue };
                checks += 1;
                if lie(&x, &y) != Some(row.relation) {
                    wrong += 1;
                    eprintln!("FALSE seed {seed} {:?} {said} {:?}", row.relation, row.cells);
                    break;
                }
            }
        }
    }
    println!("PIVOTS roles={roles} docs {docs} skipped {skipped} rows {asked} proven {proven} FALSE {wrong} door-panics {panics} checks {checks}");
}

/// Each pair of coplanar faces two copies hold, asked of the door: how many
/// it proves and how many it leaves.
fn asked(doc: &ProfileDoc, copies: &[RecipeNodeId]) -> [usize; 2] {
    let mut n = [0; 2];
    for (row, at) in pairs(doc, copies) {
        n[usize::from(proof_words(&proof(doc, at, &row)).starts_with("unproven"))] += 1;
    }
    n
}

/// **A pin as long as its plate is thick, mated at the lower rims, is level
/// at the top by two numbers**: a pivot states the face at its own point.
#[test]
fn r1_a_face_off_the_pivots_point_is_level_by_its_number_alone() {
    let (doc, rod) = crate::flag_and_pivot_mates::rod(empty("r1_height"), 0.5, 1.0);
    let disc = |r| LoopProgram::Circle { centre: [len(0.0), len(0.0)], radius: len(r) };
    let program = ProfileProgram { loops: vec![disc(2.0), disc(0.75)], ids: Vec::new(), on: None };
    let (doc, profile) = fixture::insert(doc, Node::Profile(program));
    let (doc, plate) = fixture::insert(doc, Node::Extrude { profile: profile.into(), distance: len(1.0), slide: editor_core::straight() });
    let (doc, s) = copy_of(doc, plate);
    let (doc, x) = copy_of(doc, rod);
    let rim = |doc: &ProfileDoc, body| {
        let ev = fixture::run(doc, &EvalOptions::default());
        editor_core::all_edges(&ev, body).into_iter().find(|n| {
            let e = editor_core::edge_frame(&ev, body, n).unwrap();
            e.origin.z.abs() < 1e-9 && matches!(editor_core::edge_carrier_kind(&ev, body, n), Ok(geom::CurveKind::Circle))
        }).unwrap()
    };
    let m = fixture::same(pivot(rod, &rim(&doc, rod)), pivot(s, &rim(&doc, plate)));
    let (doc, _) = fixture::mated(doc, x, m, &[(Coord::SPIN, ang(0.2))]);
    assert_eq!(asked(&doc, &[s, x]), [1, 1], "the lower faces by the mate, the upper by numbers");
}

/// **One block's one flag, mated in two copies to two bases, makes the
/// bases' flags no one**: the bases are level by a number.
#[test]
fn r1_one_flag_in_two_copies_is_two_flags() {
    let (doc, base) = bx(empty("r1_two_bases"), [6.0, 4.0, 1.0]);
    let (doc, foot) = bx(doc, [2.0, 1.5, 0.5]);
    let cb = Cells::of(&doc, base);
    let (top, front) = (cb.face([0.0, 0.0, 1.0], UP), cb.edge([0.0, 0.0, 1.0], ALONG));
    let cf = Cells::of(&doc, foot);
    let on = flag(foot, &cf.face([0.0; 3], DOWN), &cf.edge([0.0; 3], ALONG));
    let (doc, s) = copy_of(doc, base);
    let (doc, t) = copy_of(doc, base);
    let slides = editor_core::Placed::unmated(vec![(Coord::slide(TargetAxis::X), len(7.0)), (Coord::slide(TargetAxis::Y), len(0.0)), (Coord::slide(TargetAxis::Z), len(0.0))]);
    let (mut doc, _) = fixture::write_bundle(doc, t, slides.bundle());
    let mut feet = Vec::new();
    for to in [s, t] {
        let (d, c) = copy_of(doc, foot);
        let m = fixture::mate(on.clone(), fixture::flip(flag(to, &top, &front)));
        doc = fixture::mated(d, c, m, &[(Coord::Slide(None), len(1.0))]).0;
        feet.push(c);
    }
    let [proven, _] = asked(&doc, &feet);
    assert_eq!(proven, 0, "the two feet stand on two bases that a number lays level");
}

/// Claim 11, as a person meets it: every finding of the default checks.
#[test]
fn r1_the_findings_of_a_seat_on_a_rounded_plate() {
    for (rounded, holed) in [(false, false), (true, false), (false, true)] {
        let (doc, mut base) = bx(empty("r1_round_seat"), [4.0, 3.0, 1.0]);
        let doc = if holed {
            let rect = LoopProgram::Rectangle { centre: [len(2.0), len(1.5)], width: len(4.0), height: len(3.0) };
            let hole = LoopProgram::Circle { centre: [len(3.5), len(2.5)], radius: len(0.2) };
            let program = ProfileProgram { loops: vec![rect, hole], ids: Vec::new(), on: None };
            let (doc, profile) = fixture::insert(doc, Node::Profile(program));
            let (doc, plate) = fixture::insert(doc, Node::Extrude { profile: profile.into(), distance: len(1.0), slide: editor_core::straight() });
            base = plate;
            doc
        } else {
            doc
        };
        let (mut doc, foot) = bx(doc, [2.0, 1.5, 0.5]);
        if rounded {
            let corner = Cells::of(&doc, base).edge([4.0, 3.0, 0.0], UP);
            (doc, base) = fixture::insert(doc, Node::fillet(Operand::output(base, 0), len(0.25), vec![corner]));
        }
        let (cb, cf) = (Cells::of(&doc, base), Cells::of(&doc, foot));
        let (doc, s) = copy_of(doc, base);
        let (doc, c) = copy_of(doc, foot);
        let on = flag(foot, &cf.face([0.0; 3], DOWN), &cf.edge([0.0; 3], ALONG));
        let to = flag(s, &cb.face([0.0, 0.0, 1.0], UP), &cb.edge([0.0, 0.0, 1.0], ALONG));
        let (doc, _) = fixture::mated(doc, c, fixture::mate(on, fixture::flip(to)), &[(Coord::Slide(None), len(0.3))]);
        let ev = fixture::run(&doc, &EvalOptions::default());
        let report = editor_core::run_checks(&doc, &ev, &editor_core::ChecksConfig::default(), &editor_core::Stop::default(), geom_core::Tol::witness()).unwrap();
        eprintln!("rounded={rounded} holed={holed}: {} findings, {} rows", report.findings.len(), at_rest_rows(&doc, &ev).len());
        for f in &report.findings {
            eprintln!("   {:?} {}", f.check, f.to_string().chars().take(110).collect::<String>().replace('\n', " "));
        }
    }
}

// ---- the re-read: the deleted guard ----

/// Each pair of faces of `cells` (by its owner) that lies on one plane today,
/// asked of the door: every one it proves is one plane at other numbers too.
/// `cells` gives the cell a row names and the face to look at for it.
fn no_false_proof(doc: &ProfileDoc, cells: &[(u8, NamedCell, (RecipeNodeId, editor_core::StableName))]) -> [usize; 2] {
    let see = |doc: &ProfileDoc| {
        let ev = fixture::run(doc, &EvalOptions::default());
        assert_eq!(crate::corpus::failures(&ev), Vec::<String>::new());
        cells.iter().map(|(_, _, (n, f))| desc(&ev, &placed(&ev, *n).unwrap(), *n, f).unwrap()).collect::<Vec<_>>()
    };
    let here = see(doc);
    let there: Vec<_> = (1..=3u64).map(|k| see(&moved(doc.clone(), k * 977, 0.05))).collect();
    let mut n = [0; 2];
    for i in 0..cells.len() {
        for j in i + 1..cells.len() {
            if cells[i].0 == cells[j].0 { continue }
            let Some(relation) = lie(&here[i], &here[j]) else { continue };
            let NamedCell::Entity { input, .. } = &cells[i].1 else { unreachable!() };
            let row = editor_core::NamedCoincidence {
                cells: vec![cells[i].1.clone(), cells[j].1.clone()],
                relation,
                site: topo::DecisionSite::CensusAtRest,
                margin: geom_core::MarginDiag::value(0.0),
                discharge: topo::Discharge::of(geom_core::MarginDiag::value(0.0)),
                origin: editor_core::coincide::RowOrigin::Node,
            };
            let at = doc.pick(*input).map_or(*input, |_| *input);
            let node = doc.operation_of(at).unwrap();
            let said = proof_words(&proof(doc, node, &row));
            let left = said.starts_with("unproven");
            n[usize::from(left)] += 1;
            let holds = there.iter().all(|t| lie(&t[i], &t[j]) == Some(relation));
            eprintln!("  {}-{} {relation:?} {said} elsewhere: {holds}", cells[i].0, cells[j].0);
            assert!(left || holds, "a false proof: {:?}", row.cells);
        }
    }
    n
}

/// **Pieces**: two copies of one gathered pair, each mated by a flag of one
/// or the other part of it, the parts level by a typed nothing. Every pair of
/// cells, read in the whole copies and in their pieces.
#[test]
fn r1_no_piece_is_proven_by_a_number() {
    for flags in [[0, 0], [0, 1], [1, 1]] {
        let (doc, base) = bx(empty("r1_pieces"), [9.0, 4.0, 1.0]);
        let (doc, near) = bx(doc, [1.0, 1.5, 0.5]);
        let (doc, far) = fixture::copy_of(doc, near, vec![(Coord::slide(TargetAxis::X), len(2.0)), (Coord::slide(TargetAxis::Y), len(0.0)), (Coord::slide(TargetAxis::Z), len(0.0))]);
        let members = editor_core::Bodies::spelled(vec![Operand::output(near, 0).into(), Operand::output(far, 0).into()]);
        let (doc, both) = fixture::insert(doc, Node::Assemble { members });
        let (cb, cn) = (Cells::of(&doc, base), Cells::of(&doc, near));
        let parts = [near, far];
        let vars = parts.map(|p| doc.output(p, 0).unwrap());
        let whole = |part: usize, name: &editor_core::StableName| editor_core::StableName {
            kind: name.kind,
            node: both,
            path: vec![editor_core::RoleSeg::From { read: vars[part], of: name.clone().into() }],
        };
        let (mut doc, s) = copy_of(doc, base);
        let to = flag(s, &cb.face([0.0, 0.0, 1.0], UP), &cb.edge([0.0, 0.0, 1.0], ALONG));
        let mut cells = Vec::new();
        for (who, part) in flags.into_iter().enumerate() {
            let (d, c) = copy_of(doc, both);
            let on = flag(both, &whole(part, &cn.face([0.0; 3], DOWN)), &whole(part, &cn.edge([0.0; 3], ALONG)));
            doc = fixture::mated(d, c, fixture::mate(on, fixture::flip(to.clone())), &[(Coord::Slide(None), len(who as f64 * 4.0))]).0;
            for (k, p) in parts.into_iter().enumerate() {
                let pick = Operand::pick(Operand::Node(c), vec![vars[k]]);
                let (d, _) = fixture::insert(doc, fixture::stood(editor_core::BodyRead::plain(pick)));
                doc = d;
                let var = *doc.vars().keys().find(|v| doc.pick_path(**v).is_some_and(|(copy, path)| Some(copy) == doc.output(c, 0) && path == [vars[k]])).expect("the pick");
                for (at, n) in [([0.0; 3], [0.0, -1.0, 0.0]), ([0.0, 1.5, 0.0], [0.0, 1.0, 0.0])] {
                    let name = cn.face(at, n);
                    let _ = p;
                    let seen = (c, whole(k, &name));
                    cells.push((who as u8, NamedCell::Entity { input: var, name }, seen.clone()));
                    cells.push((who as u8, NamedCell::Entity { input: doc.output(c, 0).unwrap(), name: seen.1.clone() }, seen));
                }
            }
        }
        eprintln!("flags {flags:?}: proven, left {:?}", no_false_proof(&doc, &cells));
    }
}

/// **Members**: two copies, each of a member of one row, each mated by the
/// flag of a member, its own or the other, the row level by a typed step of
/// nothing.
#[test]
fn r1_no_member_is_proven_by_a_number() {
    for [a, b] in [[0i64, 1], [1, 1], [1, 0]] {
        let (doc, base) = bx(empty("r1_members"), [9.0, 4.0, 1.0]);
        let (doc, raw) = bx(doc, [1.0, 1.5, 0.5]);
        let (cb, cr) = (Cells::of(&doc, base), Cells::of(&doc, raw));
        let (doc, k) = fixture::index(doc, "row", 2);
        let step = |by: f64| Formula::mul(fixture::scalar_of(k), len(by)).unwrap();
        let (doc, row) = fixture::family_of(doc, raw, vec![(Coord::slide(TargetAxis::X), step(2.0)), (Coord::slide(TargetAxis::Y), step(0.0))]);
        let (mut doc, s) = copy_of(doc, base);
        let to = flag(s, &cb.face([0.0, 0.0, 1.0], UP), &cb.edge([0.0, 0.0, 1.0], ALONG));
        let mut copies = Vec::new();
        for (who, by) in [(0i64, a), (1, b)] {
            let read = |name: &editor_core::StableName| Operand::select(editor_core::BodyRead::indexed(row, vec![Formula::count(by)]), vec![name.clone()]);
            let on = crate::flag_and_pivot_mates::pose(editor_core::pose::PoseDef::Flag { face: read(&cr.face([0.0; 3], DOWN)), edge: read(&cr.edge([0.0; 3], ALONG)) });
            let (d, c) = fixture::member(doc, row, who);
            doc = fixture::mated(d, c, fixture::mate(on, fixture::flip(to.clone())), &[(Coord::Slide(None), len(who as f64 * 4.0))]).0;
            copies.push(c);
        }
        copies.push(s);
        let ev = fixture::run(&doc, &EvalOptions::default());
        let mut cells = Vec::new();
        for (who, &c) in copies.iter().enumerate() {
            for name in editor_core::all_faces(&ev, c) {
                cells.push((who as u8, NamedCell::Entity { input: doc.output(c, 0).unwrap(), name: name.clone() }, (c, name)));
            }
        }
        eprintln!("members by {a} and {b}: proven, left {:?}", no_false_proof(&doc, &cells));
    }
}

/// The two cones of one revolve, both keyed by its `axis` output: whether
/// their own axes run one way, as a pivot read off each says.
#[test]
fn r1_two_cones_of_one_revolve() {
    let to = |x: f64, y: f64| editor_core::ProgramStep::LineTo(editor_core::ProgramTarget::Point([len(x), len(y)]));
    let steps = vec![editor_core::ProgramStep::At([len(0.0), len(0.0)]), to(1.0, 1.0), to(0.0, 2.0), editor_core::ProgramStep::LineTo(editor_core::ProgramTarget::Start)];
    let program = ProfileProgram { loops: vec![LoopProgram::Chain(steps)], ids: Vec::new(), on: None };
    let (doc, profile) = fixture::insert(empty("r1_cones"), Node::Profile(program));
    let (doc, top) = fixture::insert(doc, fixture::revolve_about(profile, (0.0, 0.0), fixture::along_y(), Formula::turn_over(1).unwrap()));
    let ev = fixture::run(&doc, &EvalOptions::default());
    for f in editor_core::all_faces(&ev, top) {
        eprintln!("{:?} axis {:?}", f.path, editor_core::face_frame(&ev, top, &f).map(|p| p.axis));
    }
}
