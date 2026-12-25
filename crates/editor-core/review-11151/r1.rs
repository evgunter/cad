//! Probes of a blend over an assembly whose added material reaches another
//! piece: DESIGN `[operations.operators]`, `fillet(p ⊔ q) = fillet(p) ⊔ q`.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::print_stdout
)]

use crate::fixture::{self, insert, len};
use editor_core::{
    Bodies, BodyRead, CheckEvidence, Evaluation, Node, Operand, ProfileDoc, RecipeNodeId,
    StableName, names::EntityKey, names::Entry,
};
use geom_core::{Interval, Point3, Tol};

type Pt = (f64, f64);

fn doc(name: &str) -> ProfileDoc {
    ProfileDoc::empty_derived(name, Tol::witness())
}

/// A prism over `rings` (the first outer) in the world, or in `on`'s space
/// from height `z.0` to `z.1`.
fn prism(
    doc: ProfileDoc,
    on: Option<RecipeNodeId>,
    rings: Vec<Vec<Pt>>,
    z: Pt,
) -> (ProfileDoc, RecipeNodeId) {
    let (doc, p) = insert(doc, Node::Profile(fixture::desc(rings)));
    let (doc, b) = insert(
        doc,
        Node::Extrude {
            profile: p.into(),
            distance: len(z.1 - z.0),
            slide: editor_core::straight(),
        },
    );
    match on {
        None => {
            assert_eq!(z.0, 0.0);
            let read = fixture::body_read(&doc, b.into());
            insert(doc, fixture::stood(BodyRead::plain(read)))
        }
        Some(on) => fixture::slid(doc, on, b, [0.0, 0.0, z.0]),
    }
}

fn assemble(doc: ProfileDoc, of: &[RecipeNodeId]) -> (ProfileDoc, RecipeNodeId) {
    let members = Bodies::spelled(of.iter().map(|&m| m.into()).collect());
    insert(doc, Node::Assemble { members })
}

fn bx(x: Pt, y: Pt) -> Vec<Pt> {
    vec![(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)]
}

/// The L with its concave edge at `(1, 1)`, moved by `d`.
fn ell_at(d: Pt) -> Vec<Pt> {
    [(0., 0.), (2., 0.), (2., 1.), (1., 1.), (1., 2.), (0., 2.)]
        .map(|(x, y)| (x + d.0, y + d.1))
        .to_vec()
}

/// The L pointing the other way about `(1, 1)`: concave edge at `c`,
/// free side towards -x, -y.
fn ell_facing(c: Pt) -> Vec<Pt> {
    [
        (1., 1.),
        (-1., 1.),
        (-1., 0.),
        (0., 0.),
        (0., -1.),
        (1., -1.),
    ]
    .map(|(x, y)| (x + c.0, y + c.1))
    .to_vec()
}

fn body_of<T: geom_core::Decide + topo::AtRestPolicy>(
    ev: &Evaluation<T>,
    id: RecipeNodeId,
) -> &editor_core::Framed<T> {
    ev.value(id)
        .and_then(|v| v.payload.output_body(0).ok())
        .unwrap_or_else(|| panic!("{id:?} holds no body"))
}

/// The names of the edges of `node` whose two ends both satisfy `on`.
fn edges(
    doc: &ProfileDoc,
    node: RecipeNodeId,
    on: impl Fn(Point3<f64>) -> bool,
) -> Vec<StableName> {
    let ev = crate::blocks::run(doc);
    let body = fixture::in_space(body_of(&ev, node));
    let at = |v| on(*body.get_point(body.get_vertex(v).unwrap().point).unwrap());
    fixture::table(&ev, node)
        .iter()
        .filter_map(|(n, entry)| match entry {
            Entry::Unique(r) => match r.key {
                EntityKey::Edge(e) => {
                    let (a, b) = body.edge_vertices(e).unwrap();
                    (at(a) && at(b)).then(|| n.clone())
                }
                _ => None,
            },
            Entry::Tied(_) => None,
        })
        .collect()
}

/// The upright edge of `node` at `(x, y)`, over any height within `z`.
fn upright(doc: &ProfileDoc, node: RecipeNodeId, (x, y): Pt, z: Pt) -> Vec<StableName> {
    let found = edges(doc, node, |p| {
        (p.x - x).abs() < 1e-12
            && (p.y - y).abs() < 1e-12
            && (z.0 - 1e-9..=z.1 + 1e-9).contains(&p.z)
    });
    assert_eq!(found.len(), 1, "one upright edge at {x} {y}: {found:?}");
    found
}

