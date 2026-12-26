//! **A random planar cut, driven over one coordinate**: a unit block less
//! a slid prism over a random convex polygon, one of whose coordinates (or
//! the prism's depth, or a pocket's roof) is the document's variable. What
//! the cut is made of at a value follows from plane geometry alone
//! ([`Cut::made_of`]), so each certified leaf is held to that and to its
//! members built at `f64`: it spans no change of the body.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

// The driver, the read door behind every leaf's decisions, and the
// Boolean whose decisions the leaf replays.
test_utils::gated_to![
    "crates/editor-core/src/drive.rs",
    "crates/geom-core/src/sym/read.rs",
    "crates/geom-core/src/sym.rs",
    "crates/topo/src/boolean/",
    "crates/editor-core/tests/fixture/",
    "crates/editor-core/tests/blocks/",
    "crates/editor-core/tests/m10_3_driver_interval.rs",
];

use crate::fixture::{desc, insert, len, slid, step};
use crate::m10_3_driver_interval::uniform;

use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::{
    Bodies, BodyRead, BooleanValue, Dimension, DocEdit, Formula, FreeVar, LoopEntry, LoopProgram,
    Node, Operand, ProfileDoc, ProfileProgram, RecipeNodeId, UnitSym, ValuePayload, VarName,
};
use geom_core::Tol;
use test_utils::fuzz;

/// A coordinate: stated, or the document's variable.
#[derive(Clone, Copy, Debug)]
enum At {
    K(f64),
    V,
}
use At::{K, V};

impl At {
    fn value(self, v: f64) -> f64 {
        match self {
            K(k) => k,
            V => v,
        }
    }

    fn formula(self) -> Formula {
        match self {
            K(k) => len(k),
            V => Formula::named(VarName::from_static("v"), Dimension::Length),
        }
    }
}

#[derive(Clone, Debug)]
struct Cut {
    /// The tool's section, counterclockwise.
    tool: Vec<[At; 2]>,
    /// The tool's height from `z = −1`; the block stands on `[0, 1]`.
    depth: At,
    /// The roof of a pocket cut from below over `x ∈ [0.4, 0.6]`, right
    /// through in `z`. A tool under one is a wall from its first corner to
    /// its second across the whole block, everything above it gone.
    roof: Option<At>,
    nominal: f64,
    half: f64,
}

type P = [f64; 2];

const BLOCK: [P; 4] = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
const POCKET: [f64; 2] = [0.4, 0.6];

/// Twice the signed area of `a, b, q`.
fn turn(a: P, b: P, q: P) -> f64 {
    (b[0] - a[0]) * (q[1] - a[1]) - (b[1] - a[1]) * (q[0] - a[0])
}

fn sides(p: &[P]) -> impl Iterator<Item = (P, P)> + '_ {
    (0..p.len()).map(|i| (p[i], p[(i + 1) % p.len()]))
}

impl Cut {
    fn section(&self, v: f64) -> Vec<P> {
        self.tool.iter().map(|q| q.map(|x| x.value(v))).collect()
    }

    /// Whether the section is convex by a margin over the whole box.
    fn is_convex(&self) -> bool {
        (0..=40).all(|k| {
            let p = self.section(self.nominal + self.half * (f64::from(k) / 20.0 - 1.0));
            (0..p.len()).all(|i| turn(p[i], p[(i + 1) % p.len()], p[(i + 2) % p.len()]) > 0.02)
        })
    }

    /// **What the body is made of at `v`**: which corners of the block and
    /// of the tool the other holds, which of their sides cross, how deep
    /// the tool reaches where it meets the block at all, and on each side
    /// of the pocket whether its roof stands under what the tool left. Two
    /// values with one answer have one body, cell for cell.
    fn made_of(&self, v: f64) -> Vec<bool> {
        let p = self.section(v);
        let holds = |poly: &[P], q: P| sides(poly).all(|(a, b)| turn(a, b, q) > 0.0);
        let mut out: Vec<bool> = Vec::new();
        out.extend(p.iter().map(|&q| holds(&BLOCK, q)));
        out.extend(BLOCK.iter().map(|&q| holds(&p, q)));
        for (a, b) in sides(&p) {
            out.extend(sides(&BLOCK).map(|(e, f)| {
                turn(a, b, e) * turn(a, b, f) < 0.0 && turn(e, f, a) * turn(e, f, b) < 0.0
            }));
        }
        let meets = out.contains(&true);
        let top = self.depth.value(v) - 1.0;
        out.extend([meets && top > 0.0, meets && top < 1.0]);
        if let Some(roof) = self.roof.map(|r| r.value(v)) {
            out.push(roof > 0.0);
            for x in POCKET {
                let wall = p[0][1] + (p[1][1] - p[0][1]) * (x - p[0][0]) / (p[1][0] - p[0][0]);
                // What the tool left at `x` stands to here: the wall, or
                // the block's own top where the wall passes over it.
                let left = wall.clamp(0.0, 1.0);
                let through = roof > 0.0 && roof >= left;
                // Which of the three bounds it matters only where the
                // pocket reaches it.
                out.extend([through, through && wall > 0.0, through && wall < 1.0]);
            }
        }
        out
    }

