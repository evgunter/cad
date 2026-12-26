//! Rows of `sweep`'s own suite that are red at the reviewed head and green at
//! its merge base, each on the nightly-only list of `.config/nextest.toml`, each
//! pinning a refusal beside another solid that this change turns into a build
//! (run from `crates/sweep` against the `all` test binary):
//!
//! - `blend_band_reach::a_circular_band_meters_a_washer_through_its_ring_round_or_square`
//! - `blend_band_reach_rows::a_concave_boss_foot_refuses_a_hovering_wall_in_its_reach`
//! - `blend_per_shell_carry::the_sealed_island_request_builds_at_every_pose`
//! - `a_blend_names_a_line_contact_as_its_site::a_block_in_a_crescent_refuses_at_the_reach`
//! - `a_line_contact_fuses_its_caps_whatever_rings_they_hold::two_rods_in_one_bore_build_their_bore_contacts_in_either_order`
//! - `band_concave_bar::shapes_the_carve_does_not_build_refuse_conservatively`
//! - `band_mixed_corner_reach::a_feature_in_what_the_patch_leaves_as_it_was_refuses_as_a_bound`
//! - `band_mixed_corner_reach::an_island_entering_the_inset_corners_patch_refuses_and_one_clear_of_it_builds`
//! - `band_mixed_corner_reach::an_island_entering_the_inset_patch_at_a_non_right_plan_angle_refuses`
//!
//! Review probes for PR 11151: scenes through the document, with what the
//! fillet of the assembly says beside what the assembly of the fillet says.
#![allow(clippy::all, clippy::pedantic, clippy::restriction, dead_code)]

use super::*;

/// A second piece of a scene.
#[derive(Clone, Debug)]
pub(super) enum Piece {
    /// A prism over a ring between two heights.
    Prism(Vec<(f64, f64)>, (f64, f64)),
    /// A cylinder about `(cx, cy)` of radius `r` between two heights.
    Cyl(f64, f64, f64, (f64, f64)),
    /// A box `[lo, hi]²` between two heights, hollowed to walls 0.1 thick.
    Hollow(f64, f64, (f64, f64)),
}

fn piece(doc: ProfileDoc, l: RecipeNodeId, piece: &Piece) -> (ProfileDoc, RecipeNodeId) {
    let prism = |doc, program, z: (f64, f64)| {
        let (doc, outline) = insert(doc, Node::Profile(program));
        let (doc, q) = insert(
            doc,
            Node::Extrude {
                profile: outline.into(),
                distance: len(z.1 - z.0),
                slide: editor_core::straight(),
            },
        );
        fixture::slid(doc, l, q, [0.0, 0.0, z.0])
    };
    match piece {
        Piece::Prism(ring, z) => prism(doc, fixture::desc(vec![ring.clone()]), *z),
        Piece::Cyl(cx, cy, r, z) => {
            let circle = editor_core::LoopProgram::circle_split(*cx, *cy, *r, 2, 0.0);
            let program = editor_core::ProfileProgram {
                loops: vec![circle.expect("a circle")],
                ids: Vec::new(),
                on: None,
            };
            prism(doc, program, *z)
        }
        Piece::Hollow(lo, hi, z) => {
            let (doc, q) = prism(doc, fixture::desc(vec![square(*lo, *hi)]), *z);
            shell(doc, q)
        }
    }
}

/// The L and `pieces`: `(doc, L, each piece)`.
pub(super) fn scene(name: &str, pieces: &[Piece]) -> (ProfileDoc, RecipeNodeId, Vec<RecipeNodeId>) {
    let doc = ProfileDoc::empty_derived(name, Tol::witness());
    let (mut doc, l) = ell(doc);
    let mut made = Vec::new();
    for p in pieces {
        let (d, q) = piece(doc, l, p);
        doc = d;
        made.push(q);
    }
    (doc, l, made)
}

fn assemble(doc: ProfileDoc, members: &[RecipeNodeId]) -> (ProfileDoc, RecipeNodeId) {
    insert(
        doc,
        Node::Assemble {
            members: Bodies::spelled(members.iter().map(|m| (*m).into()).collect()),
        },
    )
}

/// What a node says, at f64 and at Interval.
pub(super) struct Says {
    pub built: Result<(usize, f64), String>,
    pub interval: Result<usize, String>,
    /// Interference findings of the whole document with the node its product.
    pub interference: usize,
    /// Those reported over the node's own output, with their words.
    pub own: Vec<String>,
    /// As `own`, at Interval: how many.
    pub own_interval: usize,
    /// Undecided at-rest findings.
    pub unread: Vec<String>,
    /// All findings' words.
    pub words: Vec<String>,
    /// Faces, edges, vertices and record rows of the body at f64.
    pub cells: (usize, usize, usize, usize),
    /// Each solid's volume, smallest first (planar bodies only).
    pub volumes: Vec<f64>,
    /// The records, spelled.
    pub records: String,
}

