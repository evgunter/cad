//! Review probes of PR 12470. They print tables, and assert little, so the
//! same file runs on the merge base.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stdout, clippy::type_complexity, clippy::too_many_arguments)]

use crate::fixture::{self, ang, len};
use editor_core::test_support::{AnyEvaluate, evaluate_any};
use editor_core::*;
use geom_core::test_support::RawEnds;
use geom_core::{Bounds, Dual64, DualInterval, Interval, RigidMotion, Tol, Vec3};

const THICK: f64 = 0.01;
const APART: f64 = 0.005;
const GAP: MeasurePrimitive<u32> = MeasurePrimitive::Gap { outer: 0, inner: 1 };

type P = (f64, f64);

fn poly(p: &[P]) -> LoopProgram<Formula> {
    LoopProgram::polygon(p.iter().copied()).unwrap()
}
fn l2(p: P) -> [Formula; 2] {
    [len(p.0), len(p.1)]
}
fn to(p: P) -> ProgramTarget<Formula> {
    ProgramTarget::Point(l2(p))
}
fn via(q: P, p: P) -> ProgramStep<Formula> {
    ProgramStep::ArcTo(ProgramArcData::Via { q: l2(q), target: to(p) })
}
fn arc(c: P, r: f64, a: f64, b: f64, n: usize) -> Vec<P> {
    (0..=n)
        .map(|i| a + (b - a) * i as f64 / n as f64)
        .map(|t| (c.0 + r * t.cos(), c.1 + r * t.sin()))
        .collect()
}

/// A shape: its loops, and each loop's points, the outer counterclockwise
/// and holes clockwise.
struct Shape {
    name: &'static str,
    loops: Vec<LoopProgram<Formula>>,
    pts: Vec<Vec<P>>,
}

fn shapes(s: f64, o: P) -> Vec<Shape> {
    use core::f64::consts::{PI, TAU};
    let at = |x: f64, y: f64| (o.0 + s * x, o.1 + s * y);
    let n = 20_000;
    let rev = |mut v: Vec<P>| {
        v.reverse();
        v
    };
    let sq = vec![at(-1., -1.), at(1., -1.), at(1., 1.), at(-1., 1.)];
    let ell = vec![at(0., 0.), at(3., 0.), at(3., 0.2), at(0.2, 0.2), at(0.2, 3.), at(0., 3.)];
    let half = Shape {
        name: "half disc",
        loops: vec![LoopProgram::Chain(vec![
            ProgramStep::Start(l2(at(0., -1.))),
            via(at(1., 0.), at(0., 1.)),
            ProgramStep::LineTo(ProgramTarget::Start),
        ])],
        pts: vec![arc(o, s, -PI / 2., PI / 2., n)],
    };
    let b = 0.3_f64; // nearly full arc: a gap of 2b rad
    let g = |t: f64| at(t.cos(), t.sin());
    let most = Shape {
        name: "nearly full arc",
        loops: vec![LoopProgram::Chain(vec![
            ProgramStep::Start(l2(g(b))),
            via(g(PI), g(TAU - b)),
            ProgramStep::LineTo(ProgramTarget::Start),
        ])],
        pts: vec![arc(o, s, b, TAU - b, n)],
    };
    // A plate whose right side is an arc of sagitta 1e-3 over a chord of 2.
    let (sag, hc) = (1e-3_f64, 1.0_f64);
    let r = (hc * hc + sag * sag) / (2. * sag);
    let c = (1. + sag - r, 0.);
    let w = (hc / r).asin();
    let mut flat_pts: Vec<P> = arc((0., 0.), r, -w, w, n).iter().map(|p| at(p.0 + c.0, p.1)).collect();
    flat_pts.extend([at(-1., 1.), at(-1., -1.)]);
    let flat = Shape {
        name: "slight bulge",
        loops: vec![LoopProgram::Chain(vec![
            ProgramStep::Start(l2(at(1., -1.))),
            via(at(1. + sag, 0.), at(1., 1.)),
            ProgramStep::LineTo(to(at(-1., 1.))),
            ProgramStep::LineTo(to(at(-1., -1.))),
            ProgramStep::LineTo(ProgramTarget::Start),
        ])],
        pts: vec![flat_pts],
    };
    let holed = Shape {
        name: "holed off centre",
        loops: vec![
            poly(&sq),
            LoopProgram::Circle { centre: l2(at(0.4, 0.)), radius: len(0.5 * s) },
        ],
        pts: vec![sq.clone(), rev(arc(at(0.4, 0.), 0.5 * s, 0., TAU, n))],
    };
    vec![
        Shape { name: "square", loops: vec![poly(&sq)], pts: vec![sq] },
        Shape { name: "L (centroid off it)", loops: vec![poly(&ell)], pts: vec![ell] },
        Shape {
            name: "sliver",
            loops: vec![poly(&[at(-1., -1e-4), at(1., -1e-4), at(1., 1e-4), at(-1., 1e-4)])],
            pts: vec![vec![at(-1., -1e-4), at(1., -1e-4), at(1., 1e-4), at(-1., 1e-4)]],
        },
        Shape {
            name: "disc",
            loops: vec![LoopProgram::Circle { centre: l2(o), radius: len(s) }],
            pts: vec![arc(o, s, 0., TAU, n)],
        },
        half,
        most,
        flat,
        holed,
    ]
}

