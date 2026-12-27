use crate::fixture::{self, Recorder, len, square};
use editor_core::analysis::{AnalysisPolicy, BoxAxis, ParamBox, analyzed_box};
use editor_core::drive::{DriveConfig, SymbolicDials, drive};
use editor_core::{
    Bodies, CancelToken, Dimension, DocEdit, EvalOptions, Evaluation, Formula, FreeVar, LoopEntry,
    LoopProgram, Node, ProfileDoc, ProfileProgram, RecipeNodeId, SplitSide, TargetAxis, UnitSym, ValuePayload, VarName, evaluate,
};
use geom_core::k_stats::Bracket;
use geom_core::{Band, Interval, Point3, Real as _, Sym, Tol, Vec3};

fn extruded(r: &mut Recorder, loops: Vec<LoopEntry<Formula>>, h: Formula) -> RecipeNodeId {
    let profile = r.insert(Node::Profile(ProfileProgram { loops, ids: Vec::new(), on: None }));
    r.insert(Node::Extrude { profile: profile.into(), distance: h, slide: editor_core::straight() })
}
fn var(r: &mut Recorder, name: &'static str, value: f64, half: f64) -> Formula {
    let name = VarName::from_static(name);
    if half == 0.0 { return len(value) }
    r.push(DocEdit::DeclareVar { name: name.clone(), def: editor_core::VarDecl::Free(FreeVar::Continuous {
        dim: Dimension::Length, value, display_unit: UnitSym::canonical_for(Dimension::Length),
        distribution: Some(editor_core::Distribution::Uniform { lo: -half, hi: half }) }) });
    Formula::named(name, Dimension::Length)
}
/// The press fit: radius shared, offset of the pin's axis (x and y), height of the plate, stand-out shift.
fn doc(half: [f64; 4], pin_less: f64) -> ProfileDoc {
    let mut r = Recorder::new();
    let rad = var(&mut r, "radius", 0.25, half[0]);
    let ox = var(&mut r, "offx", 0.0, half[1]);
    let oy = var(&mut r, "offy", 0.0, half[2]);
    let h = var(&mut r, "height", 0.2, half[3]);
    let circle = |c: [Formula; 2], radius: Formula| LoopProgram::Circle { centre: c, radius };
    let o = || [len(0.0), len(0.0)];
    let ring = extruded(&mut r, vec![circle(o(), len(0.75)).into(), circle(o(), rad.clone()).into()], h);
    let pin_r = if pin_less == 0.0 { rad } else { len(0.25 - pin_less) };
    let pin = extruded(&mut r, vec![circle([ox, oy], pin_r).into()], len(0.2));
    let up = editor_core::test_support::shift([0.0, 0.0, 0.002]);
    let pin = r.against(ring, pin, &up);
    let both = r.insert(Node::Assemble { members: Bodies::spelled(vec![ring.into(), pin.into()]) });
    let corners = LoopProgram::polygon(square(0.0, 0.0, 0.005)).expect("finite corners");
    let block = extruded(&mut r, vec![corners.into()], len(0.2));
    let block = r.in_world_by(block, fixture::turned_to([2.0, 0.0, 0.0], &[]));
    let both = r.in_world_by(both, fixture::turned_to([0.0, 0.0, 0.0], &[]));
    r.insert(Node::Union { members: Bodies::spelled(vec![both.into(), block.into()]) });
    r.doc
}
#[test]
fn drives() {
    let w = 2.5e-4;
    for (what, half, less) in [
        ("radius", [w, 0.0, 0.0, 0.0], 0.0),
        ("radius 1e-5", [2.5e-6, 0.0, 0.0, 0.0], 0.0),
        ("radius 1%", [2.5e-3, 0.0, 0.0, 0.0], 0.0),
        ("height, press fit", [0.0, 0.0, 0.0, w], 0.0),
        ("radius and height", [w, 0.0, 0.0, w], 0.0),
        ("bore's radius, loose pin", [w, 0.0, 0.0, 0.0], 1e-3),
        ("height, loose pin", [0.0, 0.0, 0.0, w], 1e-3),
        ("offset x, loose pin", [0.0, 1e-4, 0.0, 0.0], 1e-3),
        ("offset y, loose pin", [0.0, 0.0, 1e-4, 0.0], 1e-3),
        ("offset x and radius, loose pin", [1e-4, 1e-4, 0.0, 0.0], 1e-3),
        ("offset x and y, loose pin", [0.0, 1e-4, 1e-4, 0.0], 1e-3),
    ] {
        let d = doc(half, less);
        let analyzed = analyzed_box(&d, &AnalysisPolicy::default());
        let config = DriveConfig { max_leaves: 4, ..DriveConfig::default() };
        let t = std::time::Instant::now();
        match drive(&d, &analyzed, &config, &editor_core::Stop::default(), Tol::witness()) {
            Ok(v) => { let r = v.receipt(); println!("DRIVE {what}: certified {} refused {} ({:.0?})  {}", r.certified, v.refused().len(), t.elapsed(), v.refused().first().map_or(String::new(), |l| format!("{:?}", l.reason).chars().take(150).collect())) }
            Err(e) => println!("DRIVE {what}: no witness {:?}", format!("{e:?}").chars().take(200).collect::<String>()),
        }
    }
}