impl core::fmt::Debug for Says {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        writeln!(
            f,
            "built {:?} interval {:?} interference {} own {} own@I {} unread {} cells {:?} volumes {:?}",
            self.built,
            self.interval,
            self.interference,
            self.own.len(),
            self.own_interval,
            self.unread.len(),
            self.cells,
            self.volumes
        )?;
        let mut counted: Vec<(String, usize)> = Vec::new();
        for w in &self.words {
            match counted.iter_mut().find(|(have, _)| have == w) {
                Some((_, n)) => *n += 1,
                None => counted.push((w.clone(), 1)),
            }
        }
        if std::env::var("REVIEW_RECORDS").is_ok() {
            writeln!(f, "     records: {}", self.records)?;
        }
        for (w, n) in counted {
            writeln!(f, "     {n} × {w}")?;
        }
        Ok(())
    }
}

pub(super) fn says(doc: &ProfileDoc, id: RecipeNodeId) -> Says {
    let built = at_f64(doc, id, 0).map(|b| (b.solids, b.volume));
    let interval = at_interval(doc, id, 0);
    let product = doc
        .apply(
            &editor_core::DocEdit::SetProduct {
                product: Some(Operand::Output { node: id, port: 0 }),
            },
            Tol::witness(),
        )
        .unwrap_or_else(|e| panic!("the product slot takes {id:?}: {e:?}"))
        .doc;
    let subject = editor_core::FindingSubject::Census {
        read: product.output(id, 0).expect("an output"),
    };
    let ev = crate::blocks::run(&product);
    let (findings, failed) = match fixture::at_rest(&product, &ev) {
        Ok(findings) => (findings, None),
        Err(e) => (Vec::new(), Some(format!("THE CHECK DID NOT RUN: {e}"))),
    };
    let mut out = Says {
        built,
        interval,
        interference: 0,
        own: Vec::new(),
        own_interval: 0,
        unread: Vec::new(),
        words: Vec::new(),
        cells: (0, 0, 0, 0),
        volumes: Vec::new(),
        records: String::new(),
    };
    if out.built.is_ok() {
        let value = framed(&ev, id, 0);
        let body = value.body();
        out.cells = (
            body.faces().count(),
            body.edges().count(),
            body.vertices().count(),
            value.holding().records().rows().len(),
        );
        out.volumes = solid_volumes(body);
        out.records = format!("{:?}", value.holding().records());
    }
    out.words.extend(failed);
    for f in &findings {
        out.words.push(f.to_string());
        match &f.evidence {
            editor_core::CheckEvidence::Interference { .. } => {
                out.interference += 1;
                if f.subject == subject {
                    out.own.push(f.to_string());
                }
            }
            editor_core::CheckEvidence::AtRest { .. } => out.unread.push(f.to_string()),
            _ => {}
        }
    }
    let evi = crate::corpus::eval::<Interval>(&product);
    if let Ok(findings) = fixture::at_rest(&product, &evi) {
        out.own_interval = findings
            .iter()
            .filter(|f| {
                f.subject == subject
                    && matches!(f.evidence, editor_core::CheckEvidence::Interference { .. })
            })
            .count();
    } else {
        out.own_interval = usize::MAX;
    }
    out
}

/// The fillet of the L's crease at `r` over the assembly of the scene, and
/// the assembly of the L filleted alone with the pieces: what each says.
pub(super) fn both_ways(name: &str, pieces: &[Piece], r: f64, chamfer: bool) -> (Says, Says) {
    let (doc, l, qs) = scene(name, pieces);
    let blend = |doc: ProfileDoc, of: RecipeNodeId| {
        let corner = edge_named(&doc, of, [1.0, 1.0, 0.0], [1.0, 1.0, 1.0]);
        if chamfer {
            insert(
                doc,
                Node::Chamfer {
                    distance: len(r),
                    selection: Operand::select(of, vec![corner]),
                },
            )
        } else {
            fillet(doc, of, corner, r)
        }
    };
    let mut members = vec![l];
    members.extend(&qs);
    let (by_piece, asm) = assemble(doc.clone(), &members);
    let (by_piece, f) = blend(by_piece, asm);
    let first = says(&by_piece, f);
    let (alone, fl) = blend(doc, l);
    let mut members = vec![fl];
    members.extend(&qs);
    let (alone, asm2) = assemble(alone, &members);
    let second = says(&alone, asm2);
    (first, second)
}

fn show(what: &str, (f, a): &(Says, Says)) {
    eprintln!("=== {what}");
    eprintln!("  fillet(p ⊔ q): {f:?}");
    eprintln!("  fillet(p) ⊔ q: {a:?}");
}

