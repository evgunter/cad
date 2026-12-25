//! **Review probes for PR 11099**: random assemblies seated by flag and
//! pivot mates. Every pair of faces the coincidence door proves is
//! measured again in the same document with every typed number and every
//! variable moved a little, each on its own: a statement that holds at
//! every value still holds there, and one that held by today's numbers
//! does not.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::result_large_err
)]

use crate::coincidence_door::{at_rest_rows, proof, proof_words, proofs};
use crate::fixture::{self, ang, len};
use crate::flag_and_pivot_mates::{copy_of, cut, empty, flag, named, pivot, pivot_at, plane};
use editor_core::{
    Bodies, BodyRead, Coord, Dimension, EvalOptions, Evaluation, Formula, LoopProgram, MateSense,
    NamedCell, NamedCoincidence, Node, Operand, ProfileDoc, ProfileProgram, ProgramStep,
    ProgramTarget, RecipeNodeId, StableName, TargetAxis,
};

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: usize) -> usize {
        usize::try_from(self.next() % (n as u64)).unwrap()
    }
    fn coin(&mut self) -> bool {
        self.next() & 1 == 1
    }
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// The typed numbers of a scene, each moved on its own where `moved`.
struct Tape {
    moved: Option<Rng>,
}

impl Tape {
    fn at(&mut self, v: f64) -> f64 {
        match &mut self.moved {
            None => v,
            Some(rng) => {
                let by = 0.003 + 0.007 * rng.unit();
                if rng.coin() { v + by } else { v - by }
            }
        }
    }
    fn len(&mut self, v: f64) -> Formula {
        len(self.at(v))
    }
    fn ang(&mut self, v: f64) -> Formula {
        ang(self.at(v))
    }
}

/// The cells a scene picked, each by its place among its body's cells of
/// its kind, said again in the moved scene, whose ids are its own.
#[derive(Default)]
struct Picks {
    said: Vec<usize>,
    at: usize,
    again: bool,
}

impl Picks {
    fn pick(
        &mut self,
        all: Vec<StableName>,
        among: impl FnOnce() -> Vec<StableName>,
        r: u64,
    ) -> Option<StableName> {
        if self.again {
            let name = all.get(*self.said.get(self.at)?)?.clone();
            self.at += 1;
            return Some(name);
        }
        let among = among();
        if among.is_empty() {
            return None;
        }
        let name = among[usize::try_from(r % among.len() as u64).unwrap()].clone();
        self.said.push(all.iter().position(|n| *n == name)?);
        Some(name)
    }
}

struct Shared {
    w: Formula,
    h: Formula,
    right: Formula,
    r: Formula,
}

fn extruded(
    doc: ProfileDoc,
    loops: Vec<LoopProgram<Formula>>,
    deep: Formula,
) -> (ProfileDoc, RecipeNodeId) {
    let program = ProfileProgram {
        loops,
        ids: Vec::new(),
        on: None,
    };
    let (doc, profile) = fixture::insert(doc, Node::Profile(program));
    fixture::insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: deep,
            slide: editor_core::straight(),
        },
    )
}

fn to(x: Formula, y: Formula) -> ProgramStep<Formula> {
    ProgramStep::LineTo(ProgramTarget::Point([x, y]))
}

fn quad(t: &mut Tape, x: f64, y: f64) -> LoopProgram<Formula> {
    LoopProgram::Chain(vec![
        ProgramStep::At([t.len(0.0), t.len(0.0)]),
        to(t.len(x), t.len(0.0)),
        to(t.len(x), t.len(y)),
        to(t.len(0.0), t.len(y)),
        ProgramStep::LineTo(ProgramTarget::Start),
    ])
}