type Rec = (String, Vec<String>, usize);
fn side<T: geom_core::Decide + topo::AtRestPolicy>(b: &topo::Body<T>, q: Point3<T>) -> Rec {
    let tol = Tol::witness();
    let f = Bracket::open();
    let c = topo::point_in_solid(b, q, Band::linear(tol).unwrap(), tol);
    let rec = f.finish();
    (c.map_or_else(|_| "Err".into(), |c| format!("{c:?}")), rec.verdicts.iter().map(|v| format!("{:?} {:?} {:?}", v.predicate, v.sign, v.role)).collect(), rec.escalations.len())
}
fn halves<T: geom_core::Decide + topo::AtRestPolicy>(ev: &Evaluation<T>, d: &ProfileDoc) -> [topo::Body<T>; 2] {
    let id = d.ids().iter().copied().find(|&id| matches!(ev.value(id).map(|v| &v.payload), Some(ValuePayload::Split { .. }))).unwrap();
    let Some(ValuePayload::Split { above, below }) = ev.value(id).map(|v| &v.payload) else { unreachable!() };
    let (SplitSide::Body(a), SplitSide::Body(b)) = (above, below) else { panic!() };
    [topo::Body::clone(a.body()), topo::Body::clone(b.body())]
}
/// A tilted cut's half: a point whose first ray runs through the elliptic edge at one member of the box.
#[test]
fn ellipse_edges() {
    let d = crate::corpus::cut_cylinder::document().doc;
    let cancel = CancelToken::new();
    let ef: Evaluation<f64> = evaluate(&d, None, &cancel, &EvalOptions::default(), Tol::witness()).unwrap();
    let ei: Evaluation<Interval> = evaluate(&d, None, &cancel, &EvalOptions::default(), Tol::witness()).unwrap();
    let (hf, hi) = (halves(&ef, &d), halves(&ei, &d));
    let mut tally = std::collections::BTreeMap::<String, usize>::new();
    let mut shown = 0;
    for (bf, bi) in hf.iter().zip(&hi) {
        // points of the elliptic edges
        let mut on = Vec::new();
        for (k, e) in bf.edges() {
            let Some(c) = bf.get_curve_geom(e.curve).and_then(|c| c.certified()) else { continue };
            let (t0, t1) = c.params();
            if matches!(c.carrier(), geom::Curve3::Ellipse(_)) { for f in [0.15, 0.3, 0.7, 0.85] { on.push(c.carrier().eval(t0 + f * (t1 - t0))); } }
            let _ = e;
        }
        for a in on { for dir in [Vec3::new(1.0, 0.0, 0.0), Vec3::new(-1.0, 0.0, 0.0)] { for back in [0.05, 0.2, 1.5] { for mv in [Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, 0.0, 1.0), Vec3::new(0.3, -0.2, 0.9)] { for (lo, hi_) in [(0.0, 1e-4), (-1e-4, 1e-4), (0.0, 1e-2), (-1e-2, 1e-2)] {
            let q = a - dir * back;
            let at = |s: f64| q + mv * s;
            let s = Interval::from_bounds(lo, hi_);
            let i = Interval::from_f64;
            let qb = Point3::new(i(q.x) + i(mv.x) * s, i(q.y) + i(mv.y) * s, i(q.z) + i(mv.z) * s);
            let b = side(bi, qb);
            let ms: Vec<Rec> = [lo, 0.0, 0.5 * (lo + hi_), hi_, 0.3 * lo + 0.7 * hi_].iter().map(|&x| side(bf, at(x))).collect();
            let answered = b.0 != "Err" && b.2 == 0;
            let differ = ms.iter().any(|m| m.0 != b.0 || m.1 != b.1);
            let wrong = ms.iter().any(|m| m.0 != b.0 && m.0 != "Err");
            let key = format!("box {} esc {}; members differ {}; wrong side {}", b.0, b.2.min(1), answered && differ, answered && wrong);
            *tally.entry(key).or_default() += 1;
            if answered && differ && shown < 6 { shown += 1; println!("ELL q {q:?} mv {mv:?} {lo:e}..{hi_:e}: box {b:?}\n   members {ms:?}"); }
        }}}}}
    }
    println!("ELL {tally:#?}");
}