fn boxy(x: (f64, f64), y: (f64, f64)) -> Vec<(f64, f64)> {
    vec![(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)]
}

/// A catalogue of single second pieces, printed.
#[test]
fn review_catalogue_of_one_piece() {
    let through = (0.0, 1.0);
    let rows: Vec<(&str, Vec<Piece>, f64, bool)> = vec![
        ("crossing the arc", vec![Piece::Prism(square(1.05, 1.3), through)], 0.5, false),
        ("crossing the arc, chamfer", vec![Piece::Prism(square(1.05, 1.3), through)], 0.5, true),
        ("past the arc", vec![Piece::Prism(square(1.6, 1.9), through)], 0.5, false),
        ("corner just in the fill", vec![Piece::Prism(square(1.14, 1.4), through)], 0.5, false),
        ("corner clear by a hair", vec![Piece::Prism(square(1.1470, 1.4), through)], 0.5, false),
        ("in through the end cap", vec![Piece::Prism(square(1.02, 1.08), (0.9, 1.5))], 0.5, false),
        ("resting on the end cap plane", vec![Piece::Prism(square(1.02, 1.08), (1.0, 1.5))], 0.5, false),
        ("a thin plate in the fill", vec![Piece::Prism(boxy((1.02, 1.021), (1.02, 1.1)), (0.2, 0.8))], 0.5, false),
        ("a rod in the fill", vec![Piece::Cyl(1.06, 1.06, 0.03, (0.3, 0.7))], 0.5, false),
        ("a rod crossing the arc", vec![Piece::Cyl(1.2, 1.2, 0.15, through)], 0.5, false),
        ("a rod past the arc", vec![Piece::Cyl(1.7, 1.7, 0.15, through)], 0.5, false),
        ("a hollow whose cavity holds the fill", vec![Piece::Hollow(0.5, 2.5, (-0.5, 1.5))], 0.5, false),
    ];
    for (what, pieces, r, chamfer) in rows {
        let got = both_ways("review-catalogue", &pieces, r, chamfer);
        show(what, &got);
    }
}