/// One part, of a kind `rng` chooses. `round` asks for parts with holes
/// and rods.
fn part(
    doc: ProfileDoc,
    rng: &mut Rng,
    t: &mut Tape,
    s: &Shared,
    round: bool,
) -> (ProfileDoc, RecipeNodeId) {
    let sizes = [2.0, 1.0];
    let x = sizes[rng.below(2)];
    let y = sizes[rng.below(2)];
    let z = sizes[rng.below(2)];
    let two = || Formula::ratio(2, 1).expect("two");
    let kind = if round {
        4 + rng.below(2)
    } else {
        rng.below(4)
    };
    match kind {
        0 => {
            let program = LoopProgram::Rectangle {
                centre: [t.len(x / 2.0), t.len(y / 2.0)],
                width: t.len(x),
                height: t.len(y),
            };
            extruded(doc, vec![program], t.len(z))
        }
        1 => {
            let program = LoopProgram::Rectangle {
                centre: [
                    Formula::div(s.w.clone(), two()).expect("a length"),
                    Formula::div(s.h.clone(), two()).expect("a length"),
                ],
                width: s.w.clone(),
                height: s.h.clone(),
            };
            let deep = if rng.coin() { s.h.clone() } else { t.len(z) };
            extruded(doc, vec![program], deep)
        }
        2 => {
            let program = quad(t, x, y);
            extruded(doc, vec![program], t.len(z))
        }
        3 => {
            let corner = match rng.below(3) {
                0 => Formula::turn_over(4).expect("a quarter turn"),
                1 => t.ang(std::f64::consts::FRAC_PI_2),
                _ => s.right.clone(),
            };
            let long = x;
            let steps = vec![
                ProgramStep::At([t.len(2.0 - long), t.len(0.0)]),
                ProgramStep::Angle(Formula::zero(Dimension::Angle)),
                ProgramStep::Line(t.len(long)),
                ProgramStep::Turn(corner),
                ProgramStep::Line(t.len(0.5)),
                to(t.len(2.0 - long), t.len(0.5)),
                ProgramStep::LineTo(ProgramTarget::Start),
            ];
            extruded(doc, vec![LoopProgram::Chain(steps)], t.len(1.0))
        }
        4 => {
            let radius = if rng.coin() { s.r.clone() } else { t.len(0.5) };
            let hole = LoopProgram::Circle {
                centre: [t.len(2.0), t.len(1.5)],
                radius,
            };
            extruded(doc, vec![quad(t, 4.0, 3.0), hole], t.len(z))
        }
        _ => {
            let radius = if rng.coin() { s.r.clone() } else { t.len(0.5) };
            let disc = LoopProgram::Circle {
                centre: [t.len(0.0), t.len(0.0)],
                radius,
            };
            extruded(doc, vec![disc], t.len(z))
        }
    }
}

fn planar(ev: &Evaluation<f64>, body: RecipeNodeId) -> Vec<StableName> {
    editor_core::all_faces(ev, body)
        .into_iter()
        .filter(|name| {
            editor_core::face_carrier_kind(ev, body, name) == Ok(geom::SurfaceKind::Plane)
        })
        .collect()
}

/// The straight edges in `face`'s plane.
fn edges_of(ev: &Evaluation<f64>, body: RecipeNodeId, face: &StableName) -> Vec<StableName> {
    let f = editor_core::face_frame(ev, body, face).expect("a frame");
    editor_core::all_edges(ev, body)
        .into_iter()
        .filter(|name| {
            let e = editor_core::edge_frame(ev, body, name).expect("a frame");
            editor_core::edge_carrier_kind(ev, body, name) == Ok(geom::CurveKind::Line)
                && e.axis.dot(f.axis).abs() < 1e-9
                && (e.origin - f.origin).dot(f.axis).abs() < 1e-9
        })
        .collect()
}

fn vertices_of(ev: &Evaluation<f64>, body: RecipeNodeId, face: &StableName) -> Vec<StableName> {
    let f = editor_core::face_frame(ev, body, face).expect("a frame");
    editor_core::all_vertices(ev, body)
        .into_iter()
        .filter(|name| {
            let q = editor_core::vertex_position(ev, body, name).expect("a point");
            (q - f.origin).dot(f.axis).abs() < 1e-9
        })
        .collect()
}

