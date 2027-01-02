//! **A side read whose ray passes an edge within the band certifies**
//! (DESIGN `[verdicts]`, ERROR-DESIGN E6): a ray within the band of an
//! edge meets it, so where the edge lies within K·ε of the ray at every
//! member the reading is decided at every member, wherever in the band
//! it lies. Only a box whose members pass on both sides of K·ε is
//! undecided.
//!
//! **The body.** A prism 20 tall over a pentagon, cut off below by a
//! subtract, so the subtract's own checks read its side at infinity by a
//! ray aimed at the top face. That ray leaves the prism beside the
//! upright edge over the pentagon's corner `V`, and [`corner`] puts `V`
//! a stated distance off the ray. The aim is a function of the top
//! face's first edge `x = 0` alone (its nearest edge there is `y = 2`),
//! so moving `V` moves the edge and not the ray.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{desc, insert, len, slid, step};
use crate::m10_3_driver_interval::uniform;

use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, ParamBoxVerdict, RefusalReason, certifying_vector, drive};
use editor_core::{
    Bodies, BodyRead, Dimension, DocEdit, Formula, FreeVar, LoopProgram, Node, Operand, ProfileDoc,
    ProfileProgram, UnitSym, VarName,
};
use geom_core::Tol;

/// `(sin, cos)` of the turn an aimed ray's tangent makes, by the aim's
/// rule (`topo`'s `AIM_TURN`): over the top face the ray runs along
/// `(cos, −sin)` in the plane.
const TURN: (f64, f64) = (0.675_490_294_261_523_8, 0.737_368_878_078_319_7);

/// `V`, a distance `off` to the left of the ray's line in the plane.
fn corner(off: f64) -> [f64; 2] {
    let (sin, cos) = TURN;
    // The aim: the golden section of the edge from (0, 2) to (0, 0),
    // stepped in by half its distance from `y = 2`.
    let golden = 1.0 - geom_core::GOLDEN_SECTION;
    let (x, y) = (golden, 2.0 - 2.0 * golden);
    let along = 1.978;
    [x + along * cos + off * sin, y - along * sin + off * cos]
}

/// What the document's toleranced variables stand at, and how far each
/// spreads: `at.0` the height the tool cuts to and `at.1` how much
/// farther than `off` the corner `V` lies from the ray, in metres.
#[derive(Clone, Copy)]
struct Spread {
    /// The bulge of the wall from `V` to (4, 1): zero is a plane.
    bulge: f64,
    at: (f64, f64),
    half: (f64, f64),
}

/// The cut prism whose upright edge at `V` lies `off` from the ray.
fn cut_prism(off: f64, spread: Spread) -> ProfileDoc {
    let mut doc = ProfileDoc::empty_derived("a-ray-past-an-edge", Tol::witness());
    let ((reach, shift), (reaches, shifts)) = (spread.at, spread.half);
    for (name, value, half) in [("reach", reach, reaches), ("shift", shift, shifts)] {
        (doc, _) = step(
            doc,
            DocEdit::DeclareVar {
                name: VarName::from_static(name),
                def: editor_core::VarDecl::Free(FreeVar::Continuous {
                    dim: Dimension::Length,
                    value,
                    display_unit: UnitSym::canonical_for(Dimension::Length),
                    distribution: (half > 0.0).then(|| uniform(half)),
                }),
            },
        );
    }
    let read = |name| Formula::named(VarName::from_static(name), Dimension::Length);
    let v = corner(off);
    let (sin, cos) = TURN;
    let moved = |c: f64, by: f64| {
        Formula::add(
            len(c),
            Formula::mul(Formula::scalar(by).unwrap(), read("shift")).unwrap(),
        )
        .unwrap()
    };
    let v = [moved(v[0], sin), moved(v[1], cos)];
    let outline = if spread.bulge == 0.0 {
        LoopProgram::polygon_expr([
            [len(0.0), len(0.0)],
            v,
            [len(4.0), len(1.0)],
            [len(4.0), len(2.0)],
            [len(0.0), len(2.0)],
        ])
    } else {
        use editor_core::{ProgramArcData, ProgramStep as Step, ProgramTarget as Target};
        let to = |x: f64, y: f64| Step::LineTo(Target::Point([len(x), len(y)].into()));
        LoopProgram::Chain(vec![
            Step::Start([len(0.0), len(0.0)].into()),
            Step::LineTo(Target::Point(v.into())),
            Step::ArcTo(ProgramArcData::Bulge {
                target: Target::Point([len(4.0), len(1.0)].into()),
                b: Formula::scalar(spread.bulge).unwrap(),
            }),
            to(4.0, 2.0),
            to(0.0, 2.0),
            Step::LineTo(Target::Start),
        ])
    };
    let (doc, p) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![outline.into()],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, stock) = insert(
        doc,
        Node::Extrude {
            profile: p.into(),
            distance: len(20.0),
            slide: editor_core::straight(),
        },
    );
    let (doc, q) = insert(
        doc,
        Node::Profile(desc(vec![vec![
            (-5.0, -5.0),
            (9.0, -5.0),
            (9.0, 7.0),
            (-5.0, 7.0),
        ]])),
    );
    let (doc, tool) = insert(
        doc,
        Node::Extrude {
            profile: q.into(),
            distance: read("reach"),
            slide: editor_core::straight(),
        },
    );
    let (doc, placed) = slid(doc, stock, tool, [0.0, 0.0, -1.0]);
    let (doc, _) = insert(
        doc,
        Node::Subtract {
            from: BodyRead::plain(Operand::Node(stock)),
            tool: Bodies::spelled(vec![BodyRead::plain(Operand::Node(placed))]),
        },
    );
    doc
}