/// Extents along `e` and the centroid, about `o`.
fn exact(pts: &[Vec<P>], e: P, o: P) -> (f64, f64, P) {
    let along = |p: &P| (p.0 - o.0) * e.0 + (p.1 - o.1) * e.1;
    let all = || pts.iter().flatten().map(along);
    let (lo, hi) = (all().fold(f64::MAX, f64::min), all().fold(f64::MIN, f64::max));
    let (mut a, mut m) = (0., (0., 0.));
    for l in pts {
        for i in 0..l.len() {
            let (p, q) = (l[i], l[(i + 1) % l.len()]);
            let (p, q) = ((p.0 - o.0, p.1 - o.1), (q.0 - o.0, q.1 - o.1));
            let k = p.0 * q.1 - p.1 * q.0;
            a += k;
            m = (m.0 + k * (p.0 + q.0) / 3., m.1 + k * (p.1 + q.1) / 3.);
        }
    }
    (lo, hi, (m.0 / a, m.1 / a))
}

fn prism(doc: ProfileDoc, loops: Vec<LoopProgram<Formula>>) -> (ProfileDoc, RecipeNodeId) {
    let (doc, profile) = fixture::insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: loops.into_iter().map(Into::into).collect(),
            ids: Vec::new(),
            on: None,
        }),
    );
    fixture::insert(
        doc,
        Node::Extrude { profile: profile.into(), distance: len(THICK), slide: straight() },
    )
}

fn run<T: AnyEvaluate>(doc: &ProfileDoc, o: &EvalOptions) -> Evaluation<T> {
    evaluate_any::<T>(doc, None, &CancelToken::new(), o, Tol::witness())
}

fn cap(ev: &Evaluation<f64>, site: RecipeNodeId, of: RecipeNodeId, end: CapEnd) -> SitedRef {
    let own = NamePat::of_kind(EntityKind::Face).seg(SegPat::tag(SegTag::Cap).side(end));
    if let Some(e) = ev.node_error(of) {
        panic!("UNBUILT {:?}", e.kind);
    }
    let mut found = editor_core::test_support::selected(ev, of, &Selector::of(own));
    SitedRef::new(site, found.remove(0))
}

fn fresh() -> ProfileDoc {
    ProfileDoc::empty(DocumentId::derive("review-12470"), Tol::witness())
}

/// The reading of `primitive` of a big square under `shape`, leaned by
/// `theta` about the in-plane `d`, the whole at `world`. With `swap` the
/// leaned shape is the outer.
fn posed(
    under: f64,
    shape: Vec<LoopProgram<Formula>>,
    o: P,
    d: P,
    theta: f64,
    world: &RigidMotion<f64>,
    swap: bool,
) -> Result<f64, String> {
    let (doc, a) = prism(fresh(), vec![poly(&[(-under, -under), (under, -under), (under, under), (-under, under)])]);
    let (doc, b) = prism(doc, shape);
    let (doc, lower) = fixture::in_world(doc, a, world);
    let axis = geom::stated_direction(Vec3::new(d.0, d.1, 0.));
    let lean = RigidMotion::rotation(axis, theta).unwrap();
    let back = RigidMotion::translation(Vec3::new(-o.0, -o.1, 0.)).unwrap();
    let up = RigidMotion::translation(Vec3::new(0., 0., THICK + APART)).unwrap();
    let at = compose(world, &compose(&up, &compose(&lean, &back)));
    let (doc, upper) = fixture::in_world(doc, b, &at);
    let ev = run::<f64>(&doc, &EvalOptions::default());
    let mut refs = vec![cap(&ev, lower, a, CapEnd::End), cap(&ev, upper, b, CapEnd::Start)];
    if swap {
        refs.reverse();
    }
    let (doc, m) = fixture::measure_node(&doc, GAP, refs);
    let ev = run::<f64>(&doc, &EvalOptions::default());
    match fixture::reading(&doc, &ev, fixture::output(&doc, m)) {
        Some(x) => Ok(x),
        None => Err(ev.node_error(m).map_or("?".into(), |e| format!("{:?}", e.kind).chars().take(40).collect())),
    }
}