fn rims(ev: &Evaluation<f64>, body: RecipeNodeId) -> Vec<StableName> {
    editor_core::all_edges(ev, body)
        .into_iter()
        .filter(|name| {
            editor_core::edge_carrier_kind(ev, body, name) == Ok(geom::CurveKind::Circle)
        })
        .collect()
}

/// A flag of `body`, read through `read`: off a face and an edge, or cut
/// from two planes, with flips where `rng` says.
fn a_flag(
    ev: &Evaluation<f64>,
    body: RecipeNodeId,
    read: RecipeNodeId,
    rng: &mut Rng,
    picks: &mut Picks,
) -> Option<Operand> {
    let r = rng.next();
    let face = picks.pick(editor_core::all_faces(ev, body), || planar(ev, body), r)?;
    let made = rng.below(3) == 0;
    let (r, flips) = (rng.next(), [rng.coin(), rng.coin(), rng.below(4) == 0]);
    let pose = if made {
        let across = || {
            let f = editor_core::face_frame(ev, body, &face).expect("a frame");
            let mut among = planar(ev, body);
            among.retain(|name| {
                let g = editor_core::face_frame(ev, body, name).expect("a frame");
                g.axis.cross(f.axis).norm() > 0.1
            });
            among
        };
        let by = picks.pick(editor_core::all_faces(ev, body), across, r)?;
        let turn = |pose: Operand, over: bool| if over { fixture::flip(pose) } else { pose };
        cut(
            turn(plane(read, &face), flips[0] && flips[1]),
            turn(plane(read, &by), flips[1]),
        )
    } else {
        let edge = picks.pick(
            editor_core::all_edges(ev, body),
            || edges_of(ev, body, &face),
            r,
        )?;
        flag(read, &face, &edge)
    };
    Some(if flips[2] { fixture::flip(pose) } else { pose })
}

fn a_pivot(
    ev: &Evaluation<f64>,
    body: RecipeNodeId,
    read: RecipeNodeId,
    rng: &mut Rng,
    picks: &mut Picks,
    round: bool,
) -> Option<Operand> {
    let (r, q) = (rng.next(), rng.next());
    if round {
        let rim = picks.pick(editor_core::all_edges(ev, body), || rims(ev, body), r)?;
        return Some(pivot(read, &rim));
    }
    let face = picks.pick(editor_core::all_faces(ev, body), || planar(ev, body), r)?;
    let vertex = picks.pick(
        editor_core::all_vertices(ev, body),
        || vertices_of(ev, body, &face),
        q,
    )?;
    Some(pivot_at(read, &face, &vertex))
}