    /// The offsets in the box where [`Self::made_of`] changes: a grid's
    /// cells, bisected.
    fn changes(&self) -> Vec<f64> {
        let at = |i: i32| self.half * (f64::from(i) / 2000.0 - 1.0);
        let made = |o: f64| self.made_of(self.nominal + o);
        (1..=4000)
            .filter(|&i| made(at(i - 1)) != made(at(i)))
            .map(|i| {
                let (mut lo, mut hi, below) = (at(i - 1), at(i), made(at(i - 1)));
                for _ in 0..50 {
                    let mid = 0.5 * (lo + hi);
                    if made(mid) == below {
                        lo = mid
                    } else {
                        hi = mid
                    }
                }
                hi
            })
            .collect()
    }

    /// The document at the variable's value `v`.
    fn doc(&self, v: f64) -> ProfileDoc {
        let doc = ProfileDoc::empty_derived("a-random-cut", Tol::witness());
        let doc = step(
            doc,
            DocEdit::DeclareVar {
                name: VarName::from_static("v"),
                def: editor_core::VarDecl::Free(FreeVar::Continuous {
                    dim: Dimension::Length,
                    value: v,
                    display_unit: UnitSym::canonical_for(Dimension::Length),
                    distribution: Some(uniform(self.half)),
                }),
            },
        )
        .0;
        let prism = |doc, loops, distance| {
            let (doc, profile) = insert(
                doc,
                Node::Profile(ProfileProgram {
                    loops,
                    ids: Vec::new(),
                    on: None,
                }),
            );
            insert(
                doc,
                Node::Extrude {
                    profile: profile.into(),
                    distance,
                    slide: editor_core::straight(),
                },
            )
        };
        let less = |doc, from: RecipeNodeId, tool: RecipeNodeId| {
            let (doc, placed) = slid(doc, from, tool, [0.0, 0.0, -1.0]);
            insert(
                doc,
                Node::Subtract {
                    from: BodyRead::plain(Operand::Node(from)),
                    tool: Bodies::spelled(vec![BodyRead::plain(Operand::Node(placed))]),
                },
            )
        };
        let (doc, stock) = insert(
            doc,
            Node::Profile(desc(vec![BLOCK.map(|[x, y]| (x, y)).to_vec()])),
        );
        let (doc, stock) = insert(
            doc,
            Node::Extrude {
                profile: stock.into(),
                distance: len(1.0),
                slide: editor_core::straight(),
            },
        );
        let q = |i: usize| self.tool[i].map(At::formula);
        let section = match self.tool.len() {
            3 => LoopProgram::polygon_expr([q(0), q(1), q(2)]),
            _ => LoopProgram::polygon_expr([q(0), q(1), q(2), q(3)]),
        };
        let (doc, tool) = prism(doc, vec![LoopEntry::Drawn(section)], self.depth.formula());
        let (doc, cut) = less(doc, stock, tool);
        let Some(roof) = self.roof else { return doc };
        let [a, b] = POCKET;
        let section = LoopProgram::polygon_expr([
            [len(a), len(-1.0)],
            [len(b), len(-1.0)],
            [len(b), roof.formula()],
            [len(a), roof.formula()],
        ]);
        let (doc, pocket) = prism(doc, vec![LoopEntry::Drawn(section)], len(3.0));
        less(doc, cut, pocket).0
    }

    /// The member's faces, edges and vertices at `v`, counted; `None`
    /// where it is not one body.
    fn cells(&self, v: f64) -> Option<[usize; 3]> {
        let ev = crate::blocks::run(&self.doc(v));
        match ev.value(*ev.order.last()?).map(|v| &v.payload) {
            Some(ValuePayload::Boolean(BooleanValue::Body { body, .. })) => {
                let b = body.body();
                Some([b.faces().count(), b.edges().count(), b.vertices().count()])
            }
            _ => None,
        }
    }

