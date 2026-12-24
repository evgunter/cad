//! Scratch: the unit's first check.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::type_complexity)]

use std::collections::BTreeMap;
use std::time::Instant;

use geom::StoresFoot;
use geom_brep::curve_pair::{Hit, InOnePlane, MeetRefusal, Meetings, SketchSpan};
use geom_brep::SketchLine;
use geom_core::sym::with_session_rules;
use geom_core::{
    Arc2, Band, Decide, Interval, ParamSymbol, Point2, Real, Sym, SymBudget, SymRules, Tol,
};
use test_utils::fuzz;

use crate::seg::{
    ArcSpan, Consistency, PairOutcome, Seg, SegKind, SharedEnds, build_seg, mint_stride,
    pair_contacts,
};
use crate::seg_reach_fuzz::{Shape, draw, rivals};
use crate::validate::build_loop_segs;
use crate::{Open, Segment, Start, StoredSegment};

type Lane = Sym<Interval>;

fn band() -> Band {
    Band::linear(Tol::witness()).expect("band")
}

fn lowered<T: Decide>(s: &Seg<T>) -> Result<SketchSpan<T>, String> {
    match &s.kind {
        SegKind::Line => {
            let stride = mint_stride(s.chord).map_err(|_| "axis unsigned".to_owned())?;
            let line = SketchLine::along(s.a, stride.director(), stride.length());
            Ok(SketchSpan::line(&line, s.b))
        }
        SegKind::Arc(g) => {
            let span = SketchSpan::arc(s.a, s.b, g.arc).map_err(|e| format!("{e:?}"))?;
            Ok(match g.span {
                ArcSpan::FullTurn => span.endless(),
                ArcSpan::Chord { .. } => span,
            })
        }
    }
}

fn instance<T: StoresFoot>(
    s1: &Seg<T>,
    s2: &Seg<T>,
    band: Band,
) -> Result<Meetings<T>, MeetRefusal<T>> {
    InOnePlane::in_sketch(lowered(s1).unwrap(), lowered(s2).unwrap()).meet(band)
}

fn place<T>(h: &Hit<T>) -> String {
    match h {
        Hit::On { .. } => "on".into(),
        Hit::End(e) => format!("{e:?}"),
    }
}

fn say_seg<T: Real>(r: &Result<PairOutcome<T>, crate::gate::Escalation>) -> String {
    match r {
        Ok(PairOutcome::Overlap) => "overlap".into(),
        Ok(PairOutcome::Contacts(c)) => {
            format!("{:?}", c.iter().map(|c| c.kind).collect::<Vec<_>>())
        }
        Err(e) => format!("ESC {:?}", e.source().predicate.map(|p| p.to_string())),
    }
}

fn say_inst<T: Real>(r: &Result<Meetings<T>, MeetRefusal<T>>) -> String {
    match r {
        Ok(m) => format!(
            "shared={:?} run={} {:?}",
            m.shared.is_some(),
            m.shares_a_run(),
            m.points
                .iter()
                .map(|p| format!("{}/{}", place(&p.on_a), place(&p.on_b)))
                .collect::<Vec<_>>()
        ),
        Err(e) => format!("REFUSED {:?} found={}", e.fault, e.found.len()),
    }
}

fn pairs(n: usize) -> Vec<(usize, usize, Option<SharedEnds>)> {
    let mut out = Vec::new();
    for i in 0..n {
        for j in (i + 1)..n {
            let shared = if n == 2 {
                None
            } else if j == i + 1 {
                Some(SharedEnds::EndToStart)
            } else if i == 0 && j == n - 1 {
                Some(SharedEnds::StartToEnd)
            } else {
                None
            };
            out.push((i, j, shared));
        }
    }
    out
}

fn compare_loop<T: StoresFoot, S: StoredSegment<T>>(what: &str, vs: &[Point2<T>], ss: &[S]) {
    let b = band();
    let segs = match build_loop_segs(vs, ss, 0, Consistency::ByConstruction, b) {
        Ok(s) => s,
        Err(e) => {
            println!("{what}: UNBUILT {e:?}");
            return;
        }
    };
    for (i, j, shared) in pairs(segs.len()) {
        println!(
            "{what} ({i},{j}) adj={}: seg {} | inst {}",
            shared.is_some(),
            say_seg(&pair_contacts(&segs[i], &segs[j], shared, b)),
            say_inst(&instance(&segs[i], &segs[j], b))
        );
    }
}