/// A scene: its document and its mated copies, in order.
fn scene(
    seed: u64,
    t: &mut Tape,
    picks: &mut Picks,
) -> Option<(ProfileDoc, Vec<RecipeNodeId>, bool)> {
    let mut rng = Rng(seed);
    let rng = &mut rng;
    let round = rng.below(4) == 0;
    let doc = empty("review_11099_r2");
    let (doc, w) = named(doc, "w", Dimension::Length, t.at(2.0));
    let (doc, h) = named(doc, "h", Dimension::Length, t.at(1.0));
    let (doc, right) = named(
        doc,
        "right",
        Dimension::Angle,
        t.at(std::f64::consts::FRAC_PI_2),
    );
    let (doc, r) = named(doc, "r", Dimension::Length, t.at(0.5));
    let s = Shared { w, h, right, r };
    let count = 2 + rng.below(3);
    let mut doc = doc;
    // Each copy, with the body it copies.
    let mut copies: Vec<(RecipeNodeId, RecipeNodeId)> = Vec::new();
    for i in 0..count {
        let again = i > 0 && rng.below(4) == 0;
        let body = if again {
            copies[rng.below(copies.len())].1
        } else {
            let (next, body) = part(doc, rng, t, &s, round);
            doc = next;
            body
        };
        let (next, copy) = copy_of(doc, body);
        doc = next;
        if i == 0 {
            let how = rng.below(3);
            if how > 0 {
                let values = editor_core::Placed::unmated(vec![
                    (Coord::slide(TargetAxis::X), t.len(0.3)),
                    (Coord::spin(TargetAxis::X), t.ang(0.2)),
                    (Coord::spin(TargetAxis::Z), t.ang(0.4)),
                ]);
                doc = fixture::write_bundle(doc, copy, values.bundle()).0;
            }
            if how == 2 {
                // A copy of the copy, which the others are mated to.
                let (next, nested) = copy_of(doc, copy);
                let values = editor_core::Placed::unmated(vec![
                    (Coord::slide(TargetAxis::Y), t.len(7.0)),
                    (Coord::spin(TargetAxis::Y), t.ang(0.3)),
                ]);
                doc = fixture::write_bundle(next, nested, values.bundle()).0;
                copies.push((nested, body));
                continue;
            }
            copies.push((copy, body));
            continue;
        }
        let (target, under) = copies[rng.below(copies.len())];
        let ev = fixture::run(&doc, &EvalOptions::default());
        let by_pivot = round || rng.below(4) == 0;
        // The target is read in its copy, or at times in the body copied.
        let target = if rng.below(5) == 0 { under } else { target };
        if std::env::var("REVIEW_11099_TRACE").is_ok() {
            eprintln!(
                "TRACE seed {seed} copy {i}: again={again} by_pivot={by_pivot} round={round} source_target={}",
                target == under
            );
        }
        let (mate, values) = if by_pivot {
            let on = a_pivot(&ev, body, body, rng, picks, round)?;
            let to = a_pivot(&ev, under, target, rng, picks, round)?;
            let sense = if rng.coin() {
                MateSense::Same
            } else {
                MateSense::Opposed
            };
            let spins = [0.0, std::f64::consts::FRAC_PI_2, 0.3, std::f64::consts::PI];
            let spin = t.ang(spins[rng.below(4)]);
            (fixture::sensed(on, to, sense), vec![(Coord::SPIN, spin)])
        } else {
            let on = a_flag(&ev, body, body, rng, picks)?;
            let to = a_flag(&ev, under, target, rng, picks)?;
            let slides = [0.0, 0.5, 1.0, -1.0];
            let slide = t.len(slides[rng.below(4)]);
            (fixture::mate(on, to), vec![(Coord::Slide(None), slide)])
        };
        doc = fixture::mated(doc, copy, mate, &values).0;
        copies.push((copy, body));
    }
    Some((
        doc,
        copies.into_iter().map(|(copy, _)| copy).collect(),
        round,
    ))
}

/// A row with the node that decided it and the door's word for it.
struct Said {
    row: NamedCoincidence,
    words: String,
    /// The union that read it, where one did.
    union: Option<(RecipeNodeId, RecipeNodeId)>,
}

fn key(row: &NamedCoincidence) -> String {
    format!("{:?} {:?}", row.relation, row.cells)
}