struct R(u64);
impl R { fn u(&mut self) -> f64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 >> 11) as f64 / (1u64 << 53) as f64 }
 fn s(&mut self) -> f64 { 2.0 * self.u() - 1.0 }
 fn log(&mut self, a: f64, b: f64) -> f64 { 10f64.powf(a + (b - a) * self.u()) } }
/// A pipe under a shallow oblique roof: its first ray (+x) runs shallow to the roof's ellipse, and
/// crosses the roof's plane about 10 eps off it. Boxes of the point against its members.
#[test]
fn shallow_roof() {
    use crate::pipe::{Frame, Pose, pipe};
    let f = Frame::at([0.0; 3], [0.0, 0.0, 1.0]);
    let eps = Tol::witness().eps();
    let mut g = R(std::env::var("RV_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(0xABCDEF0123));
    let n: usize = std::env::var("RV_N").ok().and_then(|s| s.parse().ok()).unwrap_or(400);
    let mut tally = std::collections::BTreeMap::<String, usize>::new();
    let mut shown = 0;
    for theta in [0.02, 0.05, 0.1] {
        let pose = Pose { r: 0.5, z0: 0.0, h: 1.0, theta };
        let (bf, bi) = (pipe::<f64>(pose, &f, Tol::witness()), pipe::<Interval>(pose, &f, Tol::witness()));
        for _ in 0..n {
            let phi = core::f64::consts::FRAC_PI_2 * if g.u() < 0.5 { 1.0 } else { -1.0 } + g.s() * 0.25;
            let (x, y) = (0.5 * phi.cos(), 0.5 * phi.sin());
            let a = Point3::new(x, y, 1.0 - x * theta.tan());
            let wide = g.u() < 0.25;
            let dz = if wide { 0.0 } else { g.s() * 15.0 * eps };
            let half = if wide { g.log(-3.0, -0.3) } else { eps * g.log(-1.5, 1.5) };
            let back = [0.02, 0.2, 0.7][(g.u() * 3.0) as usize];
            let mv = if g.u() < 0.5 { Vec3::new(0.0, 0.0, 1.0) } else { Vec3::new(g.s(), g.s(), g.s()) };
            let q = a - Vec3::new(back, 0.0, 0.0) + Vec3::new(0.0, 0.0, dz);
            let s = Interval::from_bounds(-half, half);
            let i = Interval::from_f64;
            let qb = Point3::new(i(q.x) + i(mv.x) * s, i(q.y) + i(mv.y) * s, i(q.z) + i(mv.z) * s);
            let b = side(&bi, qb);
            let ms: Vec<Rec> = [-1.0, -0.5, 0.0, 0.4, 1.0].iter().map(|&x| side(&bf, q + mv * (x * half))).collect();
            let answered = b.0 != "Err" && b.2 == 0;
            let differ = ms.iter().any(|m| m.0 != b.0 || m.1 != b.1);
            let wrong = ms.iter().any(|m| m.0 != b.0 && m.0 != "Err");
            let merr = ms.iter().any(|m| m.0 == "Err");
            let key = format!("wide {wide}: box {} esc {}; answered over: another record {}, another side {}, a member refused {}", b.0, b.2.min(1), answered && differ, answered && wrong, answered && merr);
            *tally.entry(key).or_default() += 1;
            if answered && differ && shown < 5 { shown += 1; println!("ROOF theta {theta} phi {phi} dz {dz:e} half {half:e} q {q:?} mv {mv:?}: box {b:?}\n   members {ms:?}"); }
        }
    }
    println!("ROOF {tally:#?}");
}
/// The sliding pin's row: is any of its runs cut short, and does each hold the union's body?
#[test]
fn sliding_runs() {
    let mut r = doc([0.0, 0.0, 1e-4, 0.0], 5e-4);
    let var = r.var_named("offy").expect("declared");
    for (lo, hi) in [(0.0, 0.0), (-1e-4, -1e-4), (1e-4, 1e-4), (5e-5, 1e-4), (-1e-4, 1e-4)] {
        let axes = std::collections::BTreeMap::from([(var, BoxAxis::Varying { lo, hi })]);
        let opts = EvalOptions { param_box: Some(std::sync::Arc::new(ParamBox::from_axes(axes))), ..EvalOptions::default() };
        let dials = SymbolicDials::default();
        let read = || {
            let ev: Evaluation<Sym<Interval>> = evaluate(&r, None, &CancelToken::new(), &opts, Tol::witness()).unwrap();
            let (mut n, mut esc, mut names) = (0, 0, std::collections::BTreeMap::<String, usize>::new());
            let mut valued = Vec::new();
            for id in r.ids() { let st = ev.stand(id).unwrap(); n += st.verdicts().len(); esc += st.escalations().len(); valued.push(ev.value(id).is_some() as u8);
                for e in st.escalations().iter() { *names.entry(format!("{:?}", e.source.predicate)).or_default() += 1; } }
            (n, esc, valued, names)
        };
        println!("SLIDE {lo:e}..{hi:e}: verdicts, escalations, values {:?}", geom_core::sym::with_session_retry(dials.budget(), dials.rules, dials.retry, read).0);
    }
}
/// The kernel's own `passes` on the copy's narrowest draws.
#[test]
fn the_real_door() {
    use geom::{Curve3, Ellipse, Frame, Ray};
    use geom_core::{Real, Size, UnitVec3};
    fn curve<T: geom::StoresFoot>(kind: usize) -> Curve3<T> {
        let k = T::from_f64; let z = k(0.0);
        let frame = || Frame::new(Point3::new(z, z, z), Vec3::new(z, z, k(1.0)), Vec3::new(k(1.0), z, z));
        match kind {
            0 => Curve3::Ellipse(Ellipse::new(frame(), Size::fixture(k(0.35)), Size::fixture(k(0.25)))),
            1 => Curve3::circle(Point3::new(z, z, z), Vec3::new(z, z, k(1.0)), Size::fixture(k(0.25)), Vec3::new(k(1.0), z, z)),
            _ => Curve3::Spiric { frame: frame(), ring: geom::RingTorus::fixture(k(2.0), k(0.5), Tol::witness()), offset: k(0.5) },
        }
    }
    fn read<T: geom::StoresFoot>(kind: usize, s: (f64, f64), q: Point3<f64>, d: Vec3<f64>, at: T) -> (&'static str, usize) {
        let k = T::from_f64;
        let ray = Ray::new(q.map(k), UnitVec3::along(d.map(k)));
        let seed = ray.line().origin + ray.line().dir.get() * at;
        topo::solid_contain::rv_passes(curve::<T>(kind), (k(s.0), k(s.1)), &ray, seed, Band::new(1e-9, 1e-8).unwrap())
    }
    for (what, kind, s, q, d, mid, half) in [
        ("ellipse, a box 2.3 eps wide", 0, (0.47214642966640985, 1.3660905651999582), Point3::new(0.9838803014726314, -0.5170622168031973, -0.08134712290249894), Vec3::new(-0.7242527030878186, 0.6847194079807245, 0.08134712290249894), 8.330810449141227e-8, 1.165990532205575e-9),
        ("spiric, 1.5 eps wide", 2, (-0.22411982850439638, 1.566776124404352), Point3::new(0.5216168149143385, 2.7116387616294704, -0.8209864637087757), Vec3::new(-0.021616814716055543, -0.2820257933159855, 0.9591632630715278), 9.842819593859789e-11, 7.385821670122486e-10),
        ("circle of 0.25, 0.26 wide", 1, (0.9721906220962933, 2.1010979654059225), Point3::new(0.9597160046717108, 0.7626081132373245, 0.024259078363093465), Vec3::new(-0.8389052905844613, -0.5437365267722722, -0.024259078363093465), 9.36779399931912e-2, 1.2846049174992735e-1),
    ] {
        let mid = 1.0 + mid;
        let b = read(kind, s, q, d, Interval::from_bounds(mid - half, mid + half));
        let near = if kind == 1 { 1.0 } else { mid };
        let ms: Vec<_> = [mid - half, mid - 0.5 * half, near, mid + 0.5 * half, mid + half].iter().map(|&t| read(kind, s, q, d, t)).collect();
        println!("REAL {what}: box {b:?} members {ms:?}");
    }
}