fn pt<T: Real>(x: f64, y: f64) -> Point2<T> {
    Point2::new(T::from_f64(x), T::from_f64(y))
}

#[test]
fn check1_shared_vertex() {
    for h in [0.0, 1e-12, 1e-10, 1e-6, 0.01] {
        let iv = |c: f64| Interval::from_bounds(c - h, c + h);
        let one = Interval::from_f64(1.0);
        let zero = Interval::from_f64(0.0);
        let line = [Segment::<Interval>::Line; 4];
        let corner = [pt(0.0, 0.0), pt(1.0, 0.0), Point2::new(iv(1.0), iv(1.0)), pt(0.0, 1.0)];
        compare_loop(&format!("boxed corner h={h:e}"), &corner, &line);
        let wide = [pt(0.0, 0.0), Point2::new(iv(1.0), zero), Point2::new(iv(1.0), one), pt(0.0, 1.0)];
        compare_loop(&format!("boxed width h={h:e}"), &wide, &line);
    }
}

fn in_session<R>(f: impl FnOnce() -> R) -> R {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    with_session_rules(budget, SymRules::shipped(), f).0
}

fn param(name: &str, c: f64, h: f64) -> Lane {
    Sym::param(
        ParamSymbol::new(test_utils::symbol_id(name)),
        Interval::from_bounds(c - h, c + h),
    )
}

fn sym_loops(h: f64) -> Vec<(&'static str, crate::ConstructedLoop<Lane>)> {
    let t = Tol::witness();
    let (z, one) = (Lane::from_f64(0.0), Lane::from_f64(1.0));
    let w = param("w", 1.0, h);
    let q = Lane::pi() / Lane::from_f64(2.0);
    let mut out = Vec::new();
    let pen = Open.at(Point2::new(z, z)).angle(z, t).unwrap().line(w, t).unwrap()
        .turn(q, t).unwrap().line(one, t).unwrap().turn(q, t).unwrap().line(w, t).unwrap()
        .line_to(Start, t);
    out.push(("pen rectangle", pen.map(|l| l.loop_)));
    let corners = Open.at(Point2::new(z, z)).line_to(Point2::new(w, z), t).unwrap()
        .line_to(Point2::new(w, one), t).unwrap().line_to(Point2::new(z, one), t).unwrap()
        .line_to(Start, t);
    out.push(("cornered rectangle", corners.map(|l| l.loop_)));
    out.push((
        "circle",
        crate::circle(Point2::new(param("cx", 0.3, h), param("cy", 0.2, h)), param("r", 0.5, h), t)
            .map(|l| l.loop_),
    ));
    out.push((
        "D (line and half circle)",
        Open.at(Point2::new(z, z)).line_to(Point2::new(z, w), t).unwrap()
            .arc_to(crate::Bulge { p: Start, b: Lane::from_f64(-1.0) }, t).map(|l| l.loop_),
    ));
    out.push((
        "D-tab",
        Open.at(Point2::new(z, z)).line_to(Point2::new(w, z), t).unwrap()
            .arc_to(crate::Bulge { p: Point2::new(w, one), b: Lane::from_f64(0.6) }, t).unwrap()
            .line_to(Point2::new(z, one), t).unwrap().line_to(Start, t).map(|l| l.loop_),
    ));
    let rounded = Open.at(Point2::new(z, -one)).angle(z, t).unwrap().fillet(param("f", 0.25, h), t).unwrap()
        .at(Point2::new(one, z), t).unwrap().angle(q, t).unwrap().fillet(param("f", 0.25, h), t).unwrap()
        .at(Point2::new(z, one), t).unwrap().angle(q + q, t).unwrap().fillet(param("f", 0.25, h), t).unwrap()
        .at(Point2::new(-one, z), t).unwrap().angle(-q, t).unwrap().fillet(param("f", 0.25, h), t).unwrap()
        .to(Start, t);
    out.push(("rounded square", rounded.map(|l| l.loop_)));
    out.into_iter().filter_map(|(n, l)| match l {
        Ok(l) => Some((n, l)),
        Err(e) => { println!("{n} h={h:e}: UNAUTHORED {e:?}"); None }
    }).collect()
}