fn compose(a: &RigidMotion<f64>, b: &RigidMotion<f64>) -> RigidMotion<f64> {
    a.then_after(b)
}
trait After {
    fn then_after(&self, b: &Self) -> Self;
}
impl After for RigidMotion<f64> {
    fn then_after(&self, b: &Self) -> Self {
        RigidMotion::compose(*self, *b).unwrap()
    }
}

/// Claims 1 to 4 at f64.
#[test]
fn r1_verdicts_and_numbers() {
    let eps = Tol::witness().eps();
    println!("eps {eps:e}");
    let tilted = RigidMotion::rotation_then_translation(
        geom::stated_direction(Vec3::new(1., 2., -0.7)),
        1.1,
        Vec3::new(250., -120., 20.),
    )
    .unwrap();
    let here = RigidMotion::identity();
    let (mut wrong_reads, mut wrong_refusals, mut n) = (0, 0, 0);
    for s in [1e-5, 1e-2, 1.0, 50.0] {
        if s < 1e4 * eps {
            continue;
        }
        for off in [0.0, if s > 2. { 3.0 } else { 30.0 }] {
            for (w, world) in [("here", &here), ("far off, turned", &tilted)] {
                let o = (off * s, -0.5 * off * s);
                let mut worst = (0.0_f64, "");
                for i in 0..shapes(s, o).len() {
                    for d in [(0., 1.), (0.6, 0.8)] {
                        let e = (-d.1, d.0);
                        for f in [0.0, 0.5, 0.95, 1.1, 11.0] {
                            let sh = shapes(s, o).swap_remove(i);
                            let (lo, hi, c) = exact(&sh.pts, e, o);
                            let theta = f * eps / (hi - lo);
                            let (name, loops) = (sh.name, sh.loops);
                            let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| posed(3. * s, loops, o, d, theta, world, false)))
                                .unwrap_or_else(|e| Err(format!("{name} PANIC {:?}", e.downcast_ref::<String>())));
                            n += 1;
                            let want = APART + theta * (c.0 * e.0 + c.1 * e.1);
                            match got {
                                Ok(x) => {
                                    let err = (x - want).abs() / eps;
                                    if err > worst.0 {
                                        worst = (err, sh.name);
                                    }
                                    if f > 1.0 {
                                        wrong_reads += 1;
                                        println!("READS s={s} off={off} {w} {} f={f} d={d:?}", sh.name);
                                    }
                                }
                                Err(why) => {
                                    if f < 1.0 {
                                        wrong_refusals += 1;
                                        if wrong_refusals < 60 {
                                            println!("REFUSES s={s} off={off} {w} {} f={f} d={d:?}: {why}", sh.name);
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                println!("s={s} off={off} {w}: worst number {:.2e} eps ({})", worst.0, worst.1);
            }
        }
    }
    println!("TOTAL {n}: wrong reads {wrong_reads}, wrong refusals {wrong_refusals}");
}

// ---------------------------------------------------------------- boxes

fn with_vars(vars: &[(&'static str, Dimension, f64)]) -> ProfileDoc {
    vars.iter().fold(fresh(), |doc, &(name, dim, value)| {
        let def = VarDecl::Free(FreeVar::Continuous {
            dim,
            value,
            display_unit: UnitSym::canonical_for(dim),
            distribution: None,
        });
        fixture::step(doc, DocEdit::DeclareVar { name: VarName::from_static(name), def }).0
    })
}
fn v(name: &'static str, dim: Dimension) -> Formula {
    Formula::named(VarName::from_static(name), dim)
}
fn lv(name: &'static str) -> Formula {
    v(name, Dimension::Length)
}

#[derive(Clone, Copy, Debug)]
enum Kind {
    Disc,
    Holed,
    Rect,
    DArc,
}

/// Variables: `lean` of the upper about y, `move` of it along x in its own
/// sketch and back in the world, `size`.
fn boxed(kind: Kind, lean: f64, mv: f64, size: f64, slide: f64, primitive: MeasurePrimitive<u32>, leaned_outer: bool) -> (ProfileDoc, VarId) {
    let doc = with_vars(&[("lean", Dimension::Angle, lean), ("move", Dimension::Length, mv), ("size", Dimension::Length, size)]);
    let (doc, a) = prism(doc, vec![poly(&[(-0.05, -0.05), (0.05, -0.05), (0.05, 0.05), (-0.05, 0.05)])]);
    let plus = |x: Formula, y: Formula| Formula::add(x, y).unwrap();
    let c = || [lv("move"), len(0.)];
    let loops = match kind {
        Kind::Disc => vec![LoopProgram::Circle { centre: c(), radius: lv("size") }],
        Kind::Rect => vec![LoopProgram::Rectangle { centre: c(), width: lv("size"), height: len(0.01) }],
        Kind::Holed => vec![
            LoopProgram::Rectangle { centre: c(), width: plus(lv("size"), len(0.02)), height: len(0.03) },
            LoopProgram::Circle { centre: [plus(lv("move"), len(0.003)), len(0.)], radius: lv("size") },
        ],
        Kind::DArc => vec![LoopProgram::Chain(vec![
            ProgramStep::Start([lv("move"), len(-0.01)]),
            ProgramStep::ArcTo(ProgramArcData::Via { q: [plus(lv("move"), lv("size")), len(0.)], target: ProgramTarget::Point([lv("move"), len(0.01)]) }),
            ProgramStep::LineTo(ProgramTarget::Start),
        ])],
    };
    let (doc, b) = prism(doc, loops);
    let (doc, lower) = fixture::in_world(doc, a, &RigidMotion::identity());
    let (doc, upper) = fixture::in_world_by(
        doc,
        b,
        vec![
            (Coord::Spin(Some(TargetAxis::X)), ang(0.0)),
            (Coord::Spin(Some(TargetAxis::Y)), v("lean", Dimension::Angle)),
            (Coord::Spin(Some(TargetAxis::Z)), ang(0.0)),
            (Coord::slide(TargetAxis::X), len(-slide)),
            (Coord::slide(TargetAxis::Y), len(0.)),
            (Coord::slide(TargetAxis::Z), len(THICK + APART)),
        ],
    );
    let ev = run::<f64>(&doc, &EvalOptions::default());
    let mut refs = vec![cap(&ev, lower, a, CapEnd::End), cap(&ev, upper, b, CapEnd::Start)];
    if leaned_outer {
        refs.reverse();
    }
    let (doc, m) = fixture::measure_node(&doc, primitive, refs);
    let m = fixture::output(&doc, m);
    (doc, m)
}

fn over(doc: &ProfileDoc, axes: &[(&'static str, f64)], seed: Option<&'static str>) -> EvalOptions {
    use editor_core::analysis::{BoxAxis, ParamBox};
    EvalOptions {
        param_box: (!axes.is_empty()).then(|| {
            std::sync::Arc::new(ParamBox::from_axes(
                axes.iter().map(|&(n, w)| (doc.var_named(n).unwrap(), BoxAxis::Varying { lo: -w, hi: w })).collect(),
            ))
        }),
        seeding: seed.map_or_else(|| EvalOptions::default().seeding, |s| Seeding::one(doc.var_named(s).unwrap())),
        ..EvalOptions::default()
    }
}

/// Claim 6: enclosures hold their members, and how wide they are.
#[test]
fn r2_boxes() {
    let eps = Tol::witness().eps();
    for leaned_outer in [false, true] {
        for kind in [Kind::Rect, Kind::Disc, Kind::Holed, Kind::DArc] {
            for mv in [0.0, 1.0] {
                for (wl, wm, ws) in [(1.0 * eps, 0., 0.), (0., 1e-4, 0.), (0., 0., 1e-4), (5. * eps, 1e-4, 1e-4), (0., 0., 3e-3), (0., 2e-2, 0.)] {
                    let (lean, size) = (5. * eps, 0.007_f64);
                    let size = if matches!(kind, Kind::DArc) { 0.005 } else { size };
                    let axes: Vec<_> = [("lean", wl), ("move", wm), ("size", ws)].into_iter().filter(|a| a.1 > 0.).collect();
                    let Ok((doc, m)) = std::panic::catch_unwind(|| boxed(kind, lean, mv, size, mv, GAP, leaned_outer)) else { println!("{kind:?} unbuilt"); continue };
                    let what = format!("{kind:?} lean-outer={leaned_outer} drawn {mv} box {wl:.0e},{wm:.0e},{ws:.0e}");
                    let sym = sym_box(&doc, &over(&doc, &axes, None), m);
                    let evb = run::<Interval>(&doc, &over(&doc, &axes, None));
                    use std::io::Write;
                    std::io::stdout().flush().unwrap();
                    let Some(iv) = fixture::reading(&doc, &evb, m) else {
                        let why: Vec<String> = doc.ids().into_iter().filter_map(|n| evb.node_error(n)).map(|e| format!("{:?}", e.kind).chars().take(260).collect()).collect();
                        println!("{what}: at Sym {}", if sym.is_err() { format!("{sym:?} {:?}", why.first()) } else { String::new() });
                        let Ok((lo, hi)) = sym else { continue };
                        let (mut mlo, mut mhi, mut out) = (f64::MAX, f64::MIN, 0);
                        for k in 0..8 {
                            let pick = |w: f64, b: i32| w * if k & b == 0 { -1. } else { 1. } * if k == 7 { 0.3 } else { 1. };
                            let (d2, m2) = boxed_at(kind, (lean + pick(wl, 1), mv + pick(wm, 2), size + pick(ws, 4)), mv, leaned_outer);
                            let Some(x) = fixture::reading(&d2, &run::<f64>(&d2, &EvalOptions::default()), m2) else { continue };
                            (mlo, mhi) = (mlo.min(x), mhi.max(x));
                            out += i32::from(x < lo || x > hi);
                        }
                        println!("{what}: SYM width {:.3} eps (members {:.3}), {out} out", (hi - lo) / eps, (mhi - mlo) / eps);
                        continue;
                    };
                    let (lo, hi) = (iv.lo(), iv.hi());
                    let dual = |s| fixture::reading(&doc, &run::<DualInterval>(&doc, &over(&doc, &axes, Some(s))), m);
                    let duals = ["lean", "move", "size"].map(|s| (s, dual(s)));
                    let (mut out, mut dout) = (0, 0);
                    let (mut mlo, mut mhi) = (f64::MAX, f64::MIN);
                    for k in 0..8 {
                        let pick = |w: f64, b: i32| w * if k & b == 0 { -1. } else { 1. } * if k == 7 { 0.3 } else { 1. };
                        // The slide back is fixed at the nominal `mv`, as in the box.
                        let (d2, m2) = boxed_at(kind, (lean + pick(wl, 1), mv + pick(wm, 2), size + pick(ws, 4)), mv, leaned_outer);
                        let Some(x) = fixture::reading(&d2, &run::<f64>(&d2, &EvalOptions::default()), m2) else { continue };
                        (mlo, mhi) = (mlo.min(x), mhi.max(x));
                        if x < lo || x > hi {
                            out += 1;
                        }
                        for (s, d) in &duals {
                            let Some(d) = d else { continue };
                            let Some(y) = fixture::reading(&d2, &run::<Dual64>(&d2, &over(&d2, &[], Some(s))), m2) else { continue };
                            if y.deriv < d.deriv.lo() || y.deriv > d.deriv.hi() {
                                dout += 1;
                                println!("   DERIV OUT {what} d/d{s}: {} not in [{}, {}]", y.deriv, d.deriv.lo(), d.deriv.hi());
                            }
                        }
                    }
                    println!("{what}: width {:.3} eps (members {:.3}), {out} out, {dout} derivs out; d/dlean {:?}", (hi - lo) / eps, (mhi - mlo) / eps,
                        duals[0].1.map(|d| (d.deriv.lo(), d.deriv.hi())));
                }
            }
        }
    }
}

fn sym_box(doc: &ProfileDoc, o: &EvalOptions, m: VarId) -> Result<(f64, f64), String> {
    use geom_core::Sym;
    let dials = editor_core::drive::SymbolicDials::default();
    let read = geom_core::sym::with_session_rules(dials.budget(), dials.rules, || {
        let ev = editor_core::test_support::evaluate::<Sym<Interval>>(doc, None, &CancelToken::new(), o, Tol::witness());
        match fixture::reading(doc, &ev, m) {
            Some(x) => x.ends().map(|e| (e.lo(), e.hi())).ok_or_else(|| "uncertified".to_owned()),
            None => Err(doc.ids().into_iter().filter_map(|n| ev.node_error(n)).map(|e| format!("{:?}", e.kind).chars().take(260).collect::<String>()).next().unwrap_or_default()),
        }
    });
    read.0
}

fn boxed_at(kind: Kind, (lean, mv, size): (f64, f64, f64), slide: f64, leaned_outer: bool) -> (ProfileDoc, VarId) {
    boxed(kind, lean, mv, size, slide, GAP, leaned_outer)
}

/// Claim 6: the derivatives at Dual by differences.
#[test]
fn r3_differences() {
    let eps = Tol::witness().eps();
    for leaned_outer in [false, true] {
        for kind in [Kind::Rect, Kind::Disc, Kind::Holed, Kind::DArc] {
            let (lean, mv, size) = (20. * eps, 0.1, if matches!(kind, Kind::DArc) { 0.005 } else { 0.007 });
            let Ok((doc, m)) = std::panic::catch_unwind(|| boxed(kind, lean, mv, size, mv, GAP, leaned_outer)) else { println!("{kind:?} unbuilt"); continue };
            let at = |p| {
                let (d, m) = boxed_at(kind, p, mv, leaned_outer);
                fixture::reading(&d, &run::<f64>(&d, &EvalOptions::default()), m)
            };
            for (s, h) in [("lean", 10. * eps), ("move", 1e-3), ("size", 1e-3)] {
                let Some(y) = fixture::reading(&doc, &run::<Dual64>(&doc, &over(&doc, &[], Some(s))), m) else {
                    println!("{kind:?} {leaned_outer} {s}: refuses");
                    continue;
                };
                let p = |t: f64| match s { "lean" => (lean + t, mv, size), "move" => (lean, mv + t, size), _ => (lean, mv, size + t) };
                let (Some(a), Some(b)) = (at(p(h)), at(p(-h))) else { println!("{kind:?} {leaned_outer} {s}: no difference"); continue };
                println!("{kind:?} lean-outer={leaned_outer} d/d{s}: {:.8e} by differences {:.8e}", y.deriv, (a - b) / (2. * h));
            }
        }
    }
}

/// The regression's siblings: a slope that is unknown times a tilt of zero.
#[test]
fn r4_unknown_slopes() {
    let world = [
        ("square to the world", RigidMotion::identity()),
        ("turned apart", RigidMotion::identity()),
        ("leaned a fifth of eps", RigidMotion::identity()),
        ("turned", RigidMotion::rotation(geom::stated_direction(Vec3::new(1., 2., -0.7)), 1.1).unwrap()),
    ];
    let round = || LoopProgram::Ellipse { centre: l2((0., 0.)), along: [fixture::scl(1.), fixture::scl(0.)], a: lv("a"), b: len(1.) };
    let sq = |h: f64| poly(&[(-h, -h), (h, -h), (h, h), (-h, h)]);
    for what in ["oval", "hole", "half oval"] {
        for (where_, at) in &world {
            for (spin, swap) in [(0.0, false), (0.0, true), (0.3, false), (0.3, true)] {
                let doc = with_vars(&[("a", if what == "half oval" { Dimension::Scalar } else { Dimension::Length }, 1.)]);
                let (doc, a) = prism(doc, vec![sq(4.)]);
                let loops = match what {
                    "oval" => vec![round()],
                    "hole" => vec![sq(3.), round()],
                    _ => vec![LoopProgram::Chain(vec![
                        ProgramStep::Start(l2((-1., 0.))),
                        ProgramStep::EllipseTo {
                            c: l2((0., 0.)),
                            along: [fixture::scl(1.), fixture::scl(0.)],
                            factor: v("a", Dimension::Scalar),
                            winding: profile::ArcSweep::Ccw,
                            target: to((1., 0.)),
                        },
                        ProgramStep::LineTo(ProgramTarget::Start),
                    ])],
                };
                let (doc, b) = prism(doc, loops);
                let (doc, lower) = fixture::in_world(doc, a, at);
                let up = RigidMotion::rotation_then_translation(geom::stated_direction(Vec3::new(0., 0., 1.)), spin, Vec3::new(0., 0., THICK + APART)).unwrap();
                let x = |t: f64| RigidMotion::rotation(geom::stated_direction(Vec3::new(1., 0.3, 0.)), t).unwrap();
                let up = match *where_ {
                    "turned apart" => compose(&compose(&up, &x(0.7)), &compose(&x(-0.4), &x(-0.3))),
                    "leaned a fifth of eps" => compose(&up, &x(0.02 * Tol::witness().eps())),
                    _ => up,
                };
                let (doc, upper) = fixture::in_world(doc, b, &compose(at, &up));
                let ev = run::<f64>(&doc, &EvalOptions::default());
                if ev.node_error(upper).is_some() || ev.node_error(b).is_some() {
                    println!("{what}: does not build: {:?}", ev.node_error(b).map(|e| format!("{:?}", e.kind)));
                    continue;
                }
                for prim in [GAP, MeasurePrimitive::Distance { a: 0, b: 1 }] {
                    let mut refs = vec![cap(&ev, lower, a, CapEnd::End), cap(&ev, upper, b, CapEnd::Start)];
                    if swap {
                        refs.reverse();
                    }
                    let (doc, m) = fixture::measure_node(&doc, prim.clone(), refs);
                    let m = fixture::output(&doc, m);
                    let y = fixture::reading(&doc, &run::<Dual64>(&doc, &over(&doc, &[], Some("a"))), m);
                    println!("{what} {where_} spun {spin} oval-first={swap} {}: {:?}", if matches!(prim, MeasurePrimitive::Gap { .. }) { "gap" } else { "distance" }, y.map(|y| (y.value, y.deriv)));
                }
            }
        }
    }
}

/// Two plates touching: what the at-rest check finds, and which `Gap = 0`
/// quiets it, as the upper leans.
#[test]
fn r5_at_rest() {
    let eps = Tol::witness().eps();
    for (lower_h, upper_h) in [(0.05, 0.0005), (0.0005, 0.05), (0.05, 0.05)] {
        for f in [0.0, 0.3, 0.8, 1.2, 1.9, 5.0] {
            // f is the spread over the 100 mm side, in eps.
            let theta = f * eps / 0.1;
            let sq = |h: f64| poly(&[(-h, -h), (h, -h), (h, h), (-h, h)]);
            let (doc, a) = prism(fresh(), vec![sq(lower_h)]);
            let (doc, b) = prism(doc, vec![sq(upper_h)]);
            let (doc, lower) = fixture::in_world(doc, a, &RigidMotion::identity());
            let at = RigidMotion::rotation_then_translation(geom::stated_direction(Vec3::new(0., 1., 0.)), theta, Vec3::new(0., 0., THICK)).unwrap();
            let (doc, upper) = fixture::in_world(doc, b, &at);
            let ev = run::<f64>(&doc, &EvalOptions::default());
            let said = |doc: &ProfileDoc| {
                let ev = run::<f64>(doc, &EvalOptions::default());
                match fixture::at_rest(doc, &ev) {
                    Ok(f) => {
                        let mut t: Vec<String> = f.iter().map(|x| {
                            let d = format!("{:?}", x.evidence);
                            format!("{} quiet={}", d.chars().take(22).collect::<String>(), !d.contains("quiet: None"))
                        }).collect();
                        t.sort();
                        t.dedup();
                        format!("{} findings {t:?}", f.len())
                    }
                    Err(e) => format!("{e:?}").chars().take(60).collect(),
                }
            };
            println!("lower {lower_h} upper {upper_h} spread {f}: bare {}", said(&doc));
            for swap in [false, true] {
                let mut refs = vec![cap(&ev, lower, a, CapEnd::End), cap(&ev, upper, b, CapEnd::Start)];
                if swap {
                    refs.reverse();
                }
                let (doc, m) = fixture::measure_node(&doc, GAP, refs);
                let value = fixture::value_of(&doc, m);
                let (doc, asserted) = fixture::insert(doc, Node::Assertion(Claim::Value { value, bound: len(0.), relation: AssertionRelation::Equal }));
                let ev = run::<f64>(&doc, &EvalOptions::default());
                let verdict = ev.value(asserted).map_or_else(|| ev.node_error(asserted).map_or("error above".into(), |e| format!("{:?}", e.kind)), |v| format!("{:?}", v.payload));
                println!("    gap(upper first={swap}) = 0: {}; {}", verdict.chars().take(50).collect::<String>(), said(&doc));
            }
        }
    }
}

/// The other order, and a small inner face: the heights asked are the unleaned
/// square's.
#[test]
fn r6_order() {
    let eps = Tol::witness().eps();
    let here = RigidMotion::identity();
    for (large, small) in [(0.05, 0.0005), (5., 0.005)] {
        let sq = |h: f64| vec![poly(&[(-h, -h), (h, -h), (h, h), (-h, h)])];
        for f in [0.5, 0.95, 1.1, 1.3, 3., 9., 11., 50., 90., 150.] {
            // f is the spread over the LARGE face, in eps.
            let theta = f * eps / (2. * large);
            let read = |under: f64, up: f64, swap| posed(under, sq(up), (0., 0.), (0., 1.), theta, &here, swap).is_ok();
            println!("large {large} small {small} spread over the large {f} eps: gap(large, small) {} gap(small, large) {}; leaned large outer {} inner {}",
                read(large, small, false), read(large, small, true), read(small, large, true), read(small, large, false));
        }
    }
}

/// Claim 1, a hole of r1's: the two bodies turned apart about the faces'
/// normal, which is what moves the second face's points and centroid into the
/// first one's frame by more than the lean.
#[test]
fn r7_turned_apart() {
    let eps = Tol::witness().eps();
    let (mut worst, mut bad, mut n) = (0.0_f64, 0, 0);
    for off in [0.0, 30.0] {
        let (s, o) = (0.01, (off * 0.01, -0.005 * off));
        for i in 0..shapes(s, o).len() {
            for yaw in [0.7_f64, 2.5] {
                let d = (0., 1.);
                // The world's e, in the shape's own axes.
                let e = (-yaw.cos(), yaw.sin());
                for f in [0.5, 0.95, 1.1, 11.0] {
                    let sh = shapes(s, o).swap_remove(i);
                    let (lo, hi, c) = exact(&sh.pts, e, o);
                    let theta = f * eps / (hi - lo);
                    let (doc, a) = prism(fresh(), vec![poly(&[(-0.03, -0.03), (0.03, -0.03), (0.03, 0.03), (-0.03, 0.03)])]);
                    let (doc, b) = prism(doc, sh.loops);
                    let (doc, lower) = fixture::in_world(doc, a, &RigidMotion::identity());
                    let lean = RigidMotion::rotation(geom::stated_direction(Vec3::new(d.0, d.1, 0.)), theta).unwrap();
                    let spin = RigidMotion::rotation(geom::stated_direction(Vec3::new(0., 0., 1.)), yaw).unwrap();
                    let back = RigidMotion::translation(Vec3::new(-o.0, -o.1, 0.)).unwrap();
                    let up = RigidMotion::translation(Vec3::new(0., 0., THICK + APART)).unwrap();
                    let (doc, upper) = fixture::in_world(doc, b, &compose(&up, &compose(&lean, &compose(&spin, &back))));
                    let ev = run::<f64>(&doc, &EvalOptions::default());
                    let refs = vec![cap(&ev, lower, a, CapEnd::End), cap(&ev, upper, b, CapEnd::Start)];
                    let (doc, m) = fixture::measure_node(&doc, GAP, refs);
                    let ev = run::<f64>(&doc, &EvalOptions::default());
                    let got = fixture::reading(&doc, &ev, fixture::output(&doc, m));
                    n += 1;
                    if got.is_some() != (f < 1.) {
                        bad += 1;
                    }
                    if let Some(x) = got {
                        worst = worst.max((x - APART - theta * (c.0 * e.0 + c.1 * e.1)).abs() / eps);
                    }
                }
            }
        }
    }
    println!("TURNED APART {n}: wrong verdicts {bad}, worst number {worst:.2e} eps");
}