/// The upright edges of `asm` at `(x, y)` that are `piece`'s.
fn own_upright(
    doc: &ProfileDoc,
    asm: RecipeNodeId,
    piece: RecipeNodeId,
    (x, y): Pt,
) -> Vec<StableName> {
    let read = format!("read: {:?}", doc.output(piece, 0).unwrap());
    let found: Vec<_> = edges(doc, asm, |p| {
        (p.x - x).abs() < 1e-12 && (p.y - y).abs() < 1e-12
    })
    .into_iter()
    .filter(|n| format!("{n:?}").contains(&read))
    .collect();
    assert_eq!(found.len(), 1, "{found:?}");
    found
}

fn blend(
    doc: ProfileDoc,
    of: RecipeNodeId,
    e: Vec<StableName>,
    r: f64,
    round: bool,
) -> (ProfileDoc, RecipeNodeId) {
    let selection = Operand::select(of, e);
    let node = if round {
        Node::Fillet {
            radius: len(r),
            selection,
        }
    } else {
        Node::Chamfer {
            distance: len(r),
            selection,
        }
    };
    insert(doc, node)
}

/// What the checks say at a blend's own output.
#[derive(Debug, Default)]
struct Said {
    refused: Option<String>,
    /// The two faces of each added overlap.
    added: Vec<String>,
    undecided: Vec<String>,
    /// Interference over anything else.
    elsewhere: usize,
    touches: usize,
}

impl Said {
    fn word(&self) -> String {
        match &self.refused {
            Some(why) => format!("REFUSED {}", &why[..why.len().min(160)]),
            None => format!(
                "added {} undecided {} elsewhere {} touches {}",
                self.added.len(),
                self.undecided.len(),
                self.elsewhere,
                self.touches
            ),
        }
    }
}

fn said_at<T>(doc: &ProfileDoc, ev: &Evaluation<T>, f: RecipeNodeId) -> Said
where
    T: topo::CertifiedPolicy
        + editor_core::checks::at_rest::LocalizeLane
        + geom_core::CertifiedBounds,
{
    let mut out = Said::default();
    if let Some(why) = fixture::own_failure(ev, f) {
        out.refused = Some(format!("{:?}", why.kind));
        return out;
    }
    let own = editor_core::FindingSubject::Census {
        read: doc.output(f, 0).expect("an output"),
    };
    for c in fixture::at_rest(doc, ev).unwrap_or_else(|e| panic!("checks: {e}")) {
        match &c.evidence {
            // Read by its spelling, so that this file runs at a commit that
            // has no such overlap too.
            CheckEvidence::Interference { finding } => {
                let spelled = format!("{:?}", finding.overlap);
                if c.subject == own && spelled.starts_with("Added") {
                    out.added.push(spelled);
                } else {
                    out.elsewhere += 1;
                }
            }
            CheckEvidence::AtRest { evidence } if c.subject == own => {
                out.undecided.push(format!("{evidence:?}"));
            }
            _ => {}
        }
    }
    let v = ev.value(f).expect("a value");
    out.touches = v.contacts().rows().len();
    out
}

/// What is said at f64, printed beside what is said at Interval.
fn say(what: &str, doc: &ProfileDoc, f: RecipeNodeId) -> Said {
    let at = said_at(doc, &crate::blocks::run(doc), f);
    let iv = said_at(doc, &crate::corpus::eval::<Interval>(doc), f);
    println!(
        "PROBE {what}\n   f64      {}\n   Interval {}",
        at.word(),
        iv.word()
    );
    for a in &at.added {
        println!("   added {a}");
    }
    for u in &at.undecided {
        println!("   undecided {}", &u[..u.len().min(260)]);
    }
    at
}

/// The L and one piece over `rings`, its concave edge blended.
fn beside(what: &str, rings: Vec<Vec<Pt>>, z: Pt, round: bool) -> Said {
    let (d, l) = prism(doc("beside"), None, vec![ell_at((0., 0.))], (0., 1.));
    let (d, q) = prism(d, Some(l), rings, z);
    let (d, asm) = assemble(d, &[l, q]);
    let e = own_upright(&d, asm, l, (1., 1.));
    // `fillet(p) ⊔ q`, whose own findings are what the rule asks for.
    let (dd, fp) = blend(d.clone(), l, upright(&d, l, (1., 1.), (0., 1.)), 0.5, round);
    let (dd, direct) = assemble(dd, &[fp, q]);
    let (d, f) = blend(d, asm, e, 0.5, round);
    let got = say(&format!("{what} round {round}"), &d, f);
    let rule = said_at(&dd, &crate::blocks::run(&dd), direct);
    println!("   blended first {}", rule.word());
    got
}