#[test]
fn check2_sym() {
    use geom_core::sym::revalue::record;
    let b = band();
    for h in [0.0, 1e-11, 1e-6, 1e-3] {
        in_session(|| {
            for (what, lp) in sym_loops(h) {
                let segs = match build_loop_segs(lp.vertices(), lp.segments(), 0, Consistency::ByConstruction, b) {
                    Ok(s) => s,
                    Err(e) => { println!("{what} h={h:e}: UNBUILT {e:?}"); continue; }
                };
                for (i, j, shared) in pairs(segs.len()) {
                    let (s, ds) = record(|| say_seg(&pair_contacts(&segs[i], &segs[j], shared, b)));
                    let (m, dm) = record(|| say_inst(&instance(&segs[i], &segs[j], b)));
                    let tally = |ds: &[geom_core::sym::revalue::Decision]| {
                        let mut t: BTreeMap<String, usize> = BTreeMap::new();
                        for d in ds {
                            let how = if d.proven { "PROVEN" } else { match d.sign { Some(s) => match s { geom_core::Sign::Zero => "zero", _ => "clear" }, None => "UNDECIDED" } };
                            *t.entry(format!("{}:{how}", d.predicate)).or_default() += 1;
                        }
                        t
                    };
                    println!("{what} h={h:e} ({i},{j}) adj={}\n   seg  {s}  {:?}\n   inst {m}  {:?}", shared.is_some(), tally(&ds), tally(&dm));
                }
            }
        });
    }
}

fn of_shape<T: Decide>(s: Shape, b: Band) -> Option<Seg<T>> {
    let [p, q] = s.ends();
    let segment = match s {
        Shape::Line { .. } => Segment::Line,
        Shape::Arc { c, r, sweep, .. } => Segment::Arc(Arc2 {
            centre: pt(c.0, c.1),
            radius: T::from_f64(r),
            sweep: T::from_f64(sweep),
        }),
    };
    build_seg(pt(p.0, p.1), pt(q.0, q.1), segment, Consistency::Decide, b).ok()
}

fn time_pairs<T: StoresFoot>(what: &str, prs: &[(Seg<T>, Seg<T>, Option<SharedEnds>)], reps: usize) {
    let b = band();
    let t = Instant::now();
    for _ in 0..reps { for (p, q, s) in prs { std::hint::black_box(pair_contacts(p, q, *s, b).is_ok()); } }
    let seg = t.elapsed().as_secs_f64();
    let t = Instant::now();
    for _ in 0..reps { for (p, q, _) in prs { std::hint::black_box(instance(p, q, b).is_ok()); } }
    let inst = t.elapsed().as_secs_f64();
    let n = (reps * prs.len()) as f64;
    println!("{what:<34} {:<16} pairs={:<6} seg {:>9.2} us/pair  inst {:>9.2} us/pair  x{:.1}",
        std::any::type_name::<T>().rsplit("::").next().unwrap(), prs.len(), seg / n * 1e6, inst / n * 1e6, inst / seg);
}

fn fuzz_pairs<T: Decide>(n: usize) -> Vec<(Seg<T>, Seg<T>, Option<SharedEnds>)> {
    let t = Tol::witness().get();
    let mut rng = fuzz::start("plane_first_check");
    (0..n).filter_map(|i| {
        let (p, q) = if i % 2 == 0 { draw(&mut rng, t.eps, t.k) } else { rivals(&mut rng, t.eps, t.k) };
        Some((of_shape(p, band())?, of_shape(q, band())?, None))
    }).collect()
}

