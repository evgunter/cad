//! **The bit-identity fence.**
//!
//! The whole corpus's observable evaluation and nothing else: every
//! node's outcome, and for every body the bits of every point it
//! carries, at `f64`, at `Interval` and at `Probe`.
//!
//! What each row says when it holds:
//!
//! - **The id-masked `f64` row** ([`id_free_corpus_digest`]) is a
//!   golden number in the ordinary sense: it moves only when an outcome
//!   or a point moves — never with how ids are minted or how many nodes
//!   there are — and when it moves, the question is whether the new
//!   behaviour is correct, not how to get the old number back. A change
//!   that moves it says in its PR what moved and why, measured by a dump
//!   of every node's outcome and every point's bits taken with and
//!   without the change.
//! - **The `Probe` row reads what the `f64` row reads**, compared in one
//!   process: a transparent `f64` whose walk drifted would mean the
//!   telemetry scalar had started changing decisions. It is rostered
//!   into the K-telemetry sweep's executed floor, so it runs on that
//!   schedule.
//! - **The `Interval` row reads the same outcome at every node as the
//!   `f64` walk, and an enclosure holding the `f64` point, to one unit in
//!   the last place, for every point**, compared in one process. Beside it, an id-masked
//!   `Interval` pin holds an unjudged move of an open P0 row
//!   ([`the_interval_corpus_holds_sectcones_move_unjudged`]) until that
//!   row is judged.
//! - **A whole-corpus scalar says THAT a document moved, not which.**
//!   `lib_g16_corpus_name_digests` pins a digest per document, the finer
//!   reading.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::corpus;

use editor_core::{CancelToken, EvalOptions, NodeStanding, Stand, ValuePayload};
use geom_core::Tol;

/// A 128-bit digest over the evaluation's observable bits: FNV-1a 64
/// (`fixture::digest::Fnv`) beside a second lane of its own basis and
/// prime.
struct Digest {
    lo: crate::fixture::digest::Fnv,
    hi: u64,
}

impl Digest {
    fn new() -> Self {
        Self {
            lo: crate::fixture::digest::Fnv::new(),
            hi: 0x9dc5_bb32_e0f7_1a49,
        }
    }

    fn u64(&mut self, x: u64) {
        for b in x.to_le_bytes() {
            self.lo.feed(&[b]);
            self.hi = (self.hi ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3);
        }
    }

    fn text(&mut self, s: &str) {
        for b in s.as_bytes() {
            self.u64(u64::from(*b));
        }
        self.u64(u64::MAX);
    }
}

/// One observable of the fence's walk, in walk order.
///
/// The walk is the fence's subject and has one spelling, [`walk`]. The
/// fence folds each observable into its [`Digest`]; the diff
/// instrument (`cert3r1_dump`) prints each as a line, so what it prints
/// is exactly what the digest hashes.
pub(crate) enum Seen<'a, T: geom_core::Real> {
    /// Arc-carrier fixture program `i` is about to be replayed.
    Fixture(usize),
    /// Fixture program `i` replayed to a loop of `vertices` vertices.
    FixtureLoop { i: usize, vertices: usize },
    /// Vertex `j` of fixture program `i`'s loop, and the bulge of the
    /// span leaving it.
    FixtureVertex {
        i: usize,
        j: usize,
        x: T,
        y: T,
        /// The leaving segment's stored sweep; zero for a line.
        sweep: T,
    },
    /// Fixture program `i` refused at this scalar.
    FixtureRefused(usize),
    /// Corpus document `name` is about to be evaluated.
    Document(&'a str),
    /// Node `id` of document `doc` and its outcome.
    Node {
        doc: &'a str,
        id: editor_core::MintId,
        outcome: Outcome,
    },
    /// Point `i` of the body node `id` carries, in arena order.
    Point {
        doc: &'a str,
        id: editor_core::MintId,
        i: usize,
        key: topo::PointKey,
        p: &'a geom_core::Point3<T>,
    },
}