/// Every scene printed: what the blend of the L says of one other piece.
#[test]
fn survey_of_one_piece() {
    for round in [true, false] {
        for (what, rings, z) in [
            (
                "flush in the corner, holding the fill",
                vec![bx((1., 2.), (1., 2.))],
                (0., 1.),
            ),
            (
                "flush in the corner, taller",
                vec![bx((1., 2.), (1., 2.))],
                (-0.5, 1.5),
            ),
            (
                "flush in the corner, small",
                vec![bx((1., 1.05), (1., 1.05))],
                (0.2, 0.8),
            ),
            (
                "flush on one support in the fill",
                vec![bx((1.05, 1.2), (1., 1.1))],
                (0.2, 0.8),
            ),
            (
                "butted on the end cap, over all",
                vec![bx((0., 2.), (0., 2.))],
                (1., 2.),
            ),
            (
                "butted on the end cap, over the fill only",
                vec![bx((0.9, 1.4), (0.9, 1.4))],
                (1., 2.),
            ),
            (
                "clear of the end cap",
                vec![bx((0., 2.), (0., 2.))],
                (1.001, 2.),
            ),
            (
                "a hair into the end cap",
                vec![bx((1.05, 1.1), (1.05, 1.1))],
                (0.999, 2.),
            ),
            (
                "a thin plate across",
                vec![bx((0.5, 2.5), (0.5, 2.5))],
                (0.5, 0.501),
            ),
            (
                "a ring round the fill",
                vec![bx((-1., 4.), (-1., 4.)), bx((0.5, 1.9), (0.5, 1.9))],
                (0.2, 0.8),
            ),
            (
                "on support, off the fill",
                vec![bx((1.6, 1.9), (1., 1.3))],
                (0.2, 0.8),
            ),
            (
                "on support, at the trimline",
                vec![bx((1.5, 1.9), (1., 1.3))],
                (0.2, 0.8),
            ),
            ("under a leg", vec![bx((0., 2.), (-1., 0.))], (0., 1.)),
        ] {
            beside(what, rings, z, round);
        }
    }
}

/// **Two pieces, each filled by a band of the one request, each fill in a
/// third piece**: `fillet(p1) ⊔ fillet(p2) ⊔ q` overlaps twice, `p1`–`q` and
/// `p2`–`q`. Red where what one band reaches in `q` stands for what the
/// other does.
#[test]
fn two_filled_pieces_each_say_their_overlap_with_a_third() {
    let mut missed = Vec::new();
    for round in [true, false] {
        let (d, a) = prism(doc("two-into-one"), None, vec![ell_at((0., 0.))], (0., 1.));
        let (d, b) = prism(d, Some(a), vec![ell_facing((3., 3.))], (0., 1.));
        let across = vec![(1.05, 1.1), (1.1, 1.05), (2.95, 2.9), (2.9, 2.95)];
        let (d, q) = prism(d, Some(a), vec![across], (0.25, 0.75));
        let (d, asm) = assemble(d, &[a, b, q]);
        let one = upright(&d, asm, (1., 1.), (0., 1.));
        let two = upright(&d, asm, (3., 3.), (0., 1.));
        let (da, f) = blend(d.clone(), asm, one.clone(), 0.5, round);
        assert_eq!(
            say(&format!("the first alone, round {round}"), &da, f)
                .added
                .len(),
            1
        );
        let (db, f) = blend(d.clone(), asm, two.clone(), 0.5, round);
        assert_eq!(
            say(&format!("the second alone, round {round}"), &db, f)
                .added
                .len(),
            1
        );
        let (d, f) = blend(d, asm, [one, two].concat(), 0.5, round);
        let both = say(&format!("both in one request, round {round}"), &d, f);
        if both.added.len() != 2 {
            missed.push(format!("round {round}: {}", both.word()));
        }
    }
    assert!(
        missed.is_empty(),
        "p1–q and p2–q are two overlaps: {missed:?}"
    );
}