/// Two Ls whose creases face each other, and one bar that reaches into the
/// fill of each, clear of both before: `blend(p1 ⊔ p2 ⊔ q)` of both creases
/// says the overlap each crease alone says. Under a chamfer no curved face
/// is made, so nothing else is said of either pair.
#[test]
fn review_two_pieces_fills_reach_one_bar() {
    let mut failures = Vec::new();
    for chamfer in [false, true] {
        let l2 = vec![(2.5, 0.0), (4.5, 0.0), (4.5, 2.0), (3.5, 2.0), (3.5, 1.0), (2.5, 1.0)];
        let bar = boxy((1.05, 3.45), (1.05, 1.3));
        let (doc, l, qs) = scene(
            "review-two-fills",
            &[Piece::Prism(l2, (0.0, 1.0)), Piece::Prism(bar, (0.0, 1.0))],
        );
        let (doc, asm) = assemble(doc, &[l, qs[0], qs[1]]);
        let e1 = edge_named(&doc, asm, [1.0, 1.0, 0.0], [1.0, 1.0, 1.0]);
        let e2 = edge_named(&doc, asm, [3.5, 1.0, 0.0], [3.5, 1.0, 1.0]);
        let blend = |doc: ProfileDoc, edges: Vec<StableName>| {
            let selection = Operand::select(asm, edges);
            if chamfer {
                insert(doc, Node::Chamfer { distance: len(0.5), selection })
            } else {
                insert(doc, Node::Fillet { radius: len(0.5), selection })
            }
        };
        let (one, f1) = blend(doc.clone(), vec![e1.clone()]);
        let s1 = says(&one, f1);
        eprintln!("chamfer {chamfer}: first crease alone: {s1:?}");
        let (two, f2) = blend(doc.clone(), vec![e2.clone()]);
        let s2 = says(&two, f2);
        eprintln!("chamfer {chamfer}: second crease alone: {s2:?}");
        let (both, f) = blend(doc.clone(), vec![e1.clone(), e2.clone()]);
        let s = says(&both, f);
        eprintln!("chamfer {chamfer}: both creases: {s:?}");
        // The reference: each L blended alone, then the three assembled.
        let (r, a) = blend_alone(doc.clone(), l, [1.0, 1.0], chamfer);
        let (r, b) = blend_alone(r, qs[0], [3.5, 1.0], chamfer);
        let (r, asm2) = assemble(r, &[a, b, qs[1]]);
        let reference = says(&r, asm2);
        eprintln!("chamfer {chamfer}: reference: {reference:?}");
        if s1.own.len() != 1 || s2.own.len() != 1 || reference.interference != 2 {
            failures.push(format!("chamfer {chamfer}: the premise: each crease alone says one"));
        }
        if s.own.len() != 2 {
            failures.push(format!(
                "chamfer {chamfer}: both creases say {} overlap(s) and {} undecided, where each alone says one and the reference says {}",
                s.own.len(),
                s.unread.len(),
                reference.interference
            ));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// `of`'s vertical edge at `at` rounded or chamfered at 0.5, alone.
fn blend_alone(doc: ProfileDoc, of: RecipeNodeId, at: [f64; 2], chamfer: bool) -> (ProfileDoc, RecipeNodeId) {
    let edge = edge_named(&doc, of, [at[0], at[1], 0.0], [at[0], at[1], 1.0]);
    let selection = Operand::select(of, vec![edge]);
    if chamfer {
        insert(doc, Node::Chamfer { distance: len(0.5), selection })
    } else {
        insert(doc, Node::Fillet { radius: len(0.5), selection })
    }
}

/// The L's crease filled at 0.2 and, in the same request, the corner edge of
/// a block that pokes into that fill rounded at 0.2, which takes the corner
/// off: the block, rounded, stands clear of the fill. Its end faces are no
/// support of its band.
#[test]
fn review_a_corner_the_request_rounds_off_is_no_overlap() {
    let mut failures = Vec::new();
    for (what, z) in [("short block", (0.2, 0.8)), ("through block", (0.0, 1.0)), ("past both caps", (-0.5, 1.5))] {
        let (doc, l, qs) = scene("review-rounded-off", &[Piece::Prism(square(1.05, 1.6), z)]);
        let q = qs[0];
        let (doc, asm) = assemble(doc, &[l, q]);
        let crease = edge_named(&doc, asm, [1.0, 1.0, 0.0], [1.0, 1.0, 1.0]);
        let corner = edge_named(&doc, asm, [1.05, 1.05, z.0], [1.05, 1.05, z.1]);
        let (only, f0) = insert(
            doc.clone(),
            Node::Fillet { radius: len(0.2), selection: Operand::select(asm, vec![crease.clone()]) },
        );
        eprintln!("{what}: crease alone: {:?}", says(&only, f0));
        let (both, f) = insert(
            doc.clone(),
            Node::Fillet { radius: len(0.2), selection: Operand::select(asm, vec![crease, corner]) },
        );
        let s = says(&both, f);
        eprintln!("{what}: both: {s:?}");
        // The reference: each filleted alone, then assembled.
        let e1 = edge_named(&doc, l, [1.0, 1.0, 0.0], [1.0, 1.0, 1.0]);
        let (r, fl) = fillet(doc.clone(), l, e1, 0.2);
        let e2 = edge_named(&r, q, [1.05, 1.05, z.0], [1.05, 1.05, z.1]);
        let (r, fq) = fillet(r, q, e2, 0.2);
        let (r, asm2) = assemble(r, &[fl, fq]);
        let reference = says(&r, asm2);
        eprintln!("{what}: reference: {reference:?}");
        if s.own.len() != reference.interference {
            failures.push(format!(
                "{what}: the one request says {} overlap(s), the two fillets assembled say {}",
                s.own.len(),
                reference.interference
            ));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// A pocket whose floor rim is rounded, and a block standing in a corner of
/// it, 0.03 off the floor and the two walls.
#[test]
fn review_a_pocket_rim_reaching_a_block_in_its_corner() {
    for (what, hi, top) in [("a block in the corner", 1.3, 1.6), ("a cube buried in the corner patch", 1.08, 1.08)] {
        let doc = ProfileDoc::empty_derived("review-pocket", Tol::witness());
        let (doc, base) = block(doc, (0.0, 4.0), (0.0, 4.0), 2.0);
        let (doc, base) = stand(doc, base);
        let (doc, tool) = block_on(doc, base, (1.0, 3.0), (1.0, 3.0), 1.0, 1.5);
        let (doc, pocket) = boolean(doc, '−', base.into(), tool);
        let (doc, q) = block_on(doc, base, (1.03, hi), (1.03, hi), 1.03, top - 1.03);
        let (doc, asm) = assemble(doc, &[pocket, q]);
        let c = [[1.0, 1.0], [3.0, 1.0], [3.0, 3.0], [1.0, 3.0]];
        let floor: Vec<StableName> = (0..4)
            .map(|k| {
                let (a, b) = (c[k], c[(k + 1) % 4]);
                edge_named(&doc, asm, [a[0], a[1], 1.0], [b[0], b[1], 1.0])
            })
            .collect();
        let walls: Vec<StableName> = (0..4)
            .map(|k| edge_named(&doc, asm, [c[k][0], c[k][1], 1.0], [c[k][0], c[k][1], 2.0]))
            .collect();
        for (which, edges) in [
            ("one floor edge", vec![floor[0].clone()]),
            ("the floor rim", floor.clone()),
            ("the floor rim and the walls' edges", floor.iter().chain(&walls).cloned().collect()),
        ] {
            let (d, f) = insert(
                doc.clone(),
                Node::Fillet { radius: len(0.25), selection: Operand::select(asm, edges) },
            );
            eprintln!("{what}, {which}: {:?}", says(&d, f));
        }
    }
}

/// The name of `node`'s face whose every vertex satisfies `on`.
fn face_named(doc: &ProfileDoc, node: RecipeNodeId, on: impl Fn(Point3<f64>) -> bool) -> StableName {
    let ev = crate::blocks::run(doc);
    let body = fixture::in_space(framed(&ev, node, 0));
    let at = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
    fixture::table(&ev, node)
        .iter()
        .find_map(|(n, entry)| match entry {
            Entry::Unique(r) => match r.key {
                EntityKey::Face(f) => {
                    let face = body.face(f)?;
                    let all = face.loops().all(|(_, l, _)| match l.boundary {
                        topo::LoopBoundary::Cycle { first } => body
                            .loop_cycle(first)
                            .unwrap()
                            .into_iter()
                            .all(|he| on(at(body.get_half_edge(he).unwrap().start))),
                        _ => false,
                    });
                    all.then(|| n.clone())
                }
                _ => None,
            },
            Entry::Tied(_) => None,
        })
        .expect("a face named there")
}

/// A draft over an assembly that leans a wall of one block into the other,
/// which stood 0.05 clear: what is said of the material the draft added.
#[test]
fn review_a_draft_leaning_a_wall_into_the_other_piece() {
    use editor_core::pose::{PoseRole, RoleRead};
    let doc = ProfileDoc::empty_derived("review-draft", Tol::witness());
    let (doc, a) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
    let (doc, a) = stand(doc, a);
    let (doc, b) = block_on(doc, a, (1.05, 2.0), (0.0, 1.0), 0.0, 1.0);
    let (doc, asm) = assemble(doc, &[a, b]);
    eprintln!("before: {:?}", says(&doc, asm));
    let wall = face_named(&doc, asm, |p| (p.x - 1.0).abs() < 1e-12);
    for angle in [-10.0_f64, 10.0] {
        let read = Operand::output(asm, 0);
        let level = |z| fixture::plane_on(&doc, read.clone(), [0.0, 0.0, z], [0.0, 0.0, 1.0]);
        let node = Node::draft(
            read.clone(),
            vec![wall.clone()],
            level(0.0),
            RoleRead::through(level(0.0).read, PoseRole::Normal),
            fixture::ang(angle.to_radians()),
        );
        let (d, n) = insert(doc.clone(), node);
        eprintln!("draft {angle}: refusal {:?}", refusal(&crate::blocks::run(&d), n));
        eprintln!("draft {angle}: {:?}", says(&d, n));
    }
}

/// What a node says at f64 alone: whether it built, its own interference
/// findings and the undecided ones.
/// `unread` counts the blend's own undecided reach, `other` every other at-rest line.
fn says_f64(doc: &ProfileDoc, id: RecipeNodeId) -> (Option<String>, usize, usize, usize, usize) {
    let product = doc
        .apply(
            &editor_core::DocEdit::SetProduct {
                product: Some(Operand::Output { node: id, port: 0 }),
            },
            Tol::witness(),
        )
        .unwrap()
        .doc;
    let subject = editor_core::FindingSubject::Census {
        read: product.output(id, 0).expect("an output"),
    };
    let ev = crate::blocks::run(&product);
    let refused = refusal(&ev, id);
    if refused.is_some() {
        return (refused, 0, 0, 0, 0);
    }
    let findings = fixture::at_rest(&product, &ev).unwrap_or_else(|e| panic!("the check runs: {e}"));
    let (mut own, mut all, mut unread, mut other) = (0, 0, 0, 0);
    for f in &findings {
        match &f.evidence {
            editor_core::CheckEvidence::Interference { .. } => {
                all += 1;
                if f.subject == subject {
                    own += 1;
                }
            }
            editor_core::CheckEvidence::AtRest { .. } => {
                if f.to_string().contains("the blend adds") {
                    unread += 1;
                } else {
                    other += 1;
                }
            }
            _ => {}
        }
    }
    (refused, own, all, unread, other)
}

struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 11) as f64) / ((1u64 << 53) as f64)
    }
    /// A value in `lo..hi` on a grid of 0.001.
    fn in_(&mut self, lo: f64, hi: f64) -> f64 {
        ((lo + (hi - lo) * self.next()) * 1000.0).round() / 1000.0
    }
}

/// **Random blocks beside the L's crease, against an oracle of sampled
/// points.** The fill of the crease at 0.5 is the points of `[1, 1.5]²`
/// outside the disc of radius 0.5 about `(1.5, 1.5)`, between z 0 and 1. The
/// second piece is a rectangle turned about z, between two heights. Where
/// sampled points lie in both by a margin, the fillet must say an overlap of
/// its own or say it undecided; where none lies within a margin of both, it
/// must say no overlap.
#[test]
fn review_random_blocks_against_sampled_points() {
    let seed: u64 = std::env::var("REVIEW_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(11151);
    let n: usize = std::env::var("REVIEW_N").ok().and_then(|s| s.parse().ok()).unwrap_or(40);
    let mut rng = Lcg(seed);
    let fill = |x: f64, y: f64, m: f64| {
        x > 1.0 + m && y > 1.0 + m && x < 1.5 - m && y < 1.5 - m && (x - 1.5).hypot(y - 1.5) > 0.5 + m
    };
    let (mut sure_in, mut sure_out, mut skipped) = (0, 0, 0);
    let mut wrong: Vec<String> = Vec::new();
    let (mut certain, mut undecided_in, mut undecided_out) = (0, 0, 0);
    for k in 0..n {
        let turned = rng.next() < 0.5;
        let theta = if turned { rng.in_(0.0, 1.5) } else { 0.0 };
        let (cx, cy) = (rng.in_(1.0, 1.75), rng.in_(1.0, 1.75));
        let (hx, hy) = (rng.in_(0.02, 0.3), rng.in_(0.02, 0.3));
        let z0 = rng.in_(-0.4, 0.95);
        let z1 = z0 + rng.in_(0.05, 1.6);
        let (c, s) = (theta.cos(), theta.sin());
        let world = |u: f64, v: f64| (cx + c * u - s * v, cy + s * u + c * v);
        let local = |x: f64, y: f64| ((x - cx) * c + (y - cy) * s, -(x - cx) * s + (y - cy) * c);
        let inq = |x: f64, y: f64, m: f64| {
            let (u, v) = local(x, y);
            u.abs() < hx - m && v.abs() < hy - m
        };
        let ring = vec![world(-hx, -hy), world(hx, -hy), world(hx, hy), world(-hx, hy)];
        let zlap = z1.min(1.0) - z0.max(0.0);
        // Samples: the fill's box on a grid of 0.004, and the rectangle's own.
        let mut pts: Vec<(f64, f64)> = Vec::new();
        for i in 0..=135 {
            for j in 0..=135 {
                pts.push((0.98 + 0.004 * f64::from(i), 0.98 + 0.004 * f64::from(j)));
            }
        }
        for i in 0..=80 {
            for j in 0..=80 {
                let (u, v) = (hx * (f64::from(i) / 40.0 - 1.0), hy * (f64::from(j) / 40.0 - 1.0));
                pts.push(world(u * 0.98, v * 0.98));
            }
        }
        let d = 2e-3;
        let deep = zlap > d && pts.iter().any(|&(x, y)| fill(x, y, d) && inq(x, y, d));
        let near = zlap > -6e-3 && pts.iter().any(|&(x, y)| fill(x, y, -6e-3) && inq(x, y, -6e-3));
        let (doc, l, qs) = scene("review-random", &[Piece::Prism(ring.clone(), (z0, z1))]);
        let (doc, asm) = assemble(doc, &[l, qs[0]]);
        let corner = edge_named(&doc, asm, [1.0, 1.0, 0.0], [1.0, 1.0, 1.0]);
        let (doc, f) = fillet(doc, asm, corner, 0.5);
        let (refused, own, all, unread, other) = says_f64(&doc, f);
        let scene_said = format!(
            "#{k} theta {theta} c ({cx}, {cy}) h ({hx}, {hy}) z ({z0}, {z1}): refused {refused:?} own {own} all {all} unread {unread} other {other} (oracle deep {deep} near {near})"
        );
        eprintln!("{scene_said}");
        if refused.is_some() {
            wrong.push(format!("REFUSED {scene_said}"));
            continue;
        }
        if std::env::var("REVIEW_INTERVAL").is_ok() {
            let product = doc
                .apply(
                    &editor_core::DocEdit::SetProduct {
                        product: Some(Operand::Output { node: f, port: 0 }),
                    },
                    Tol::witness(),
                )
                .unwrap()
                .doc;
            let subject = editor_core::FindingSubject::Census {
                read: product.output(f, 0).expect("an output"),
            };
            let evi = crate::corpus::eval::<Interval>(&product);
            let refused_i = refusal(&evi, f);
            let (mut own_i, mut unread_i) = (0, 0);
            if refused_i.is_none() {
                for c in fixture::at_rest(&product, &evi).unwrap_or_else(|e| panic!("the check runs at Interval: {e}")) {
                    match &c.evidence {
                        editor_core::CheckEvidence::Interference { .. } if c.subject == subject => own_i += 1,
                        editor_core::CheckEvidence::AtRest { .. } if c.to_string().contains("the blend adds") => unread_i += 1,
                        _ => {}
                    }
                }
            }
            if refused_i.is_some() || own_i != own || unread_i != unread {
                wrong.push(format!(
                    "INTERVAL DIFFERS (refused {refused_i:?} own {own_i} unread {unread_i}) {scene_said}"
                ));
            }
        }
        if deep {
            sure_in += 1;
            if own > 0 {
                certain += 1;
            } else if unread > 0 {
                undecided_in += 1;
            } else if other > 0 {
                wrong.push(format!("SAID ONLY BY ANOTHER LINE {scene_said}"));
            } else {
                wrong.push(format!("SILENT {scene_said}"));
            }
            if own > 1 {
                wrong.push(format!("TWICE {scene_said}"));
            }
        } else if !near {
            sure_out += 1;
            if own > 0 {
                wrong.push(format!("FALSE OVERLAP {scene_said}"));
            } else if unread > 0 {
                undecided_out += 1;
            }
        } else {
            skipped += 1;
        }
    }
    eprintln!(
        "seed {seed}: {sure_in} overlapping ({certain} said certain, {undecided_in} undecided), {sure_out} clear ({undecided_out} said undecided), {skipped} too close to call"
    );
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Pieces flush on the L's legs, in the fill.
#[test]
fn review_pieces_flush_on_the_legs() {
    let mut failures = Vec::new();
    let through = (0.0, 1.0);
    for (what, ring, z) in [
        ("flush on both legs", square(1.0, 1.2), through),
        ("flush on one leg", boxy((1.0, 1.2), (1.1, 1.3)), through),
        ("flush on one leg, short", boxy((1.0, 1.2), (1.1, 1.3)), (0.3, 0.7)),
    ] {
        let (doc, l, qs) = scene("review-flush", &[Piece::Prism(ring, z)]);
        let base = doc.clone();
        let (doc, asm) = assemble(doc, &[l, qs[0]]);
        eprintln!("{what}: the ⊔: refusal {:?}", refusal(&crate::blocks::run(&doc), asm));
        eprintln!("{what}: the ⊔: {:?}", says(&doc, asm));
        let corner = edge_named(&doc, asm, [1.0, 1.0, 0.0], [1.0, 1.0, 1.0]);
        let (doc, f) = fillet(doc, asm, corner, 0.5);
        let refused = refusal(&crate::blocks::run(&doc), f);
        eprintln!("{what}: fillet: refusal {refused:?}");
        if let Some(why) = refused {
            failures.push(format!("{what}: the fillet of the assembly refuses ({why}), where the L filleted alone and then assembled builds"));
        }
        eprintln!("{what}: fillet: {:?}", says(&doc, f));
        let (r, fl) = fillet(base.clone(), l, edge_named(&base, l, [1.0, 1.0, 0.0], [1.0, 1.0, 1.0]), 0.5);
        let (r, asm2) = assemble(r, &[fl, qs[0]]);
        eprintln!("{what}: reference: refusal {:?}", refusal(&crate::blocks::run(&r), asm2));
        eprintln!("{what}: reference: {:?}", says(&r, asm2));
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// A blend that takes material off, beside a piece that touches the edge it
/// takes: the bar `x`'s top edge at y 0.5 rounded or chamfered at 0.2, with a
/// block resting over that edge, lying along it, or flush on the wall below
/// it. Printed beside the reference, the bar blended alone and then
/// assembled.
#[test]
fn review_convex_blends_beside_touching_pieces() {
    let mut failures = Vec::new();
    for (what, y, z0, dz) in [
        ("resting over the edge", (0.0, 1.0), 1.0, 0.5),
        ("lying along the edge", (0.5, 1.5), 1.0, 0.5),
        ("flush on the wall up to the edge", (0.5, 1.5), 0.5, 0.5),
        ("flush on the wall past the edge", (0.5, 1.5), 0.5, 1.0),
        ("through the edge", (0.3, 0.7), 0.8, 0.4),
    ] {
        for chamfer in [false, true] {
            let doc = ProfileDoc::empty_derived("review-convex", Tol::witness());
            let (doc, x) = block(doc, (-2.0, 2.0), (-0.5, 0.5), 1.0);
            let (doc, x) = stand(doc, x);
            let (doc, q) = block_on(doc, x, (-0.5, 0.5), y, z0, dz);
            let (doc, asm) = assemble(doc, &[x, q]);
            let before = says(&doc, asm);
            let blend = |doc: ProfileDoc, of: RecipeNodeId| {
                let edge = edge_named(&doc, of, [-2.0, 0.5, 1.0], [2.0, 0.5, 1.0]);
                let selection = Operand::select(of, vec![edge]);
                if chamfer {
                    insert(doc, Node::Chamfer { distance: len(0.2), selection })
                } else {
                    insert(doc, Node::Fillet { radius: len(0.2), selection })
                }
            };
            let (d, f) = blend(doc.clone(), asm);
            let refused = refusal(&crate::blocks::run(&d), f);
            let s = says(&d, f);
            let (r, fx) = blend(doc.clone(), x);
            let (r, asm2) = assemble(r, &[fx, q]);
            let reference = says(&r, asm2);
            eprintln!("=== {what}, chamfer {chamfer}\n  before: {before:?}  blend(p ⊔ q): refusal {refused:?} {s:?}  blend(p) ⊔ q: {reference:?}");
            if refused.is_some() {
                failures.push(format!("{what}, chamfer {chamfer}: refused {refused:?}"));
            } else if !s.own.is_empty() {
                failures.push(format!("{what}, chamfer {chamfer}: a blend that takes material off says an overlap of its own"));
            } else if s.interference + before.interference != reference.interference {
                // The reference document holds the first ⊔ too, with its findings.
                failures.push(format!(
                    "{what}, chamfer {chamfer}: {} overlap(s), the reference {} less the first ⊔'s {}",
                    s.interference, reference.interference, before.interference
                ));
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// The square `[lo, hi]²` (the suite's own, where it has one).
fn square(lo: f64, hi: f64) -> Vec<(f64, f64)> {
    vec![(lo, lo), (hi, lo), (hi, hi), (lo, hi)]
}

/// A block whose corner lies exactly on the fill's arc, at `(1.2, 1.1)`, 0.5
/// from `(1.5, 1.5)`: standing on the far side of the arc it only touches the
/// fill, and standing on the near side it lies in it.
#[test]
fn review_a_piece_that_only_touches_the_arc() {
    let mut failures = Vec::new();
    for (what, ring, overlaps) in [
        ("touching from beyond the arc", boxy((1.2, 1.5), (1.1, 1.4)), false),
        ("in the fill, a corner on the arc", boxy((1.05, 1.2), (1.02, 1.1)), true),
    ] {
        let got = both_ways("review-touch", &[Piece::Prism(ring, (0.2, 0.8))], 0.5, false);
        show(what, &got);
        let (f, a) = got;
        if f.own.len() != usize::from(overlaps) || f.own_interval != usize::from(overlaps) {
            failures.push(format!(
                "{what}: {} overlap(s) of its own ({} at Interval), {} undecided; the reference says {}",
                f.own.len(),
                f.own_interval,
                f.unread.len(),
                a.interference
            ));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// Confirming review: the tall slab across the L's corner, running on far
/// below and out one side of it, that the kernel's own probe finds unsaid.
#[test]
fn confirm_a_tall_slab_across_the_corner_is_said() {
    let mut bad = Vec::new();
    for (lo, hi) in [(-0.6, 0.6), (-0.6, 3.0), (-3.0, 0.6), (-2.0, 2.0)] {
        for z in [(0.25, 0.75), (-0.5, 1.5), (-3.0, 1.2), (-0.2, 4.0)] {
            let s = 0.5f64.sqrt();
            let o: Vec<(f64, f64)> = [(lo, 0.1), (hi, 0.1), (hi, 0.15), (lo, 0.15)]
                .map(|(u, n): (f64, f64)| (1.0 + (n + u) * s, 1.0 + (n - u) * s))
                .to_vec();
            let o: Vec<_> = o.into_iter().rev().collect();
            let (doc, l) = ell(ProfileDoc::empty_derived("tall-slab", Tol::witness()));
            let (doc, q) = piece_on(doc, l, vec![o], z);
            let members = Bodies::spelled(vec![l.into(), q.into()]);
            let (doc, asm) = insert(doc, Node::Assemble { members });
            let corner = edge_named(&doc, asm, [1.0, 1.0, 0.0], [1.0, 1.0, 1.0]);
            for round in [true, false] {
                let (doc, f) = blended(doc.clone(), asm, vec![corner.clone()], 0.5, round);
                let told = told_at_both(&doc, f);
                println!("SLAB u ({lo}, {hi}) z {z:?} round {round}: (overlaps, undecided) at f64, Interval {told:?}");
                if told.iter().any(|t| *t == (0, 0)) {
                    bad.push(format!("u ({lo}, {hi}) z {z:?} round {round}: {told:?}"));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}