/// The largest rejections fixture (nine sides, one an arc), and a comb.
fn loop_pairs<T: Decide>(which: &str) -> Vec<(Seg<T>, Seg<T>, Option<SharedEnds>)> {
    let chain: Vec<(f64, f64, f64)> = match which {
        "rejections nine sides" => vec![(-1.0, 0.0, 0.0), (1.0, 0.0, 0.0), (1.0, -1.0, 0.0), (5.0, -1.0, 0.0),
            (5.0, 5.0, 0.0), (3.0, 5.0, 0.0), (3.0, 3.0, -2.9), (1.0, 3.0, 0.0), (-1.0, 3.0, 0.0)],
        _ => (0..60).map(|k| { let a = f64::from(k) * core::f64::consts::TAU / 60.0;
            (3.0 * a.cos(), 3.0 * a.sin(), if k % 2 == 0 { 0.2 } else { 0.0 }) }).collect(),
    };
    let lp = crate::test_support::bulge_loop(chain.iter().map(|&(x, y, b)| (pt::<T>(x, y), T::from_f64(b))).collect());
    let build = || build_loop_segs(lp.vertices(), lp.segments(), 0, Consistency::Decide, band()).unwrap();
    let n = chain.len();
    pairs(n).into_iter().map(|(i, j, s)| { let mut segs = build(); let q = segs.remove(j); let p = segs.remove(i); (p, q, s) }).collect()
}

fn costs<T: StoresFoot>(reps: usize, fz: usize) {
    for w in ["rejections nine sides", "sixty sides"] {
        time_pairs::<T>(w, &loop_pairs(w), if w.starts_with("sixty") { reps.div_ceil(40) } else { reps });
    }
    time_pairs::<T>("fuzz pairs", &fuzz_pairs(fz), 1);
}

#[test]
fn check3_cost() {
    costs::<f64>(200, 4000);
    costs::<Interval>(40, 1500);
    in_session(|| costs::<Lane>(2, 150));
}

/// Two lines at one stored vertex: which box, the vertex's or a far
/// end's, and how wide, makes the instance refuse.
#[test]
fn check1b_threshold() {
    let b = band();
    for h in [1e-10, 3e-10, 1e-9, 2e-9, 3e-9, 5e-9, 1e-8, 1e-7, 1e-6, 1e-4, 1e-2] {
        let iv = |c: f64| Interval::from_bounds(c - h, c + h);
        let p = |x: f64, y: f64| pt::<Interval>(x, y);
        let read = |vs: [Point2<Interval>; 3]| {
            let segs = build_loop_segs(&vs, &[Segment::<Interval>::Line; 3], 0, Consistency::ByConstruction, b);
            let Ok(segs) = segs else { return "UNBUILT".to_owned() };
            let r = instance(&segs[0], &segs[1], b);
            let s = pair_contacts(&segs[0], &segs[1], Some(SharedEnds::EndToStart), b);
            match r {
                Ok(m) => format!("ok({}) seg={}", m.points.len(), s.is_ok()),
                Err(e) => format!("{:?} found={} seg={}", match e.fault { geom_brep::curve_pair::MeetFault::Escalated(i) => i.predicate.map(|p| p.to_string()), _ => None }, e.found.len(), s.is_ok()),
            }
        };
        println!("h={h:e}  vertex boxed: {}", read([p(0.0, 0.0), Point2::new(iv(1.0), iv(0.0)), p(1.0, 1.0)]));
        println!("h={h:e}  far end boxed across, vertex exact: {}", read([p(0.0, 0.0), p(1.0, 0.0), Point2::new(iv(1.0), iv(1.0))]));
        println!("h={h:e}  far end boxed along an axis, vertex exact: {}", read([p(0.0, 0.0), p(1.0, 0.0), Point2::new(p(1.0, 0.0).x, iv(1.0))]));
    }
}

/// How the two answer over the fuzz draws, by class.
#[test]
fn check4_preview() {
    fn tally<T: StoresFoot>(n: usize) {
        let b = band();
        let mut t: BTreeMap<String, usize> = BTreeMap::new();
        for (p, q, _) in fuzz_pairs::<T>(n) {
            let s = match pair_contacts(&p, &q, None, b) {
                Ok(PairOutcome::Overlap) => "overlap",
                Ok(PairOutcome::Contacts(c)) if c.is_empty() => "apart",
                Ok(PairOutcome::Contacts(_)) => "meets",
                Err(_) => "escalates",
            };
            let i = match instance(&p, &q, b) {
                Ok(m) if m.shares_a_run() => "overlap",
                Ok(m) if m.points.is_empty() => "apart",
                Ok(_) => "meets",
                Err(_) => "refuses",
            };
            *t.entry(format!("seg {s} / inst {i}")).or_default() += 1;
        }
        println!("PREVIEW {}: {t:?}", std::any::type_name::<T>());
    }
    tally::<f64>(6000);
    tally::<Interval>(1500);
}