/// The other piece's corner lies in the fill, and the same request rounds
/// that corner off, clear of the fill.
#[test]
fn a_corner_that_the_request_rounds_off_overlaps_nothing() {
    let mut wrong = Vec::new();
    for round in [true, false] {
        for z in [(0.25, 0.75), (-0.5, 1.5), (0.5, 1.5)] {
            let (d, l) = prism(doc("corner-taken"), None, vec![ell_at((0., 0.))], (0., 1.));
            // The arc is 0.207 out along the diagonal; the chamfer 0.25.
            let (d, q) = prism(d, Some(l), vec![bx((1.2, 2.5), (1.2, 2.5))], z);
            let (d, asm) = assemble(d, &[l, q]);
            let mut e = upright(&d, asm, (1., 1.), (0., 1.));
            e.extend(upright(&d, asm, (1.2, 1.2), z));
            let r = if round { 0.7 } else { 0.5 };
            let (d, f) = blend(d, asm, e, r, round);
            let got = say(&format!("a corner rounded off {z:?} round {round}"), &d, f);
            assert!(got.refused.is_none(), "{got:?}");
            if !got.added.is_empty() {
                wrong.push(format!("{z:?} round {round}: {}", got.word()));
            }
        }
    }
    assert!(wrong.is_empty(), "nothing overlaps: {wrong:?}");
}

/// A linear congruential stream over `[0, 1)`.
struct Rng(u64);
impl Rng {
    fn unit(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn within(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.unit()
    }
}

/// A box turned in space: its columns, middle and half sizes.
struct Turned {
    axes: [[f64; 3]; 3],
    mid: [f64; 3],
    half: [f64; 3],
    /// A round bar of radius `half[0]` about its own z, not a box.
    bar: bool,
}

impl Turned {
    fn random(rng: &mut Rng, mid: [f64; 3], small: bool, straight: bool) -> Self {
        let (a, b, c) = if straight {
            (0.0, 0.0, 0.0)
        } else {
            (rng.within(0., 6.), rng.within(0., 6.), rng.within(0., 6.))
        };
        let z = |t: f64| {
            [
                [t.cos(), t.sin(), 0.],
                [-t.sin(), t.cos(), 0.],
                [0., 0., 1.],
            ]
        };
        let x = |t: f64| {
            [
                [1., 0., 0.],
                [0., t.cos(), t.sin()],
                [0., -t.sin(), t.cos()],
            ]
        };
        // Column-major products.
        let mul = |m: [[f64; 3]; 3], n: [[f64; 3]; 3]| -> [[f64; 3]; 3] {
            core::array::from_fn(|j| {
                core::array::from_fn(|i| (0..3).map(|k| m[k][i] * n[j][k]).sum())
            })
        };
        let axes = mul(mul(z(a), x(b)), z(c));
        let (lo, hi) = if small { (0.01, 0.08) } else { (0.02, 0.9) };
        Self {
            axes,
            mid,
            half: core::array::from_fn(|_| rng.within(lo, hi)),
            bar: false,
        }
    }

    /// How far outside `p` stands (≤ 0 inside), a bound from below.
    fn off(&self, p: [f64; 3]) -> f64 {
        if self.bar {
            let c: [f64; 3] = core::array::from_fn(|j| {
                (0..3).map(|i| (p[i] - self.mid[i]) * self.axes[j][i]).sum()
            });
            return (c[0].hypot(c[1]) - self.half[0]).max(c[2].abs() - self.half[2]);
        }
        (0..3)
            .map(|j| {
                let along: f64 = (0..3).map(|i| (p[i] - self.mid[i]) * self.axes[j][i]).sum();
                along.abs() - self.half[j]
            })
            .fold(f64::MIN, f64::max)
    }

    fn insert(&self, doc: ProfileDoc, on: RecipeNodeId) -> (ProfileDoc, RecipeNodeId) {
        let [hx, hy, hz] = self.half;
        if self.bar {
            let translation = core::array::from_fn(|i| self.mid[i] - self.axes[2][i] * hz);
            let at = editor_core::Frame {
                columns: self.axes,
                translation,
            };
            return round_prism(doc, on, hx, &at, 2.0 * hz);
        }
        let (doc, p) = insert(
            doc,
            Node::Profile(fixture::desc(vec![bx((-hx, hx), (-hy, hy))])),
        );
        let (doc, b) = insert(
            doc,
            Node::Extrude {
                profile: p.into(),
                distance: len(2.0 * hz),
                slide: editor_core::straight(),
            },
        );
        let translation = core::array::from_fn(|i| self.mid[i] - self.axes[2][i] * hz);
        fixture::against(
            doc,
            on,
            b,
            &editor_core::Frame {
                columns: self.axes,
                translation,
            },
        )
    }
}

/// Which body is blended: the L's one edge, or a cube's notch with its
/// three edges at one corner.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Host {
    Ell,
    Notch,
    /// A post of radius 0.5 standing on a plate whose top is at 1, its foot
    /// rounded.
    Post,
}