    /// A random cut: one corner's coordinate free, a whole side, the
    /// depth, a wall's end over a pocket, or the pocket's roof.
    fn draw(rng: &mut fuzz::Rng) -> Self {
        loop {
            let half = [0.05, 0.1, 0.2, 0.35][rng.below(4)];
            let mut k = |lo: f64, hi: f64| (rng.range(lo, hi) * 1e4).round() / 1e4;
            let wall = |end: At, far: f64| {
                vec![
                    [K(-1.0), end],
                    [K(2.0), K(far)],
                    [K(2.0), K(3.0)],
                    [K(-1.0), K(3.0)],
                ]
            };
            let through = |tool, nominal| Self {
                tool,
                depth: K(3.0),
                roof: None,
                nominal,
                half,
            };
            let cut = match k(0.0, 5.0) {
                f if f < 1.0 => {
                    let mut tool: Vec<[At; 2]> = (0..if f < 0.5 { 3 } else { 4 })
                        .map(|_| [K(k(-1.0, 2.0)), K(k(-1.0, 2.0))])
                        .collect();
                    tool[0][usize::from(k(0.0, 1.0) < 0.5)] = V;
                    through(tool, k(-0.3, 1.3))
                }
                f if f < 2.0 => {
                    let (x0, x1, y1) = (K(k(-0.5, 0.6)), K(k(0.65, 1.5)), K(k(1.5, 2.0)));
                    through(vec![[x0, V], [x1, V], [x1, y1], [x0, y1]], k(-0.3, 1.2))
                }
                f if f < 3.0 => {
                    let (x0, x1) = (K(k(-0.5, 0.4)), K(k(0.6, 1.5)));
                    let (y0, y1, tilt) = (k(-0.5, 0.4), K(k(0.6, 1.5)), k(-0.2, 0.2));
                    let tool = vec![[x0, K(y0)], [x1, K(y0 + tilt)], [x1, y1], [x0, y1]];
                    Self {
                        depth: V,
                        ..through(tool, k(0.8, 2.2))
                    }
                }
                f if f < 4.0 => Self {
                    roof: Some(K(k(0.05, 0.6))),
                    ..through(wall(V, k(0.6, 1.2)), k(-0.2, 0.12))
                },
                _ => Self {
                    roof: Some(V),
                    ..through(wall(K(k(-0.3, 0.3)), 0.9), k(0.05, 0.7))
                },
            };
            if cut.is_convex() {
                return cut;
            }
        }
    }
}

/// **A certified leaf spans no change of the body**, whatever the cut: no
/// value where [`Cut::made_of`] changes lies inside one, and five members
/// across it, built at `f64`, have the witness's cells. A cut whose
/// witness does not build has no leaf and is passed over.
#[test]
fn a_certified_leaf_of_a_random_cut_spans_no_change() {
    let mut rng = fuzz::start("random cut leaves");
    for _ in 0..fuzz::scaled(3) {
        let cut = Cut::draw(&mut rng);
        let doc = cut.doc(cut.nominal);
        let config = DriveConfig {
            max_leaves: 16,
            ..DriveConfig::default()
        };
        let Ok(verdict) = drive(
            &doc,
            &analyzed_box(&doc, &AnalysisPolicy::default()),
            &config,
            &editor_core::Stop::default(),
            Tol::witness(),
        ) else {
            continue;
        };
        println!("{} certified of {cut:?}", verdict.certified().len());
        let (changes, witness) = (cut.changes(), cut.cells(cut.nominal));
        for leaf in verdict.certified() {
            let (_, lo, hi) = leaf.box_.varying().next().expect("the variable varies");
            let spanned: Vec<_> = changes.iter().filter(|&&x| lo < x && x < hi).collect();
            assert!(
                spanned.is_empty(),
                "the leaf [{lo}, {hi}] of {cut:?} spans the change at {spanned:?}: {}",
                fuzz::replay()
            );
            for k in 0..=4 {
                let at = lo + (hi - lo) * f64::from(k) / 4.0;
                assert_eq!(
                    cut.cells(cut.nominal + at),
                    witness,
                    "the member at {at} of the leaf [{lo}, {hi}] of {cut:?}: {}",
                    fuzz::replay()
                );
            }
        }
    }
}
