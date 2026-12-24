//! A document's refusal of a loft whose outlines have different vertex
//! counts: the sentence over a matrix of outlines, the memo, and the
//! change it asks for, followed for each form a loop is written in.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI};

use crate::fixture::{self, insert, len, run, run_with_prior};
use editor_core::{
    Axis3, DocEdit, EvalOptions, Evaluation, Formula, Label, LoftSection, LoopProgram, Node,
    ProfileDoc, ProfileProgram, ProgramArcData, ProgramStep, ProgramTarget, RecipeNodeId,
    StationMove, VarName,
};
use geom_core::Tol;

type Loop = LoopProgram<Formula>;
type Points = Vec<(f64, f64)>;
/// An outline by name: how it is written, and the vertices its author
/// gave it, where they gave any.
type Make = (&'static str, Box<dyn Fn() -> Loop>, Option<usize>);

fn profile(doc: ProfileDoc, loops: Vec<Loop>, label: Option<&str>) -> (ProfileDoc, RecipeNodeId) {
    let (doc, id) = insert(
        doc,
        Node::Profile(ProfileProgram {
            on: None,
            loops,
            ids: Vec::new(),
        }),
    );
    let Some(label) = label else {
        return (doc, id);
    };
    let doc = fixture::step(
        doc,
        DocEdit::SetLabel {
            node: id,
            label: Some(Label::new(label).unwrap()),
        },
    )
    .0;
    (doc, id)
}

fn loft(doc: ProfileDoc, profiles: &[RecipeNodeId]) -> (ProfileDoc, RecipeNodeId) {
    insert(
        doc,
        Node::Loft {
            first: profiles[0].into(),
            then: profiles[1..]
                .iter()
                .zip(1u32..)
                .map(|(&profile, i)| LoftSection {
                    id: None,
                    profile: profile.into(),
                    station: vec![StationMove::Slide {
                        along: Axis3::Z,
                        by: len(f64::from(i)),
                    }],
                })
                .collect(),
            v_degree: Formula::count(1),
            first_id: None,
        },
    )
}

fn said(doc: &ProfileDoc, ev: &Evaluation<f64>, loft: RecipeNodeId) -> String {
    match ev.usable(loft) {
        Ok(_) => "BUILDS".to_owned(),
        Err(_) => ev
            .node_error(loft)
            .expect("the loft refuses")
            .spoken(doc, ev)
            .to_string(),
    }
}

fn of(sections: Vec<Vec<Loop>>) -> String {
    let mut doc = ProfileDoc::empty_derived("loft-review", Tol::witness());
    let mut ids = Vec::new();
    for (loops, name) in sections.into_iter().zip(["A", "B", "C"]) {
        let (d, id) = profile(doc, loops, Some(name));
        doc = d;
        ids.push(id);
    }
    let (doc, l) = loft(doc, &ids);
    said(&doc, &run(&doc, &EvalOptions::default()), l)
}

fn circle(r: f64) -> Loop {
    LoopProgram::circle(0.0, 0.0, r).unwrap()
}
fn split(r: f64, n: u32, phase: f64) -> Loop {
    LoopProgram::circle_split(0.0, 0.0, r, n, phase).unwrap()
}
fn rect(s: f64) -> Loop {
    LoopProgram::rectangle(0.0, 0.0, s, s).unwrap()
}
fn poly(p: &[(f64, f64)]) -> Loop {
    LoopProgram::polygon(p.iter().copied()).unwrap()
}
/// A keyhole's round: one written side and one written arc of 300°.
fn major_arc() -> Loop {
    let pt = |x: f64, y: f64| [len(x), len(y)];
    LoopProgram::Chain(vec![
        ProgramStep::At(pt(-0.5, -0.75_f64.sqrt())),
        ProgramStep::LineTo(ProgramTarget::Point(pt(0.5, -0.75_f64.sqrt()))),
        ProgramStep::ArcTo(ProgramArcData::Center {
            c: pt(0.0, 0.0),
            winding: profile::ArcSweep::Ccw,
            target: ProgramTarget::Start,
        }),
    ])
}
/// Two written semicircles: the arcs a circle lowers to.
fn semicircles() -> Loop {
    let pt = |x: f64, y: f64| [len(x), len(y)];
    let arc = |target| {
        ProgramStep::ArcTo(ProgramArcData::Center {
            c: pt(0.0, 0.0),
            winding: profile::ArcSweep::Ccw,
            target,
        })
    };
    LoopProgram::Chain(vec![
        ProgramStep::At(pt(1.0, 0.0)),
        arc(ProgramTarget::Point(pt(-1.0, 0.0))),
        ProgramStep::Tangent,
        ProgramStep::ArcTo(ProgramArcData::End {
            target: ProgramTarget::StartArriving,
        }),
    ])
}

/// Every pair of outlines, printed; and the claims every sentence keeps:
/// a circle is given no count, every other loop its own, and every
/// recourse aims the changed loop's start.
#[test]
fn the_sentence_over_a_matrix_of_outlines() {
    let tri = || poly(&[(-1.0, -1.0), (1.0, -1.0), (0.0, 1.0)]);
    let makes: Vec<Make> = vec![
        ("circle", Box::new(|| circle(1.0)), None),
        ("split2", Box::new(|| split(1.0, 2, 0.0)), Some(2)),
        ("split4", Box::new(|| split(1.0, 4, 0.0)), Some(4)),
        ("rect", Box::new(|| rect(2.0)), Some(4)),
        ("tri", Box::new(tri), Some(3)),
        ("major", Box::new(major_arc), Some(2)),
        ("semis", Box::new(semicircles), Some(2)),
    ];
    let mut wrong = Vec::new();
    for (a, fa, na) in &makes {
        for (b, fb, nb) in &makes {
            let text = of(vec![vec![fa()], vec![fb()]]);
            println!("{a} / {b}: {text}");
            let ok = if na.unwrap_or(2) == nb.unwrap_or(2) {
                !text.contains("vertex by vertex")
            } else {
                text.contains("starts, but \"A\"")
                    && text.contains("where it should join the start of")
                    && text.contains("is a circle, with no vertices of its own")
                        == (na.is_none() || nb.is_none())
                    && [na, nb].into_iter().flatten().all(|n| {
                        text.contains(&format!("has {n}"))
                            || text.contains(&format!("join the {n} vertices of"))
                    })
            };
            if !ok {
                wrong.push(format!("{a} / {b}: {text}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// **The recourse is the one the loop's form admits, and following it
/// builds a loft that does not twist.** Each row: a pair refused, what
/// the refusal asks, and the pair with that change made. Red where the
/// refusal asks a loop for what its form cannot take, where the change
/// does not build, or where a strut turns past an eighth turn.
#[test]
fn each_form_is_asked_for_what_it_can_take() {
    // The rectangle's start, its lower-left corner, as an angle.
    let corner = -PI + FRAC_PI_2 / 2.0;
    let square = regular(4, 2.0_f64.sqrt(), corner);
    let arcs = |n| regular(n, 1.0, corner);
    let eight = arcs(8);
    // The square with a point on each side.
    let sided: Vec<_> = (0..4)
        .flat_map(|k| {
            let (p, q) = (square[k], square[(k + 1) % 4]);
            [p, ((p.0 + q.0) / 2.0, (p.1 + q.1) / 2.0)]
        })
        .collect();
    type Row = (
        &'static str,
        Loop,
        Loop,
        &'static str,
        (Loop, Points),
        (Loop, Points),
    );
    let on_square = || (rect(2.0), square.clone());
    let as_split = |n| (split(1.0, n, corner), arcs(n));
    let rows: Vec<Row> = vec![
        (
            "a circle",
            rect(2.0),
            circle(1.0),
            "write \"B\" as a split circle of 4 arcs, turned to start where it should \
             join the start of \"A\"",
            on_square(),
            as_split(4),
        ),
        (
            "a circle first",
            circle(1.0),
            poly(&eight),
            "write \"A\" as a split circle of 8 arcs, turned to start where it should \
             join the start of \"B\"",
            as_split(8),
            (poly(&eight), eight.clone()),
        ),
        (
            "a split circle with too few arcs",
            rect(2.0),
            split(1.0, 3, 0.0),
            "split \"B\" into 4 arcs, turned to start where it should join the start of \
             \"A\"",
            on_square(),
            as_split(4),
        ),
        (
            "a split circle with too many arcs",
            split(1.0, 6, 0.0),
            rect(2.0),
            "split \"A\" into 4 arcs, turned to start where it should join the start of \
             \"B\"",
            as_split(4),
            on_square(),
        ),
        (
            "a rectangle",
            rect(2.0),
            poly(&eight),
            "draw \"A\" as a path with 4 more points where the extra vertices of \"B\" should join, \
             starting where it should join the start of \"B\"",
            (drawn(&sided, true), sided.clone()),
            (poly(&eight), eight.clone()),
        ),
        (
            "a path",
            poly(&eight),
            poly(&square),
            "add 4 points to \"B\" where the extra vertices of \"A\" should join, and start it \
             where it should join the start of \"A\"",
            (poly(&eight), eight.clone()),
            (drawn(&sided, true), sided.clone()),
        ),
    ];
    for (name, first, this, asks, a, b) in rows {
        let text = of(vec![vec![first], vec![this]]);
        assert!(
            untagged(&text).ends_with(&format!(". Recourse: {asks}")),
            "{name}: {text}"
        );
        assert_eq!(of(vec![vec![a.0], vec![b.0]]), "BUILDS", "{name}");
        for (&p, &q) in a.1.iter().zip(&b.1) {
            assert!(
                apart(p, q) < FRAC_PI_2 / 2.0,
                "{name}: {p:?} to {q:?} turns"
            );
        }
    }
}

/// **A section with an ellipse is refused for its wall**, whichever
/// section it is in and whatever is opposite, before any vertex is
/// counted: no loft of an ellipse builds yet
/// (`work/splinewall/extrude-loft-and-sweep-mint-the-wall-of-an-ellipse-or-spline-segment.md`).
/// Drawn with circular arcs or with lines, as it asks, the loft builds.
#[test]
fn an_ellipse_is_refused_for_its_wall_and_not_its_vertices() {
    let oval = || LoopProgram::ellipse([0.0, 0.0], [1.0, 0.0], 1.0, 0.5).unwrap();
    let corner = -PI + FRAC_PI_2 / 2.0;
    let eight = || poly(&regular(8, 1.0, corner));
    // What is opposite, and the ellipse's section with arcs or lines.
    let opposite: [(&str, Loop, Loop); 4] = [
        ("an ellipse", split(1.0, 4, corner), split(1.0, 4, corner)),
        ("a split circle", split(1.0, 5, 0.0), split(0.7, 5, 0.0)),
        ("a rectangle", rect(2.0), split(1.0, 4, corner)),
        ("a path", eight(), poly(&regular(8, 0.7, corner))),
    ];
    for (name, other, redrawn) in opposite {
        let beside = if name == "an ellipse" {
            oval()
        } else {
            other.clone()
        };
        for [first, this] in [[oval(), beside.clone()], [beside, oval()]] {
            let text = of(vec![vec![first], vec![this]]);
            assert!(
                text.contains("is an ellipse arc, whose wall the kernel does not build yet")
                    && text.ends_with("Recourse: draw that side with lines and circular arcs")
                    && !text.contains("vertex by vertex"),
                "{name}: {text}"
            );
        }
        assert_eq!(of(vec![vec![redrawn], vec![other]]), "BUILDS", "{name}");
    }
}

/// `text` with the tag after each label left out.
fn untagged(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some((before, after)) = rest.split_once("\" (") {
        out.push_str(before);
        out.push('"');
        rest = after.split_once(')').expect("a tag closes").1;
    }
    out + rest
}

/// **A point on a straight side drawn by `line to` is refused by the
/// profile, whose refusal says how to continue straight.** Red where it
/// names only the turn's levers.
#[test]
fn a_point_on_a_side_by_line_to_is_told_to_continue_straight() {
    let mut side = regular(4, 2.0_f64.sqrt(), -PI * 0.75);
    side.insert(1, (0.0, -1.0));
    let doc = ProfileDoc::empty_derived("loft-review-side", Tol::witness());
    let (doc, id) = profile(doc, vec![drawn(&side, false)], Some("A"));
    let text = said(&doc, &run(&doc, &EvalOptions::default()), id);
    assert!(
        text.contains("to continue straight, .continue_to(p)"),
        "{text}"
    );
}

/// Holes, three sections, blocks, and holes written before the outer.
#[test]
fn the_sentence_over_holes_and_three_sections() {
    let hole_sq = || rect(0.5);
    println!(
        "holes n: {}",
        of(vec![vec![rect(4.0), circle(0.5)], vec![rect(4.0)]])
    );
    let first = of(vec![
        vec![circle(0.5), rect(4.0)],
        vec![rect(4.0), hole_sq()],
    ]);
    println!("hole first: {first}");
    // Each side's loop by its own profile's number: A wrote its hole
    // first.
    assert!(
        first.contains("loop 0 of \"A\"")
            && first.contains("loop 1 of \"B\"")
            && first.contains("is a circle"),
        "{first}"
    );
    let last = of(vec![vec![rect(4.0)], vec![rect(3.0)], vec![circle(1.0)]]);
    println!("third: {last}");
    assert!(last.contains("\"C\"") && !last.contains("\"B\""), "{last}");
    let at = |x: f64, body: &dyn Fn(f64) -> Loop| body(x);
    let c = |x| LoopProgram::circle(x, 0.0, 0.3).unwrap();
    let s = |x| LoopProgram::rectangle(x, 0.0, 0.4, 0.4).unwrap();
    let second = of(vec![
        vec![rect(4.0), at(-1.0, &c), at(1.0, &c)],
        vec![rect(4.0), at(-1.0, &c), at(1.0, &s)],
    ]);
    println!("second hole: {second}");
    assert!(second.contains("loop 2 of \"A\""), "{second}");
}

/// A hole repeated with `each` is a circle by the loop it repeats.
#[test]
fn a_repeated_circle_hole_reads_as_a_circle() {
    let doc = ProfileDoc::empty_derived("loft-review-each", Tol::witness());
    let (doc, k) = fixture::index_of(doc, "k", Formula::count(2), None);
    let _ = k;
    let k_name = doc.var_named("k").unwrap();
    let names = std::collections::BTreeMap::from([(
        VarName::new("k").unwrap(),
        editor_core::Dimension::Count,
    )]);
    let x = editor_core::parse_formula("scalar(k) * 1 m", &names).unwrap();
    let each = Loop::Each {
        index: Formula::var(k_name, editor_core::Dimension::Count),
        body: Box::new(Loop::Circle {
            centre: [x, len(0.0)],
            radius: len(0.3),
        }),
    };
    let (doc, a) = profile(doc, vec![rect(4.0), each], Some("A"));
    let s = |x| LoopProgram::rectangle(x, 0.0, 0.4, 0.4).unwrap();
    let (doc, b) = profile(doc, vec![rect(4.0), s(0.0), s(1.0)], Some("B"));
    let (doc, l) = loft(doc, &[a, b]);
    let text = said(&doc, &run(&doc, &EvalOptions::default()), l);
    println!("each: {text}");
    assert!(
        text.contains("loop 1 of \"A\"") && text.contains("is a circle"),
        "{text}"
    );
}

/// Unlabelled profiles, and two that share one label.
#[test]
fn the_names_said_of_unlabelled_and_twin_profiles() {
    for (x, y) in [(None, None), (Some("P"), Some("P"))] {
        let doc = ProfileDoc::empty_derived("loft-review-names", Tol::witness());
        let (doc, a) = profile(doc, vec![rect(2.0)], x);
        let (doc, b) = profile(doc, vec![split(1.0, 3, 0.0)], y);
        let (doc, l) = loft(doc, &[a, b]);
        println!(
            "{x:?}: {}",
            said(&doc, &run(&doc, &EvalOptions::default()), l)
        );
    }
}

/// **A circle re-drawn as a circle split in two is read afresh**: the
/// geometry is bit for bit the same, so a run over the prior would keep
/// "is a circle" if the key did not hold how the loop is written.
#[test]
fn a_circle_split_after_a_landed_run_is_counted_afresh() {
    let doc = ProfileDoc::empty_derived("loft-review-memo", Tol::witness());
    let (doc, a) = profile(doc, vec![rect(2.0)], Some("A"));
    let (doc, b) = profile(doc, vec![circle(1.0)], Some("B"));
    let (doc, l) = loft(doc, &[a, b]);
    let prior = run(&doc, &EvalOptions::default());
    assert!(said(&doc, &prior, l).contains("is a circle"));
    let split_doc = fixture::step(
        doc.clone(),
        DocEdit::SetProgram {
            node: b,
            loops: vec![split(1.0, 2, 0.0)],
            ids: vec![vec![None]],
            fresh: Vec::new(),
        },
    )
    .0;
    let warm = run_with_prior(&split_doc, &prior);
    assert_eq!(
        said(&split_doc, &warm, l),
        said(&split_doc, &run(&split_doc, &EvalOptions::default()), l)
    );
    assert!(said(&split_doc, &warm, l).contains("has 2."));
    let back = run_with_prior(&doc, &warm);
    assert!(said(&doc, &back, l).contains("is a circle"));
}

/// **There is a way through for a circle, and a person has the verb for
/// it** ("split circle", `n = 4`, phase -0.75 pi rad): it lofts to the
/// square, untwisted, either way up, and the refusal does not say there
/// is none.
#[test]
fn a_circle_split_at_the_corners_lofts_to_the_square() {
    // A rectangle starts at its lower-left corner: -135 degrees.
    let start = -PI + FRAC_PI_2 / 2.0;
    for order in [false, true] {
        let mut sections = vec![vec![rect(2.0)], vec![split(1.0, 4, start)]];
        if order {
            sections.reverse();
        }
        assert_eq!(of(sections), "BUILDS");
    }
    let said = of(vec![vec![rect(2.0)], vec![circle(1.0)]]);
    assert!(!said.contains("no way through"), "{said}");
}

/// **A `rectangle` holds no points to add to**: its one row is the whole
/// loop (the pane greys "Insert step after" there), and its start is
/// fixed.
#[test]
fn a_rectangle_is_not_asked_for_points_it_cannot_take() {
    let said = of(vec![vec![rect(2.0)], vec![poly(&regular(8, 1.0, 0.0))]]);
    assert!(!said.contains("add 4 points to \"A\""), "{said}");
}

/// **An unstationed section is numbered as the pane numbers it**: the
/// loft's second section is "section 2" (`LoftFault::EmptyStation`).
#[test]
fn an_unstationed_section_is_numbered_from_one() {
    let doc = ProfileDoc::empty_derived("loft-review-station", Tol::witness());
    let (doc, a) = profile(doc, vec![rect(2.0)], Some("A"));
    let (doc, b) = profile(doc, vec![rect(1.0)], Some("B"));
    let edit = DocEdit::InsertNode {
        node: Box::new(Node::Loft {
            first: a.into(),
            then: vec![LoftSection {
                id: None,
                profile: b.into(),
                station: Vec::new(),
            }],
            v_degree: Formula::count(1),
            first_id: None,
        }),
        fresh: Vec::new(),
    };
    let refused = editor_core::apply(&doc, &edit, Tol::witness()).expect_err("no station");
    let said = refused.to_string();
    assert!(said.contains("section 2 "), "{said}");
}

/// An outline as the profile editor writes it, one row a point: a point
/// on a side is drawn `straight` by `continue_to`, or by a second
/// `line_to` where not.
fn drawn(p: &[(f64, f64)], straight: bool) -> Loop {
    let n = p.len();
    let turns = |k: usize| {
        let (a, b, c) = (p[(k + n - 1) % n], p[k % n], p[(k + 1) % n]);
        ((b.0 - a.0) * (c.1 - b.1) - (b.1 - a.1) * (c.0 - b.0)).abs() > 1e-9
    };
    let pt = |q: (f64, f64)| [len(q.0), len(q.1)];
    let mut steps = vec![ProgramStep::At(pt(p[0]))];
    let targets = p[1..]
        .iter()
        .map(|&q| ProgramTarget::Point(pt(q)))
        .chain([ProgramTarget::Start]);
    // `from` is the vertex each leg leaves.
    for (from, target) in targets.enumerate() {
        steps.push(if from > 0 && straight && !turns(from) {
            ProgramStep::ContinueTo(target)
        } else {
            ProgramStep::LineTo(target)
        });
    }
    LoopProgram::Chain(steps)
}

/// `n` corners of a regular polygon of circumradius `r`, from `start`.
fn regular(n: u32, r: f64, start: f64) -> Vec<(f64, f64)> {
    (0..n)
        .map(|k| start + 2.0 * PI * f64::from(k) / f64::from(n))
        .map(|a| (r * a.cos(), r * a.sin()))
        .collect()
}

fn angle(p: (f64, f64)) -> f64 {
    p.1.atan2(p.0)
}
fn apart(p: (f64, f64), q: (f64, f64)) -> f64 {
    let d = (angle(p) - angle(q)).rem_euclid(2.0 * PI);
    d.min(2.0 * PI - d)
}

/// The poorer outline with a point added per extra vertex of `rich`, on
/// the side under it, both started at vertices that join: what the
/// refusal asks. The corners join the order-keeping choice that turns
/// least.
fn advised(poor: &[(f64, f64)], rich: &[(f64, f64)]) -> (Points, Points) {
    let (n, m) = (poor.len(), rich.len());
    let mut best: Option<(f64, usize, Vec<usize>)> = None;
    for turn in 0..m {
        for mask in 0u32..(1 << m) {
            if mask.count_ones() as usize != n || mask & 1 == 0 {
                continue;
            }
            let at: Vec<usize> = (0..m).filter(|k| mask >> k & 1 == 1).collect();
            let cost = at
                .iter()
                .zip(poor)
                .map(|(&k, &p)| apart(p, rich[(k + turn) % m]).powi(2))
                .sum::<f64>();
            if best.as_ref().is_none_or(|(c, ..)| cost < *c - 1e-12) {
                best = Some((cost, turn, at));
            }
        }
    }
    let (_, turn, at) = best.unwrap();
    let rich: Vec<_> = (0..m).map(|k| rich[(k + turn) % m]).collect();
    let mut out = Vec::new();
    for (i, &k) in at.iter().enumerate() {
        let gap = at.get(i + 1).copied().unwrap_or(m) - k;
        let (a, b) = (poor[i], poor[(i + 1) % n]);
        for j in 0..gap {
            let t = j as f64 / gap as f64;
            out.push((a.0 + t * (b.0 - a.0), a.1 + t * (b.1 - a.1)));
        }
    }
    (out, rich)
}

/// Ten pairs that differ in different ways: the refused pair, and the
/// pair the advice makes of it. Prints each; red where one the advice
/// makes does not build or a strut turns past a quarter turn.
#[test]
fn the_advice_followed_for_ten_pairs() {
    let square = regular(4, 1.4, -PI * 0.75);
    let tri = regular(3, 1.2, -PI * 5.0 / 6.0);
    let ell = vec![
        (-1.0, -1.0),
        (1.0, -1.0),
        (1.0, 0.0),
        (0.2, 0.0),
        (0.2, 1.0),
        (-1.0, 1.0),
    ];
    let wide = vec![(-2.0, -0.5), (2.0, -0.5), (2.0, 0.5), (-2.0, 0.5)];
    let pairs = [
        ("triangle/square", tri.clone(), square.clone()),
        ("triangle/pentagon", tri.clone(), regular(5, 1.0, -PI / 2.0)),
        ("triangle/hexagon", tri.clone(), regular(6, 1.0, 0.0)),
        (
            "square/pentagon",
            square.clone(),
            regular(5, 1.0, -PI / 2.0),
        ),
        ("square/hexagon", square.clone(), regular(6, 1.0, 0.0)),
        ("square/octagon", square.clone(), regular(8, 1.0, 0.0)),
        ("square/ell", square.clone(), ell),
        ("wide/hexagon", wide.clone(), regular(6, 1.0, 0.0)),
        ("wide/pentagon", wide, regular(5, 1.0, -PI / 2.0)),
        (
            "hexagon/square started elsewhere",
            regular(4, 1.4, PI * 0.25),
            regular(6, 1.0, 0.0),
        ),
    ];
    let mut wrong = Vec::new();
    for (name, poor, rich) in pairs {
        assert!(of(vec![vec![poly(&poor)], vec![poly(&rich)]]).contains("Recourse: add"));
        let (p, q) = advised(&poor, &rich);
        let turn = p
            .iter()
            .zip(&q)
            .map(|(&a, &b)| apart(a, b))
            .fold(0.0, f64::max);
        for straight in [false, true] {
            let text = of(vec![vec![drawn(&p, straight)], vec![poly(&q)]]);
            println!(
                "{name} straight={straight} turn={:.0} deg: {:.330}",
                turn.to_degrees(),
                text
            );
            if straight && (text != "BUILDS" || turn > FRAC_PI_2) {
                wrong.push(format!("{name}: {text:.300}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// `rich` as written, its start fixed, and `poor` with a point per extra
/// vertex, started where it joins the start of `rich`, wherever on its
/// outline that is: the change as the refusal words it.
fn started_at_the_others(poor: &[(f64, f64)], rich: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let (n, m) = (poor.len(), rich.len());
    let mut best: Option<(f64, Vec<(f64, f64)>)> = None;
    for shift in 0..n {
        for mask in 0u32..(1 << m) {
            if mask.count_ones() as usize != n {
                continue;
            }
            let at: Vec<usize> = (0..m).filter(|k| mask >> k & 1 == 1).collect();
            let mut out = vec![(0.0, 0.0); m];
            for i in 0..n {
                let (k, next) = (at[i], at[(i + 1) % n] + if i + 1 == n { m } else { 0 });
                let (a, b) = (poor[(i + shift) % n], poor[(i + shift + 1) % n]);
                for j in k..next {
                    let t = (j - k) as f64 / (next - k) as f64;
                    out[j % m] = (a.0 + t * (b.0 - a.0), a.1 + t * (b.1 - a.1));
                }
            }
            let cost = out
                .iter()
                .zip(rich)
                .map(|(&p, &q)| apart(p, q))
                .fold(0.0, f64::max);
            if best.as_ref().is_none_or(|(c, _)| cost < c - 1e-9) {
                best = Some((cost, out));
            }
        }
    }
    best.unwrap().1
}

/// `p` drawn as rows, each point on a side by `continue_to`, the seam's
/// too where the start is on one.
fn drawn_from_anywhere(p: &[(f64, f64)]) -> Loop {
    let n = p.len();
    let (a, b, c) = (p[n - 1], p[0], p[1]);
    let on_a_side = ((b.0 - a.0) * (c.1 - b.1) - (b.1 - a.1) * (c.0 - b.0)).abs() < 1e-9;
    let LoopProgram::Chain(mut steps) = drawn(p, true) else {
        unreachable!()
    };
    if on_a_side {
        let last = steps.pop().unwrap();
        steps.push(match last {
            ProgramStep::ContinueTo(_) => ProgramStep::ContinueTo(ProgramTarget::StartArriving),
            _ => ProgramStep::LineTo(ProgramTarget::StartArriving),
        });
    }
    LoopProgram::Chain(steps)
}

/// Every pair of a circle, split circles, a rectangle and paths, as an
/// outline and as a hole: the recourse names what the form takes, and
/// following it builds with no strut past a quarter turn.
#[test]
fn every_pair_of_forms_followed_as_worded() {
    let corner = -PI * 0.75;
    let square = regular(4, 2.0_f64.sqrt(), corner);
    type Shape = (&'static str, Loop, usize, Vec<(f64, f64)>);
    let mut shapes: Vec<Shape> = vec![
        ("circle", circle(1.0), 2, regular(2, 1.0, 0.0)),
        ("rect", rect(2.0), 4, square),
    ];
    for n in [3, 6] {
        shapes.push((
            "split",
            split(1.0, n, 0.3),
            n as usize,
            regular(n, 1.0, 0.3),
        ));
    }
    for (n, start) in [(3, -2.6), (5, 0.4), (8, 1.2)] {
        let p = regular(n, 1.1, start);
        shapes.push(("path", poly(&p), n as usize, p));
    }
    let mut wrong = Vec::new();
    for (af, al, an, ap) in &shapes {
        for (bf, bl, bn, bp) in &shapes {
            if an == bn {
                continue;
            }
            for hole in [false, true] {
                let with = |l: Loop| {
                    if hole { vec![rect(9.0), l] } else { vec![l] }
                };
                let text = untagged(&of(vec![with(al.clone()), with(bl.clone())]));
                let asked = text.split_once("Recourse: ").map_or("", |t| t.1);
                let whole = |s: &str| {
                    if hole {
                        format!("loop 1 of \"{s}\"")
                    } else {
                        format!("\"{s}\"")
                    }
                };
                let first = ["write ", "split ", "draw ", "add "].iter().any(|v| {
                    asked.starts_with(&format!("{v}{}", whole("A")))
                        || asked.starts_with("add ")
                            && asked.contains(&format!("to {} where the extra", whole("A")))
                });
                let (form, from, other, on) = if first {
                    (*af, ap, bp, *bn)
                } else {
                    (*bf, bp, ap, *an)
                };
                let verb = asked.split(' ').next().unwrap();
                let fits = matches!(
                    (form, verb),
                    ("circle", "write") | ("split", "split") | ("rect", "draw") | ("path", "add")
                );
                let (changed, stands) = if matches!(form, "circle" | "split") {
                    let (on, start) = (on as u32, angle(other[0]));
                    (split(1.0, on, start), regular(on, 1.0, start))
                } else if from.len() > on {
                    wrong.push(format!("{af}{an}/{bf}{bn}: asks the richer: {text}"));
                    continue;
                } else {
                    let points = started_at_the_others(from, other);
                    (drawn_from_anywhere(&points), points)
                };
                let turn = stands
                    .iter()
                    .zip(other)
                    .map(|(&p, &q)| apart(p, q))
                    .fold(0.0, f64::max);
                let after = if first {
                    vec![with(changed), with(bl.clone())]
                } else {
                    vec![with(al.clone()), with(changed)]
                };
                let built = of(after);
                if !fits || built != "BUILDS" || turn > FRAC_PI_2 {
                    wrong.push(format!(
                        "{af}{an}/{bf}{bn} hole={hole}: {asked} => {built:.260}"
                    ));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} wrong: {wrong:#?}", wrong.len());
}

/// **A loft's sections are all asked for one count, so following each
/// refusal in turn ends.** Every order of a circle, a rectangle and a
/// hexagon, as outlines and as holes: each step makes the change as it is
/// worded, and the loft builds within one step a section. Red where the
/// pair is chosen without the other sections: a circle first is sent
/// from 4 arcs to 6 and back.
#[test]
fn three_sections_of_different_counts_come_to_one() {
    let corner = -PI * 0.75;
    // A section as it stands: how it is written, and its vertices.
    // The hexagon is the smallest: at the circle's own size a wall turns
    // from convex to concave along an edge, which the loft refuses.
    let hexagon = regular(6, 0.7, corner);
    let square = regular(4, 2.0_f64.sqrt(), corner);
    let start = [
        ("circle", circle(1.0), regular(2, 1.0, 0.0)),
        ("rect", rect(2.0), square),
        ("path", poly(&hexagon), hexagon),
    ];
    let orders = [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ];
    for hole in [false, true] {
        for order in orders {
            let mut sections: Vec<_> = order.iter().map(|&k| start[k].clone()).collect();
            let names = order.map(|k| start[k].0);
            let mut steps = Vec::new();
            loop {
                let text = untagged(&of(sections
                    .iter()
                    .map(|(_, l, _)| {
                        if hole {
                            vec![rect(9.0), l.clone()]
                        } else {
                            vec![l.clone()]
                        }
                    })
                    .collect()));
                if text == "BUILDS" {
                    break;
                }
                let ask = text
                    .split_once("Recourse: ")
                    .expect("a recourse")
                    .1
                    .to_owned();
                assert!(
                    text.contains("vertex by vertex") && steps.len() < sections.len(),
                    "{names:?}, hole {hole}: {steps:#?}, then {text}"
                );
                // The two sections by their places in the advice: the one
                // to change is named first, the one to join last.
                let named: Vec<usize> = ask
                    .match_indices('"')
                    .step_by(2)
                    .map(|(at, _)| usize::from(ask.as_bytes()[at + 1] - b'A'))
                    .collect();
                let (from, to) = (named[0], *named.last().expect("two names"));
                let joined = sections[to].2.clone();
                let n = joined.len();
                sections[from] = if ask.contains(&format!("{n} arcs")) {
                    let n = u32::try_from(n).expect("a small count");
                    let start = angle(joined[0]);
                    ("split", split(1.0, n, start), regular(n, 1.0, start))
                } else {
                    let short = n - sections[from].2.len();
                    assert!(
                        ask.contains(&format!("{short} more point"))
                            || ask.contains(&format!("add {short} point")),
                        "{ask}"
                    );
                    let points = started_at_the_others(&sections[from].2, &joined);
                    ("path", drawn_from_anywhere(&points), points)
                };
                steps.push(ask);
            }
            println!("{names:?}, hole {hole}: {steps:#?}");
            assert!(!steps.is_empty(), "{names:?}: refused as given");
        }
    }
}