/// How far `p` stands outside the material the blend adds (≤ 0 in it).
fn off_fill(host: Host, round: bool, r: f64, p: [f64; 3]) -> f64 {
    let [x, y, z] = p;
    match host {
        Host::Ell => {
            let (x, y) = (x - 1., y - 1.);
            let far = if round {
                if x < r && y < r {
                    r - (r - x).hypot(r - y)
                } else {
                    r - (r - x).max(0.).hypot((r - y).max(0.))
                }
            } else {
                (x + y - r) / 2f64.sqrt()
            };
            [-x, -y, far, z - 1., -z]
                .into_iter()
                .fold(f64::MIN, f64::max)
        }
        Host::Notch => {
            let q = [x - 1., y - 1., z - 1.];
            let d = q.map(|c| (r - c).max(0.));
            let far = r - (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
            [-q[0], -q[1], -q[2], far, x - 2., y - 2., z - 2.]
                .into_iter()
                .fold(f64::MIN, f64::max)
        }
        Host::Post => {
            let (out, up) = (x.hypot(y) - 0.5, z - 1.);
            let far = r - (r - out).max(0.).hypot((r - up).max(0.));
            [-out, -up, far].into_iter().fold(f64::MIN, f64::max)
        }
    }
}

/// A round bar of radius `r` and length `l` standing on `at`'s own xy.
fn round_prism(
    doc: ProfileDoc,
    on: RecipeNodeId,
    r: f64,
    at: &editor_core::Frame,
    l: f64,
) -> (ProfileDoc, RecipeNodeId) {
    let circle = editor_core::LoopProgram::circle_split(0.0, 0.0, r, 2, 0.0).expect("a circle");
    let (doc, c) = insert(
        doc,
        Node::Profile(editor_core::ProfileProgram {
            loops: vec![circle],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, b) = insert(
        doc,
        Node::Extrude {
            profile: c.into(),
            distance: len(l),
            slide: editor_core::straight(),
        },
    );
    fixture::against(doc, on, b, at)
}

fn hosted(name: &str, host: Host) -> (ProfileDoc, RecipeNodeId) {
    match host {
        Host::Ell => prism(doc(name), None, vec![ell_at((0., 0.))], (0., 1.)),
        Host::Notch => {
            let (d, cube) = prism(doc(name), None, vec![bx((0., 2.), (0., 2.))], (0., 2.));
            let (d, tool) = prism(d, Some(cube), vec![bx((1., 3.), (1., 3.))], (1., 3.));
            insert(
                d,
                Node::Subtract {
                    from: BodyRead::plain(cube),
                    tool: Bodies::spelled(vec![tool.into()]),
                },
            )
        }
        Host::Post => {
            let (d, plate) = prism(doc(name), None, vec![bx((-2., 2.), (-2., 2.))], (0., 1.));
            let (d, post) = round_prism(
                d,
                plate,
                0.5,
                &editor_core::Frame {
                    columns: [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]],
                    translation: [0., 0., 0.5],
                },
                2.0,
            );
            insert(
                d,
                Node::Union {
                    members: Bodies::spelled(vec![BodyRead::plain(plate), post.into()]),
                },
            )
        }
    }
}

fn creases(doc: &ProfileDoc, of: RecipeNodeId, host: Host) -> Vec<StableName> {
    match host {
        Host::Ell => upright(doc, of, (1., 1.), (0., 1.)),
        Host::Notch => {
            let found = edges(doc, of, |p| {
                let c = [p.x, p.y, p.z];
                let ones = c.iter().filter(|c| (*c - 1.).abs() < 1e-12).count();
                ones == 3 || (ones == 2 && c.iter().any(|c| (c - 2.).abs() < 1e-12))
            });
            assert_eq!(found.len(), 3, "{found:?}");
            found
        }
        Host::Post => {
            let found = edges(doc, of, |p| {
                (p.z - 1.).abs() < 1e-12 && (p.x.hypot(p.y) - 0.5).abs() < 1e-12
            });
            assert!(!found.is_empty());
            found
        }
    }
}

/// Random turned boxes about the fill, each answer against points sampled
/// in the fill: a sampled overlap is said or undecided, and a box that
/// stands clear says nothing.
#[test]
fn random_boxes_are_said_as_sampled_points_say() {
    let n: u64 = std::env::var("PROBE_N")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(6);
    let seed: u64 = std::env::var("PROBE_SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(1);
    let mut bad = Vec::new();
    for (host, round, bar) in [
        (Host::Ell, true, false),
        (Host::Ell, false, false),
        (Host::Notch, true, false),
        (Host::Post, true, false),
        (Host::Ell, false, true),
        (Host::Ell, true, true),
        (Host::Post, true, true),
    ] {
        // Certain, undecided, silent, by what the samples say: in, near, clear.
        let mut tally = [[0u32; 4]; 3];
        for k in 0..n {
            let mut rng = Rng(seed * 1_000_003 + k * 7919 + 17);
            for _ in 0..4 {
                rng.unit();
            }
            let r = if host == Host::Post { 0.3 } else { 0.5 };
            let turn = rng.within(0., 6.28);
            let from = rng.within(0.45, 0.9);
            let mid = core::array::from_fn(|i| {
                if host == Host::Post {
                    [from * turn.cos(), from * turn.sin(), rng.within(0.95, 1.4)][i]
                } else {
                    if host == Host::Ell && i == 2 {
                        rng.within(-0.3, 1.3)
                    } else {
                        rng.within(0.95, 1.5)
                    }
                }
            });
            let mut q = Turned::random(&mut rng, mid, k % 3 == 0, k % 4 == 3);
            q.bar = bar;
            let side = 60;
            let (zlo, zhi) = if host == Host::Ell {
                (0., 1.)
            } else {
                (1., 2.)
            };
            // The least, over the fill's points, of the lesser depth.
            let (mut deep, mut near) = (0.0f64, f64::MAX);
            for i in 0..side {
                for j in 0..side {
                    for l in 0..side {
                        let u = |c: usize| (c as f64 + 0.5) / side as f64;
                        let span = if host == Host::Ell { r } else { 1.0 };
                        let p = if host == Host::Post {
                            let (t, rho) = (u(l) * std::f64::consts::TAU, 0.5 + 0.3 * u(i));
                            [rho * t.cos(), rho * t.sin(), 1. + 0.3 * u(j)]
                        } else {
                            [1. + u(i) * span, 1. + u(j) * span, zlo + u(l) * (zhi - zlo)]
                        };
                        let f = off_fill(host, round, r, p);
                        if f > 0.0 {
                            continue;
                        }
                        let o = q.off(p);
                        deep = deep.min(o.max(f));
                        near = near.min(o);
                    }
                }
            }
            let what = if deep < -1e-4 {
                0
            } else if near > 0.03 {
                2
            } else {
                1
            };
            let (d, p) = hosted("fuzz", host);
            let (d, qn) = q.insert(d, p);
            let (d, asm) = assemble(d, &[p, qn]);
            let e = creases(&d, asm, host);
            // Not over the post: the check bounds the overlap of a torus and
            // a plane by a march that takes minutes.
            let (d, direct) = if host == Host::Post {
                (d, None)
            } else {
                let own = creases(&d, p, host);
                let (d, fp) = blend(d, p, own, r, round);
                let (d, direct) = assemble(d, &[fp, qn]);
                (d, Some(direct))
            };
            let (d, f) = blend(d, asm, e, r, round);
            let ev = crate::blocks::run(&d);
            let got = said_at(&d, &ev, f);
            if let (None, Some(direct)) = (&got.refused, direct) {
                let shape = |id| {
                    let b = body_of(&ev, id);
                    let held = b.holding().finished(Tol::witness()).expect("finishes");
                    let v = topo::test_support::pinned_volume("v", &held, Tol::witness()).volume;
                    let b = b.body();
                    (
                        [
                            b.solids().count(),
                            b.shells().count(),
                            b.faces().count(),
                            b.edges().count(),
                            b.vertices().count(),
                        ],
                        v,
                    )
                };
                let (one, two) = (shape(f), shape(direct));
                assert_eq!(one.0, two.0, "{host:?} {k}: the body is `fillet(p) ⊔ q`");
                assert!(
                    (one.1 - two.1).abs() < 1e-9,
                    "{host:?} {k}: {one:?} {two:?}"
                );
            }
            let how = if got.refused.is_some() {
                3
            } else if !got.added.is_empty() {
                0
            } else if !got.undecided.is_empty() {
                1
            } else {
                2
            };
            tally[what][how] += 1;
            if (what == 0 && how >= 2) || (what == 2 && how != 2) || how == 3 {
                bad.push(format!("{host:?} round {round} bar {bar} k {k} sampled {what} deep {deep:.4} near {near:.4}: {} mid {:?} half {:?}\n    {:?}",
                    got.word(), q.mid, q.half, got.undecided.iter().map(|u| u.chars().take(200).collect::<String>()).collect::<Vec<_>>()));
            }
        }
        println!(
            "PROBE {host:?} round {round} bar {bar}: [certain undecided silent refused] in {:?} near {:?} clear {:?}",
            tally[0], tally[1], tally[2]
        );
    }
    assert!(bad.is_empty(), "{} of them:\n{}", bad.len(), bad.join("\n"));
}

/// What rounding or chamfering an edge that takes material off says, where
/// the edge runs through, touches, or lies flush on the other piece.
#[test]
fn survey_of_material_taken_off() {
    for round in [true, false] {
        for (what, x, y, z) in [
            (
                "through the other piece",
                (-0.5, 0.5),
                (-2., 2.),
                (0.25, 1.25),
            ),
            ("through, thin", (-0.05, 0.05), (-2., 2.), (0.25, 1.25)),
            (
                "the edge lying in its wall",
                (-0.5, 0.5),
                (0.5, 2.),
                (0., 2.),
            ),
            (
                "the edge touched at a point's height",
                (-0.5, 0.5),
                (0.5, 2.),
                (1.0, 2.),
            ),
            (
                "resting on the top, over the edge",
                (-0.5, 0.5),
                (-2., 2.),
                (1.0, 2.),
            ),
            (
                "resting on the top, off the band",
                (-0.5, 0.5),
                (-0.4, 0.1),
                (1.0, 2.),
            ),
            ("beside, a hair off", (-0.5, 0.5), (0.501, 2.), (0., 2.)),
            ("holding the bar's end", (1.5, 3.), (-2., 2.), (-1., 3.)),
            ("far off", (-0.5, 0.5), (3., 4.), (0., 2.)),
        ] {
            let (d, p) = prism(
                doc("taken"),
                None,
                vec![bx((-2., 2.), (-0.5, 0.5))],
                (0., 1.),
            );
            let (d, q) = prism(d, Some(p), vec![bx(x, y)], z);
            let (d, asm) = assemble(d, &[p, q]);
            let e = edges(&d, asm, |v| {
                (v.y - 0.5).abs() < 1e-12 && (v.z - 1.).abs() < 1e-12 && v.x.abs() > 1.9
            });
            assert_eq!(e.len(), 1);
            let (d, f) = blend(d, asm, e, 0.2, round);
            say(&format!("taken: {what} round {round}"), &d, f);
            let own = edges(&d, p, |v| {
                (v.y - 0.5).abs() < 1e-12 && (v.z - 1.).abs() < 1e-12 && v.x.abs() > 1.9
            });
            let (d, fp) = blend(d, p, own, 0.2, round);
            let (d, direct) = assemble(d, &[fp, q]);
            let rule = said_at(&d, &crate::blocks::run(&d), direct);
            println!("   blended first {}", rule.word());
        }
    }
}

/// The other piece's corner has a slot along it that the piece's own band
/// takes off whole, in one request with the band that fills there: no
/// refusal, and nothing overlaps.
#[test]
fn a_hole_that_the_request_takes_off_refuses_nothing() {
    let mut wrong = Vec::new();
    for round in [true, false] {
        for z in [(0.25, 0.75), (-0.5, 1.5)] {
            let (d, l) = prism(doc("hole-taken"), None, vec![ell_at((0., 0.))], (0., 1.));
            let hole = bx((1.155, 1.17), (1.155, 1.17));
            let (d, q) = prism(d, Some(l), vec![bx((1.15, 2.5), (1.15, 2.5)), hole], z);
            // The piece's own band alone takes the hole.
            let own = upright(&d, q, (1.15, 1.15), z);
            let (da, f) = blend(d.clone(), q, own, 0.6, round);
            assert!(say("the hole's piece alone", &da, f).refused.is_none());
            let (d, asm) = assemble(d, &[l, q]);
            let mut e = upright(&d, asm, (1., 1.), (0., 1.));
            e.extend(upright(&d, asm, (1.15, 1.15), z));
            let (d, f) = blend(d, asm, e, 0.6, round);
            let got = say(&format!("a hole taken {z:?} round {round}"), &d, f);
            if got.refused.is_some() || !got.added.is_empty() {
                wrong.push(format!("{z:?} round {round}: {}", got.word()));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

/// The Checks text of a new overlap, as a reader sees it.
#[test]
fn what_a_reader_is_told() {
    let (d, l) = prism(doc("told"), None, vec![ell_at((0., 0.))], (0., 1.));
    let (d, q) = prism(d, Some(l), vec![bx((1.05, 1.3), (1.05, 1.3))], (0., 1.));
    let (d, asm) = assemble(d, &[l, q]);
    let e = upright(&d, asm, (1., 1.), (0., 1.));
    let (d, _) = blend(d, asm, e, 0.5, false);
    let ev = crate::blocks::run(&d);
    for c in fixture::at_rest(&d, &ev).unwrap() {
        println!("TOLD {c}");
        if let CheckEvidence::Interference { finding } = &c.evidence {
            assert!(finding.is_loud() && !finding.refusable());
        }
    }
}

/// A box with a cavity that holds the whole fill of the L's corner and the
/// corner's own two legs' ends: nothing overlaps but what the walls cross.
#[test]
fn a_cavity_round_the_fill_overlaps_nothing() {
    for round in [true, false] {
        let (d, l) = prism(doc("cavity"), None, vec![ell_at((0., 0.))], (0., 1.));
        let (d, out) = prism(d, Some(l), vec![bx((-2., 4.), (-2., 4.))], (-2., 3.));
        let (d, hole) = prism(d, Some(l), vec![bx((-1., 3.), (-1., 3.))], (-1., 2.));
        let (d, q) = insert(
            d,
            Node::Subtract {
                from: BodyRead::plain(out),
                tool: Bodies::spelled(vec![hole.into()]),
            },
        );
        let (d, asm) = assemble(d, &[l, q]);
        let e = upright(&d, asm, (1., 1.), (0., 1.));
        let (d, f) = blend(d, asm, e, 0.5, round);
        let got = say(&format!("in a cavity round {round}"), &d, f);
        assert_eq!((got.added.len(), got.undecided.len()), (0, 0), "{got:?}");
    }
}

/// **A draft adds material too**: the wall of one block, turned about its
/// top line so that its foot swings out through a block that stood clear.
/// `draft(p ⊔ q)` is `draft(p) ⊔ q`, whose overlap is said.
#[test]
fn a_draft_into_another_piece_says_so() {
    let (d, p) = prism(doc("draft"), None, vec![bx((0., 1.), (0., 1.))], (0., 1.));
    let (d, q) = prism(d, Some(p), vec![bx((1.05, 2.), (0., 1.))], (0., 1.));
    let (d, asm) = assemble(d, &[p, q]);
    let drafted = |d: &ProfileDoc, of: RecipeNodeId| {
        let ev = crate::blocks::run(d);
        let body = fixture::in_space(body_of(&ev, of));
        let wall = fixture::table(&ev, of)
            .iter()
            .find_map(|(n, entry)| match entry {
                Entry::Unique(r) => match r.key {
                    EntityKey::Face(f) => {
                        let plane = topo::face_normal::face_plane(&body, f)?;
                        ((plane.normal.x - 1.).abs() < 1e-9 && (plane.origin.x - 1.).abs() < 1e-9)
                            .then(|| n.clone())
                    }
                    _ => None,
                },
                Entry::Tied(_) => None,
            })
            .expect("the wall at x 1");
        let read = Operand::output(of, 0);
        let level = |z| fixture::plane_on(d, read.clone(), [0., 0., z], [0., 0., 1.]);
        let pull = editor_core::pose::RoleRead::through(
            level(0.).read,
            editor_core::pose::PoseRole::Normal,
        );
        insert(
            d.clone(),
            Node::draft(read.clone(), vec![wall], level(1.), pull, fixture::ang(0.2)),
        )
    };
    let (da, direct) = drafted(&d, p);
    let (da, direct) = assemble(da, &[direct, q]);
    let rule = said_at(&da, &crate::blocks::run(&da), direct);
    println!("PROBE drafted first {}", rule.word());
    let (d, f) = drafted(&d, asm);
    let got = say("a draft into another piece", &d, f);
    assert_eq!(rule.elsewhere, 1, "the draft alone, assembled, overlaps");
    assert!(
        got.refused.is_some()
            || !got.added.is_empty()
            || !got.undecided.is_empty()
            || got.elsewhere > 0,
        "the overlap is silent: {got:?}"
    );
}