/// Every row of `doc` at rest, and of the union of its last two copies.
fn rows(doc: &ProfileDoc, copies: &[RecipeNodeId], glue: bool) -> Option<Vec<Said>> {
    let ev = fixture::run(doc, &EvalOptions::default());
    if !crate::corpus::failures(&ev).is_empty() {
        eprintln!("FAILED {:?}", crate::corpus::failures(&ev));
        return None;
    }
    let mut said: Vec<Said> = at_rest_rows(doc, &ev)
        .into_iter()
        .map(|(node, row)| Said {
            words: proof_words(&proof(doc, node, &row)),
            row,
            union: None,
        })
        .collect();
    if glue {
        let [.., a, b] = copies else {
            return Some(said);
        };
        let members = [*a, *b].map(|at| BodyRead::plain(Operand::output(at, 0)));
        let members = Bodies::spelled(members.to_vec());
        let (doc, union) = fixture::insert(doc.clone(), Node::Union { members });
        let ev = fixture::run(&doc, &EvalOptions::default());
        if crate::corpus::failures(&ev).is_empty() {
            use topo::DecisionSite::{CarrierLadder, PlaneLadder};
            let rows: Vec<_> = (ev.value(union).expect("the union").coincidences.iter())
                .filter(|row| matches!(row.site, PlaneLadder | CarrierLadder))
                .cloned()
                .collect();
            let proofs = proofs(&doc, union, &rows);
            said.extend(rows.into_iter().zip(&proofs).map(|(row, p)| Said {
                row,
                words: proof_words(p),
                union: Some((*a, *b)),
            }));
        }
    }
    Some(said)
}

/// A document evaluated, with its copies in the order the scene made them.
struct Stood<'a> {
    doc: &'a ProfileDoc,
    ev: &'a Evaluation<f64>,
    copies: &'a [RecipeNodeId],
}

/// How far apart `row`'s two faces are in `then`, the row read in `now`
/// and each face found in `then` by its copy's place and its own among the
/// copy's faces: the sine between their axes, and the distance of one's
/// carrier off the other's.
fn apart(now: &Stood<'_>, then: &Stood<'_>, row: &NamedCoincidence) -> Option<(f64, f64)> {
    let [a, b] = row.cells.as_slice() else {
        return None;
    };
    let seen = |cell: &NamedCell| {
        let NamedCell::Entity { input, name } = cell else {
            return None;
        };
        let node = now.doc.operation_of(*input)?;
        let copy = now.copies.iter().position(|c| *c == node)?;
        let face = editor_core::all_faces(now.ev, node)
            .iter()
            .position(|n| n == name)?;
        let node = *then.copies.get(copy)?;
        let name = editor_core::all_faces(then.ev, node).get(face)?.clone();
        let frame = editor_core::face_frame(then.ev, node, &name).ok()?;
        let kind = editor_core::face_carrier_kind(then.ev, node, &name).ok()?;
        Some((frame, kind))
    };
    let ((fa, ka), (fb, kb)) = (seen(a)?, seen(b)?);
    if ka != kb {
        return None;
    }
    let sine = fa.axis.cross(fb.axis).norm();
    let between = fb.origin - fa.origin;
    let off = match ka {
        geom::SurfaceKind::Plane => between.dot(fa.axis).abs(),
        geom::SurfaceKind::Cylinder => between.cross(fa.axis).norm(),
        _ => return None,
    };
    Some((sine, off))
}

#[derive(Default, Debug)]
struct Tally {
    scenes: usize,
    refused: usize,
    rows: usize,
    proven: usize,
    proven_measured: usize,
    unproven: usize,
    unproven_that_part: usize,
    unproven_that_hold: usize,
    wrong: Vec<String>,
    held_examples: Vec<String>,
}