/// [`cut_prism`] driven over its box, every wall a plane.
fn driven(off: f64, half: (f64, f64)) -> ParamBoxVerdict {
    drive_of(&cut_prism(
        off,
        Spread {
            bulge: 0.0,
            at: (3.0, 0.0),
            half,
        },
    ))
}

/// `doc` driven over its box.
fn drive_of(doc: &ProfileDoc) -> ParamBoxVerdict {
    drive_to(doc, 32)
}

/// [`drive_of`] in at most `max_leaves` leaves.
fn drive_to(doc: &ProfileDoc, max_leaves: usize) -> ParamBoxVerdict {
    let analyzed = analyzed_box(doc, &AnalysisPolicy::default());
    drive(
        doc,
        &analyzed,
        &DriveConfig {
            max_leaves,
            ..DriveConfig::default()
        },
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .unwrap_or_else(|e| panic!("the nominal builds: {e:?}"))
}

/// The one toleranced variable's offset over a leaf's box.
fn span(b: &editor_core::analysis::ParamBox) -> (f64, f64) {
    b.varying()
        .map(|(_, lo, hi)| (lo, hi))
        .next()
        .expect("one varying parameter")
}

fn refusals(v: &ParamBoxVerdict) -> Vec<((f64, f64), &RefusalReason)> {
    v.refused()
        .iter()
        .map(|l| (span(&l.box_), &l.reason))
        .collect()
}

/// Every certified leaf's members, its ends included, build the
/// witness's decisions; `at` is the member at an offset.
fn members_agree(v: &ParamBoxVerdict, at: impl Fn(f64) -> ProfileDoc) {
    for leaf in v.certified() {
        let (lo, hi) = span(&leaf.box_);
        for f in [0.0, 1.0, 0.5, 0.123, 0.61] {
            let offset = lo + f * (hi - lo);
            let member = at(offset);
            assert_eq!(
                certifying_vector(&member, &crate::blocks::run(&member))
                    .expect("the evaluation is of the document")
                    .key(),
                v.witness_vector().key(),
                "the member at {offset:e} of the certified leaf [{lo:e}, {hi:e}]"
            );
        }
    }
}

/// **The edge stands anywhere in the band of the ray, the box over
/// another length**: the cut certifies in one leaf with the edge on the
/// ray, inside the sliver band on either side of the ray, and clear of
/// it. Red where the gap is asked for its sign: the middle two are
/// refused `SliverTerminal`, naming `SideAtInfinityRead::Edge`.
#[test]
fn a_cut_whose_side_is_read_past_an_edge_in_band_certifies_whole() {
    let eps = Tol::witness().eps();
    for k in [0.5, 5.0, -5.0, 20.0] {
        let v = driven(k * eps, (0.5, 0.0));
        assert_eq!(
            (v.certified().len(), refusals(&v)),
            (1, Vec::new()),
            "the edge {k} ε off the ray"
        );
        members_agree(&v, |by| {
            cut_prism(
                k * eps,
                Spread {
                    bulge: 0.0,
                    at: (3.0 + by, 0.0),
                    half: (0.0, 0.0),
                },
            )
        });
    }
}

/// The side reads `run` answers, and how many of them on an aim after the
/// first.
fn side_reads<R>(run: impl FnOnce() -> R) -> (R, usize, usize) {
    let watch = geom_core::k_stats::door_watch::watch();
    let out = run();
    let side: Vec<usize> = watch
        .finish()
        .iter()
        .filter(|a| a.name == topo::SideAtInfinityRead::Side.erased())
        .map(|a| a.at)
        .collect();
    let later = side.iter().filter(|&&at| at > 0).count();
    (out, side.len(), later)
}

/// **The box moves the edge itself, and the first ray is set aside only
/// where its members pass the edge on both sides of K·ε.** Boxes inside
/// the band, one of them reaching across ε, where the gap's sign is
/// undecided, are read by the first ray, as is one clear of the band. A
/// box from 6 ε to 14 ε sets that ray aside and is read by a later one,
/// which shows that the first ray reads the edge. Each certifies in one
/// leaf. Red where the gap is asked for its sign: 3 ε to 9 ε is refused
/// `SliverTerminal`, and 0.5 ε to 9 ε is read by a later ray.
#[test]
fn only_a_box_across_the_bands_edge_sets_the_ray_aside() {
    let eps = Tol::witness().eps();
    for (lo, hi, set_aside) in [
        (3.0, 9.0, false),
        (0.5, 9.0, false),
        (12.0, 20.0, false),
        (6.0, 14.0, true),
    ] {
        let (at, half) = (0.5 * (lo + hi) * eps, 0.5 * (hi - lo) * eps);
        let (v, reads, later) = side_reads(|| driven(at, (0.0, half)));
        assert_eq!(
            (v.certified().len(), refusals(&v)),
            (1, Vec::new()),
            "{lo} ε to {hi} ε"
        );
        assert!(reads > 0, "{lo} ε to {hi} ε: the side is read");
        assert_eq!(
            later > 0,
            set_aside,
            "{lo} ε to {hi} ε: {later} of {reads} side reads on a later aim"
        );
        members_agree(&v, |by| {
            cut_prism(
                at,
                Spread {
                    bulge: 0.0,
                    at: (3.0, by),
                    half: (0.0, 0.0),
                },
            )
        });
    }
}

/// **The same with one of the edge's walls a cylinder**, the wall from
/// `V` an arc, so the edge is read off its carrier: wherever in the band the
/// edge lies, the box certifies whole, in the leaves it takes with the edge
/// 20 ε off, past the band. At the default ε that is one leaf; at 1e-6 a reading
/// that the edge has no part in splits it
/// (`work/attempts/a-driven-cut-splits-in-eight-at-1e-6-where-one-leaf-certified.md`).
/// Red at ±5 ε where the carrier's escalation stays beside an edge met on the
/// gap at its foot.
#[test]
fn a_cut_whose_side_is_read_past_a_cylinders_edge_in_band_certifies_whole() {
    let eps = Tol::witness().eps();
    let mut past = None;
    for k in [20.0, 0.5, 5.0, -5.0] {
        let spread = |by, half| Spread {
            bulge: 0.2,
            at: (3.0 + by, 0.0),
            half: (half, 0.0),
        };
        let v = drive_of(&cut_prism(k * eps, spread(0.0, 0.1)));
        let leaves = v.certified().len();
        assert_eq!(
            (leaves, refusals(&v)),
            (*past.get_or_insert(leaves), Vec::new()),
            "the edge {k} ε off the ray"
        );
        assert_ne!(leaves, 0, "the edge {k} ε off the ray");
        if eps == geom_core::tolerance::DEFAULT_EPS {
            assert_eq!(leaves, 1, "the edge {k} ε off the ray");
        }
        members_agree(&v, |by| cut_prism(k * eps, spread(by, 0.0)));
    }
}

/// **The box moves a cylinder's edge across the ray, inside the band**: a
/// leaf certifies only over members that build the witness's decisions.
/// (PR 11018's review.)
#[test]
fn a_box_that_moves_a_cylinders_edge_in_band_certifies_its_members() {
    let eps = Tol::witness().eps();
    let mut red = Vec::new();
    for bulge in [0.2, -0.2] {
        for (lo, hi) in [(4.8, 8.2), (6.6, 7.9), (-8.2, -4.8), (-7.9, -6.6)] {
            let (at, half) = (0.5 * (lo + hi) * eps, 0.5 * (hi - lo) * eps);
            let spread = |by, half| Spread {
                bulge,
                at: (3.0, by),
                half: (0.0, half),
            };
            let clock = std::time::Instant::now();
            let v = drive_to(&cut_prism(at, spread(0.0, half)), 4);
            println!(
                "bulge {bulge} {lo} to {hi}: {} certified, {} refused in {:?}, {:?}",
                v.certified().len(),
                v.refused().len(),
                clock.elapsed(),
                refusals(&v).first()
            );
            for leaf in v.certified() {
                let (a, b) = span(&leaf.box_);
                for f in [0.0, 1.0, 0.5, 0.123, 0.61, 0.9] {
                    let by = a + f * (b - a);
                    let member = cut_prism(at, spread(by, 0.0));
                    let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        certifying_vector(&member, &crate::blocks::run(&member))
                            .map(|v| v.key())
                            .ok()
                    }))
                    .ok()
                    .flatten();
                    if got != Some(v.witness_vector().key()) {
                        red.push(format!(
                            "bulge {bulge} [{lo}, {hi}] ε: leaf {:.3} to {:.3} ε, member at {:.3} ε {}",
                            (at + a) / eps, (at + b) / eps, (at + by) / eps,
                            if got.is_some() { "decides otherwise" } else { "refuses" }
                        ));
                    }
                }
            }
        }
    }
    assert!(red.is_empty(), "{red:#?}");
}