/// A node's outcome as the fence observes it.
pub(crate) enum Outcome {
    Poisoned { through: editor_core::MintId },
    Failed,
    Ok { kind: &'static str },
}

/// **The fence's walk**: the arc-carrier fixture, then every corpus
/// document's evaluation at `T`, every node's outcome in id order and
/// every point of every body.
///
/// It uses no API the lift introduced, which is what lets this file
/// compile against a pre-lift tree.
pub(crate) fn walk<T: editor_core::test_support::AnyEvaluate>(mut seen: impl FnMut(Seen<'_, T>)) {
    // The arc-carrier fillet machinery, which no corpus document
    // reaches — see `fixture_walk`.
    fixture_walk::<T>(&mut seen);
    for doc in corpus::documents() {
        seen(Seen::Document(doc.name));
        let ev = editor_core::test_support::evaluate_any::<T>(
            &doc.doc,
            None,
            &CancelToken::new(),
            &EvalOptions::default(),
            Tol::witness(),
        );
        for (id, result) in ev.stands() {
            let outcome = match result {
                Err(NodeStanding::Poisoned { through, .. }) => {
                    Outcome::Poisoned { through: through.0 }
                }
                // The OUTCOME, not the rendered message. A refusal's
                // text embeds the classification band, so observing it
                // would make this whole fence eps-dependent — one
                // golden number per tolerance row, in a repo whose CI
                // deliberately samples three of them. What belongs in a
                // bit-identity fence is that the same nodes succeeded
                // and the same geometry came out; that a refusal is
                // also the SAME refusal is a claim about the lift
                // setting rather than about two trees, and it is
                // carried at full text by `m10_p_lift`'s pinned-vs-
                // guided comparison, which runs both sides in one
                // process at one eps and so can compare messages
                // honestly.
                Err(NodeStanding::Failed { .. }) => Outcome::Failed,
                Err(other) => unreachable!("a held entry stands, fails or is poisoned: {other:?}"),
                Ok(Stand::Value(v)) => Outcome::Ok {
                    kind: v.payload.kind_name(),
                },
                // As its `Family` value was seen: the family word.
                Ok(Stand::Family(_)) => Outcome::Ok { kind: "family" },
            };
            seen(Seen::Node {
                doc: doc.name,
                id: id.0,
                outcome,
            });
            if let Ok(Stand::Value(v)) = result
                && let ValuePayload::Body(b) = &v.payload
            {
                for (i, (key, p)) in b.body().points().enumerate() {
                    seen(Seen::Point {
                        doc: doc.name,
                        id: id.0,
                        i,
                        key,
                        p,
                    });
                }
            }
        }
    }
}

#[cfg(feature = "probe")]
/// The corpus's evaluation, digested at one scalar.
///
/// `bits` maps the scalar's coordinate to its exact representation.
/// Feeding through the caller keeps this file free of any per-scalar
/// door, which is what lets it compile against a pre-lift tree.
fn corpus_digest<T, F, S>(bits: F, scalar: S) -> (u64, u64)
where
    T: editor_core::test_support::AnyEvaluate,
    F: Fn(&mut Digest, &geom_core::Point3<T>),
    S: Fn(&mut Digest, T),
{
    let mut d = Digest::new();
    walk::<T>(|seen| match seen {
        Seen::Fixture(i) => d.u64(i as u64),
        Seen::FixtureLoop { vertices, .. } => {
            d.text("ok");
            d.u64(vertices as u64);
        }
        Seen::FixtureVertex { x, y, sweep, .. } => {
            scalar(&mut d, x);
            scalar(&mut d, y);
            scalar(&mut d, sweep);
        }
        Seen::FixtureRefused(_) => d.text("refused"),
        Seen::Document(name) => d.text(name),
        Seen::Node { id, outcome, .. } => {
            d.u64(u64::from(id.ordinal()));
            d.u64(id.digest());
            match outcome {
                Outcome::Poisoned { through } => {
                    d.text("poisoned");
                    d.u64(u64::from(through.ordinal()));
                    d.u64(through.digest());
                }
                Outcome::Failed => d.text("failed"),
                Outcome::Ok { kind } => d.text(kind),
            }
        }
        Seen::Point { p, .. } => bits(&mut d, p),
    });
    (d.lo.finish(), d.hi)
}

/// **The arc-carrier fillet the corpus does not contain.**
///
/// Every Band-4 profile is authored from straight legs and closed
/// carriers, so a corpus digest — however wide — never once enters
/// `arc_fillet::resolve`, which is where the S8 selection ladder, the
/// derived-corner enumeration and the two angular gates live. That is
/// exactly the machinery this unit rewrote, so a fence that could not
/// see it was pinning the wrong half of the tree.
///
/// This fixture is the rocker eye and the vesica lens, built through
/// the typed surface and replayed at the walk's scalar. It uses no
/// API the lift introduced (`replay` is pre-lift). Its embedding goes
/// through `Step`'s walk, which is younger than the lift,
/// so on a tree older than that door the embed is written out
/// by hand to carry this file across. A row that REFUSES is
/// observed as its refusal: the eye does not certify at `Interval`
/// (see `profile`'s `generic_replay` census for why), and "refuses
/// with this message" is as much a bit of behaviour to hold still as
/// "returns these coordinates".
fn fixture_walk<T: profile::ArcCarrierScalar>(seen: &mut impl FnMut(Seen<'_, T>)) {
    use geom_core::Point2;
    use profile::{ArcSweep, Center, Open, Start, Step};
    let tip = 0.75_f64.sqrt();
    // (1) the eye: circle x circle carriers crossing AT the entry
    // anchor. (2) the vesica lens: the two-survivor corner the S8
    // ladder actually ranks.
    let programs = [
        Open.arc_fillet_arc(
            Center {
                c: Point2::new(-0.5, 0.0),
                winding: ArcSweep::Ccw,
                p: Point2::new(0.0, -tip),
            },
            0.35,
            Center {
                c: Point2::new(0.5, 0.0),
                winding: ArcSweep::Ccw,
                p: Start,
            },
            Tol::witness(),
        ),
        Open.arc_fillet_arc(
            Center {
                c: Point2::new(-1.0, 0.0),
                winding: ArcSweep::Ccw,
                p: Point2::new(0.0, -3.0_f64.sqrt()),
            },
            0.5,
            Center {
                c: Point2::new(1.0, 0.0),
                winding: ArcSweep::Ccw,
                p: Start,
            },
            Tol::witness(),
        ),
    ];
    for (i, built) in programs.into_iter().enumerate() {
        seen(Seen::Fixture(i));
        let closed = built.expect("the arc-carrier fixture constructs at f64");
        let steps: Vec<Step<T>> = closed
            .program
            .iter()
            .map(|s| s.fixture_at(T::from_f64))
            .collect();
        match profile::replay(&steps, Tol::witness()) {
            Ok(lp) => {
                seen(Seen::FixtureLoop {
                    i,
                    vertices: lp.vertices().len(),
                });
                for (j, (v, s)) in lp.vertices().iter().zip(lp.segments()).enumerate() {
                    let sweep = match s.segment() {
                        profile::Segment::Line => T::zero(),
                        profile::Segment::Arc(arc) => arc.sweep,
                        profile::Segment::Ellipse(_) => {
                            panic!("no fixture here holds an ellipse arc")
                        }
                    };
                    seen(Seen::FixtureVertex {
                        i,
                        j,
                        x: v.x,
                        y: v.y,
                        sweep,
                    });
                }
            }
            // Same reason as the corpus arm above: the eye's interval
            // refusal names its band, and the band is the eps.
            Err(_) => seen(Seen::FixtureRefused(i)),
        }
    }
}

#[cfg(feature = "probe")]
fn f64_bits(d: &mut Digest, p: &geom_core::Point3<f64>) {
    for c in p.to_array() {
        d.u64(c.to_bits());
    }
}

/// What the outcome comparison reads of one observable: a corpus node's
/// outcome, and that its body carries points. The arc-carrier fixture
/// is not read: the eye does not certify at `Interval` (`profile`'s
/// `generic_replay` census says why).
fn outcome_row<T: geom_core::Real>(seen: &Seen<'_, T>) -> Option<String> {
    match seen {
        Seen::Node { doc, id, outcome } => Some(format!(
            "{doc} {id:?}: {}",
            match outcome {
                Outcome::Poisoned { through } => format!("poisoned through {through:?}"),
                Outcome::Failed => "failed".to_owned(),
                Outcome::Ok { kind } => (*kind).to_owned(),
            }
        )),
        Seen::Point { doc, id, i: 0, .. } => Some(format!("{doc} {id:?}: points")),
        _ => None,
    }
}

/// **The fence at `Interval`**, where every profile is elaborated at the
/// lane (its second pass): every node of the corpus comes out as it
/// does at `f64`, and every coordinate of every point is a finite
/// enclosure that holds the `f64` walk's coordinate at the same place,
/// to one unit in the last place.
///
/// `path_sweeps`'s nodes 85, 110 and 118 are compared on their own, and
/// that comparison is pinned red at the least ε: node 85 (leg 2's turn) fails
/// at Interval there and the two after it are poisoned through it
/// (`work/pydoor/path-sweeps-leg-two-turn-escalates-its-mapped-source-at-interval-at-1e-12.md`).
/// Every other node, and every point's enclosure, is read as written at
/// every ε.
#[test]
fn the_corpus_evaluation_at_interval_has_the_f64_outcomes() {
    use geom_core::Interval;
    use geom_core::test_support::RawEnds as _;
    use std::collections::BTreeMap;
    let mut want = Vec::new();
    let mut at_f64: BTreeMap<(String, String, usize), [f64; 3]> = BTreeMap::new();
    walk::<f64>(|seen| {
        want.extend(outcome_row(&seen));
        if let Seen::Point { doc, id, i, p, .. } = seen {
            at_f64.insert((doc.to_owned(), format!("{id:?}"), i), p.to_array());
        }
    });
    let mut got = Vec::new();
    let mut bad = Vec::new();
    walk::<Interval>(|seen| {
        got.extend(outcome_row(&seen));
        if let Seen::Point { doc, id, i, p, .. } = seen {
            let f = at_f64.get(&(doc.to_owned(), format!("{id:?}"), i));
            for (k, c) in p.to_array().into_iter().enumerate() {
                // To one unit in the last place of the larger of the two:
                // the f64 walk rounds where the Interval walk encloses, and
                // on the corpus they part by at most that (die_composed_tour's
                // turned corners, `0.4999999999999999` against `[0.5, 0.5]`).
                let ulp = |x: f64| x.abs().next_up() - x.abs();
                let holds = f.is_some_and(|f| {
                    let slack = ulp(f[k]).max(ulp(c.lo())).max(ulp(c.hi()));
                    c.lo() - slack <= f[k] && f[k] <= c.hi() + slack
                });
                if !(c.lo().is_finite() && c.hi().is_finite() && holds) {
                    bad.push(format!("{doc} {id:?} point {i}[{k}]: {c:?} against {f:?}"));
                }
            }
        }
    });
    assert!(!want.is_empty(), "the corpus walk observed nothing");
    let held = |row: &String| PATH_SWEEPS_HELD.iter().any(|node| row.starts_with(node));
    let (got_held, got): (Vec<_>, Vec<_>) = got.into_iter().partition(held);
    let (want_held, want): (Vec<_>, Vec<_>) = want.into_iter().partition(held);
    assert_eq!(
        got, want,
        "a node of the corpus comes out differently at Interval than at f64"
    );
    assert!(
        bad.is_empty(),
        "points whose enclosure does not hold the f64 point: {bad:?}"
    );
    test_utils::pinned_red::row(
        Tol::witness().eps(),
        &[test_utils::least_eps()],
        "path_sweeps's nodes 85, 110 and 118 at Interval",
        &[
            "path_sweeps's held nodes come out differently at Interval than at f64",
            "left: [\"path_sweeps MintId { ordinal: 85, digest: 1400914143494747590 }: failed\", \
             \"path_sweeps MintId { ordinal: 110, digest: 17794049239274358362 }: poisoned through \
             MintId { ordinal: 85, digest: 1400914143494747590 }\", \"path_sweeps MintId { \
             ordinal: 118, digest: 6498156740077286330 }: poisoned through MintId { ordinal: 85, \
             digest: 1400914143494747590 }\"]",
        ],
        std::panic::AssertUnwindSafe(|| {
            assert!(
                !want_held.is_empty(),
                "the walk observed none of path_sweeps's held nodes"
            );
            assert_eq!(
                got_held, want_held,
                "path_sweeps's held nodes come out differently at Interval than at f64"
            );
        }),
    );
}

/// The `path_sweeps` nodes [`the_corpus_evaluation_at_interval_has_the_f64_outcomes`]
/// compares on their own, under its pin: node 85 and the two read
/// through it.
const PATH_SWEEPS_HELD: [&str; 3] = [
    "path_sweeps MintId { ordinal: 85, digest: 1400914143494747590 }:",
    "path_sweeps MintId { ordinal: 110, digest: 17794049239274358362 }:",
    "path_sweeps MintId { ordinal: 118, digest: 6498156740077286330 }:",
];

/// **The `Interval` corpus with ids masked, pinned** — the witness of
/// an open row, not a baseline. PR 7354 (SECTCONE, merge
/// `4a94f7109b`) moved `boss_union`'s `Interval` enclosures, and PR 7299
/// (judged) narrowed `cut_cylinder`'s. PR 7354's move is judged: the
/// boss rim's three arcs on the top plane moved, one arc re-seated a
/// whole turn lower over the same points, and no outcome moved. Every
/// moved enclosure is inside the one it had (the seam end from
/// `±2.0e-14` to `±1.3e-15`) but two, at the junction the re-seated arc
/// now shares with its neighbour at `−2π/3`: the neighbour's start
/// widened an ulp each side, to the re-seated arc's end enclosure, and
/// the re-seated arc's start, shifted `−2π`, widened `1.865e-14` to
/// `1.954e-14`, an ulp at its new magnitude. The pin now holds main's
/// later move, unjudged on its own row (below). Once that row closes, this pin goes
/// and the row above carries the fence. GERM U4c (the planar lane reads `cross`) re-took it: 152
/// points of eight documents (`heat_sink`, the `nested_islands`
/// trio, `crossing_slots`, `corner_table`, `boss_union`,
/// `plate_param`) moved, each to an enclosure inside the one it had,
/// with no outcome moving. Measured against main at `0bc2bfd6e2`, where
/// this pin is itself red: since the last re-take, main moved 28 points
/// of the die documents (`die_pips`, `die_tool`, `die_composed_tour`)
/// and then 8 of `cut_cylinder`'s, each inside the enclosure it had, and
/// its digest there reads `(0x845d_efdd_ea44_1993, 0x3b4c_27c5_83be_0477)`.
/// The 152 points are this lane's move on top.
#[test]
fn the_interval_corpus_holds_sectcones_move_unjudged() {
    use geom_core::Interval;
    use geom_core::test_support::RawEnds as _;
    let got = id_free_corpus_digest_at::<Interval>(
        |p| {
            p.to_array()
                .into_iter()
                .flat_map(|c| [c.lo().to_bits(), c.hi().to_bits()])
                .collect()
        },
        |v| vec![v.lo().to_bits(), v.hi().to_bits()],
    );
    println!("m10-p fence interval id-free: {got:016x?}");
    assert_eq!(
        got,
        // Re-pinned: a family of bodies' outcome is the word `family`, where
        // its `Instances` value's was `instances` (every per-member node is
        // a family, `Stand::Family`); seen as `instances`, main's pin
        // (0x5658_15cd_2062_3a69, 0xd7d9_e083_61a1_f5b5) holds.
        // Main's value before it, unjudged: `path_sweeps` joined the
        // corpus and a second move with f64 unmoved came in beside it
        // (`work/green/main-red-the-interval-corpus-moved-after-6fac834e-with-f64-unmoved.md`):
        // (0x22ec_f6e0_b1fd_24c8, 0x7bf3_bc5a_a290_b544). Re-pinned with
        // the line pair (a line's stride read by the doors), f64 unmoved:
        // on main's tree at `eb7d6574d6` it read
        // (0x62e4_51b6_adec_f164, 0x9bff_69d8_10ac_6870), and on main's
        // at `64470cfeb7` the value below (main's own pin above held in
        // its nightly at `819bd42a26`, between the two). Which reader
        // moves it is not measured. Then BOXFINISH PR 10738 read a line's
        // end on a plane by one shared height: three of `boss_union`'s 34
        // points on its top plane (`z = 0.8`) narrowed, each `z`
        // enclosure's low end two ulps up, inside the one it had, and no
        // outcome moved. Main's pin before it:
        // (0xd062_b52e_53a0_b0e2, 0xcda0_b9ee_cd8a_9636).
        (0xba9f_bf0b_7e2e_6b2c, 0xa26d_afd3_becd_a778),
        "the corpus's Interval geometry moved"
    );
}

/// **The fence at `Probe`**, the K-telemetry scalar: Probe is a
/// transparent `f64`, so its walk is the `f64` walk's bit for bit, ids
/// included.
#[cfg(feature = "probe")]
#[test]
fn the_corpus_evaluation_is_bit_identical_at_probe() {
    use geom_core::Probe;
    let probe = corpus_digest::<Probe, _, _>(
        |d, p| {
            for c in p.to_array() {
                d.u64(c.0.to_bits());
            }
        },
        |d, v: Probe| d.u64(v.0.to_bits()),
    );
    let f64 = corpus_digest::<f64, _, _>(f64_bits, |d, v: f64| d.u64(v.to_bits()));
    println!("m10-p fence probe: {probe:016x?}, f64: {f64:016x?}");
    assert_eq!(
        probe, f64,
        "the corpus's Probe evaluation is not its f64 evaluation: the telemetry scalar \
         changed a decision"
    );
}

/// **The corpus's geometry, with every id masked**: per document, each
/// node's outcome and its points' bits, the nodes sorted by what they
/// hold rather than by id. Every other digest in this file feeds
/// `id.0`, so a change to how ids are minted moves it with no point
/// moving; this one moves only when an outcome or a point does.
fn id_free_corpus_digest() -> (u64, u64) {
    id_free_corpus_digest_at::<f64>(
        |p| p.to_array().map(f64::to_bits).to_vec(),
        |v| vec![v.to_bits()],
    )
}

/// [`id_free_corpus_digest`] at `T`, each point and each fixture value
/// read to its exact bits by `point` and `scalar`.
fn id_free_corpus_digest_at<T: editor_core::test_support::AnyEvaluate>(
    point: impl Fn(&geom_core::Point3<T>) -> Vec<u64>,
    scalar: impl Fn(T) -> Vec<u64>,
) -> (u64, u64) {
    type Nodes = std::collections::BTreeMap<editor_core::MintId, (String, Vec<Vec<u64>>)>;
    let mut docs: Vec<(String, Nodes)> = Vec::new();
    let mut fixture = Digest::new();
    walk::<T>(|seen| match seen {
        Seen::Fixture(i) => fixture.u64(i as u64),
        Seen::FixtureLoop { vertices, .. } => fixture.u64(vertices as u64),
        Seen::FixtureVertex { x, y, sweep, .. } => {
            for c in [x, y, sweep] {
                for b in scalar(c) {
                    fixture.u64(b);
                }
            }
        }
        Seen::FixtureRefused(_) => fixture.text("refused"),
        Seen::Document(name) => docs.push((name.to_owned(), Nodes::new())),
        Seen::Node { id, outcome, .. } => {
            let outcome = match outcome {
                Outcome::Poisoned { .. } => "poisoned",
                Outcome::Failed => "failed",
                Outcome::Ok { kind } => kind,
            };
            docs.last_mut()
                .expect("a node is walked inside a document")
                .1
                .insert(id, (outcome.to_owned(), Vec::new()));
        }
        Seen::Point { id, p, .. } => docs
            .last_mut()
            .and_then(|(_, nodes)| nodes.get_mut(&id))
            .expect("a point is walked under its node")
            .1
            .push(point(p)),
    });
    let mut d = Digest::new();
    d.u64(fixture.lo.finish());
    d.u64(fixture.hi);
    for (name, nodes) in docs {
        d.text(&name);
        let mut held: Vec<(String, Vec<Vec<u64>>)> = nodes
            .into_values()
            .map(|(outcome, mut points)| {
                points.sort_unstable();
                (outcome, points)
            })
            .collect();
        held.sort();
        for (outcome, points) in held {
            d.text(&outcome);
            d.u64(points.len() as u64);
            for c in points.into_iter().flatten() {
                d.u64(c);
            }
        }
    }
    (d.lo.finish(), d.hi)
}

/// **The fence with ids masked, at `f64`** ([`id_free_corpus_digest`]).
#[test]
fn the_corpus_geometry_is_bit_identical_with_ids_masked() {
    let got = id_free_corpus_digest();
    println!("m10-p fence id-free: {got:016x?}");
    assert_eq!(
        got,
        // Re-taken when the first lane became `fixture::digest::Fnv`,
        // whose multiplier differs from this file's old one; no outcome
        // or point moved (main's tree read this file's old pin).
        // Re-pinned: a family of bodies' outcome is the word `family`, where
        // its `Instances` value's was `instances` (every per-member node is
        // a family, `Stand::Family`); seen as `instances`, the old pin holds.
        // Re-taken when `path_sweeps` joined the corpus: without it the
        // old pin holds.
        (0xbae9_d4cb_426d_79db, 0xa43f_1d05_9c0d_9ba7),
        "an outcome or a point of the corpus moved — every other row here also \
         moves with ids, and this one does not"
    );
}