fn fuzz(seeds: core::ops::Range<u64>) -> Tally {
    let mut tally = Tally::default();
    for seed in seeds {
        let built = std::panic::catch_unwind(|| {
            let mut picks = Picks::default();
            let (doc, copies, round) = scene(seed, &mut Tape { moved: None }, &mut picks)?;
            let glue = round || seed % 3 == 0;
            let said = rows(&doc, &copies, glue)?;
            picks.again = true;
            let mut moved = Tape {
                moved: Some(Rng(seed ^ 0xABCD_EF01)),
            };
            let (doc2, copies2, _) = scene(seed, &mut moved, &mut picks)?;
            assert_eq!(copies.len(), copies2.len(), "one structure");
            Some((doc, doc2, (copies, copies2), said, glue))
        });
        let (doc, moved, copies, said, glue) = match built {
            Ok(Some(built)) => built,
            Ok(None) => {
                eprintln!("REFUSED seed {seed}: no pick, or a node failed");
                tally.refused += 1;
                continue;
            }
            Err(why) => {
                let why = why
                    .downcast_ref::<String>()
                    .cloned()
                    .or_else(|| why.downcast_ref::<&str>().map(|s| (*s).to_string()));
                eprintln!("REFUSED seed {seed}: {why:?}");
                tally.refused += 1;
                continue;
            }
        };
        tally.scenes += 1;
        let (copies, copies2) = copies;
        let _ = glue;
        let ev = fixture::run(&moved, &EvalOptions::default());
        if !crate::corpus::failures(&ev).is_empty() {
            eprintln!("REFUSED seed {seed}: the moved scene fails");
            tally.scenes -= 1;
            tally.refused += 1;
            continue;
        }
        let ev0 = fixture::run(&doc, &EvalOptions::default());
        let now = Stood {
            doc: &doc,
            ev: &ev0,
            copies: &copies,
        };
        let then = Stood {
            doc: &moved,
            ev: &ev,
            copies: &copies2,
        };
        for s in &said {
            tally.rows += 1;
            let proven = !s.words.starts_with("unproven");
            let today = apart(&now, &now, &s.row);
            let then = apart(&now, &then, &s.row);
            let line = format!(
                "seed {seed} {} {} union={:?} today={today:?} moved={then:?}",
                s.words,
                key(&s.row),
                s.union.is_some()
            );
            if let Some((sine, off)) = today {
                assert!(
                    sine < 1e-6 && off < 1e-6,
                    "the measure reads a row apart today: {line}"
                );
            }
            match (proven, then) {
                (true, Some((sine, off))) => {
                    tally.proven += 1;
                    tally.proven_measured += 1;
                    if sine > 1e-6 || off > 1e-6 {
                        tally.wrong.push(line);
                    }
                }
                (true, None) => tally.proven += 1,
                (false, Some((sine, off))) => {
                    tally.unproven += 1;
                    if sine > 1e-6 || off > 1e-6 {
                        tally.unproven_that_part += 1;
                    } else {
                        tally.unproven_that_hold += 1;
                        if tally.held_examples.len() < 12 {
                            tally.held_examples.push(line);
                        }
                    }
                }
                (false, None) => tally.unproven += 1,
            }
        }
    }
    tally
}

fn report(tally: &Tally) {
    eprintln!(
        "TALLY scenes={} refused={} rows={} proven={} measured={} unproven={} part={} hold={} WRONG={}",
        tally.scenes,
        tally.refused,
        tally.rows,
        tally.proven,
        tally.proven_measured,
        tally.unproven,
        tally.unproven_that_part,
        tally.unproven_that_hold,
        tally.wrong.len()
    );
    for line in &tally.wrong {
        eprintln!("WRONG {line}");
    }
    for line in &tally.held_examples {
        eprintln!("HELD-UNPROVEN {line}");
    }
}

fn span() -> u64 {
    std::env::var("REVIEW_11099_SCENES")
        .ok()
        .and_then(|n| n.parse().ok())
        .unwrap_or(6)
}

macro_rules! fuzz_lane {
    ($name:ident, $lane:expr) => {
        /// **No pair the door proves comes apart when the numbers move.**
        #[test]
        fn $name() {
            let from = $lane * 1_000_000;
            let tally = fuzz(from..from + span());
            report(&tally);
            assert!(tally.wrong.is_empty(), "{:#?}", tally.wrong);
        }
    };
}

fuzz_lane!(no_proven_pair_parts_when_the_numbers_move_a, 0);
fuzz_lane!(no_proven_pair_parts_when_the_numbers_move_b, 1);
fuzz_lane!(no_proven_pair_parts_when_the_numbers_move_c, 2);
fuzz_lane!(no_proven_pair_parts_when_the_numbers_move_d, 3);

/// Every finding of the at-rest and the unproven-coincidence checks.
fn findings(doc: &ProfileDoc) -> Vec<String> {
    use editor_core::{Advisory, ChecksConfig, Severity};
    let ev = fixture::run(doc, &EvalOptions::default());
    assert_eq!(crate::corpus::failures(&ev), Vec::<String>::new());
    let cfg = ChecksConfig {
        connectedness: Advisory::Off,
        at_rest: Severity::Warn,
        unproven_coincidence: Advisory::Warn,
        unused: Advisory::Off,
    };
    let report = editor_core::run_checks(
        doc,
        &ev,
        &cfg,
        &editor_core::Stop::default(),
        geom_core::Tol::witness(),
    )
    .expect("the checks run");
    let mut said: Vec<String> = (report.findings.iter())
        .map(|f| {
            let mut s = format!("{:?} {:?}", f.check, f.evidence);
            s.truncate(260);
            s
        })
        .collect();
    said.extend(at_rest_rows(doc, &ev).iter().map(|(node, row)| {
        format!(
            "ROW {:?} {}",
            row.relation,
            proof_words(&proof(doc, *node, row))
        )
    }));
    said
}

/// **The filed row `one-rounded-corner-leaves-a-parts-flat-seat-undecided`,
/// run**: a box on a plate with one corner rounded, the plate turned or
/// not, the box seated by a flag or by a plane and numbers.
#[test]
#[ignore = "a probe: prints what the checks say"]
fn probe_a_rounded_corner_under_a_flat_seat() {
    use crate::flag_and_pivot_mates::Cells;
    for (round, turned, radius) in [
        (false, true, 0.25),
        (true, true, 0.25),
        (true, false, 0.25),
        (true, true, 0.05),
    ] {
        let doc = empty("review_rounded");
        let rect = |x: f64, y: f64| LoopProgram::Rectangle {
            centre: [len(x / 2.0), len(y / 2.0)],
            width: len(x),
            height: len(y),
        };
        let (doc, body) = extruded(doc, vec![rect(2.0, 1.5)], len(0.5));
        let (doc, copy) = copy_of(doc, body);
        let (doc, raw) = extruded(doc, vec![rect(4.0, 3.0)], len(1.0));
        let (doc, base) = if round {
            let corner = Cells::of(&doc, raw).edge([4.0, 0.0, 0.0], [0.0, 0.0, 1.0]);
            let node = Node::fillet(Operand::output(raw, 0), len(radius), vec![corner]);
            fixture::insert(doc, node)
        } else {
            (doc, raw)
        };
        let (doc, stand) = copy_of(doc, base);
        let doc = if turned {
            let values = editor_core::Placed::unmated(vec![
                (Coord::spin(TargetAxis::X), ang(0.2)),
                (Coord::spin(TargetAxis::Z), ang(0.4)),
            ]);
            fixture::write_bundle(doc, stand, values.bundle()).0
        } else {
            doc
        };
        let (under, over) = (Cells::of(&doc, base), Cells::of(&doc, body));
        let top = under.face([0.0, 0.0, 1.0], [0.0, 0.0, 1.0]);
        let front = under.edge([0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
        let bottom = over.face([0.0; 3], [0.0, 0.0, -1.0]);
        let low = over.edge([0.0; 3], [1.0, 0.0, 0.0]);
        let mate = fixture::mate(
            flag(body, &bottom, &low),
            fixture::flip(flag(stand, &top, &front)),
        );
        let (doc, _) = fixture::mated(doc, copy, mate, &[(Coord::Slide(None), len(0.3))]);
        let said = findings(&doc);
        eprintln!(
            "ROUNDED round={round} turned={turned} radius={radius}: {} lines",
            said.len()
        );
        for line in said {
            eprintln!("  {line}");
        }
    }
}
