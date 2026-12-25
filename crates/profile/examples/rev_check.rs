use geom_core::{Interval, Point2, Real, Tol};
use profile::*;
use std::collections::BTreeMap;
use std::f64::consts::PI;
fn kind<T: Real>(r: &Result<ConstructedLoop<T>, ReplayError<T>>) -> String where ReplayError<T>: std::fmt::Display {
    match r { Ok(_) => "ok".into(), Err(e) => match &e.kind { ReplayErrorKind::Path(p) => format!("{:?}@{}", p.kind(), e.raised_at()), _ => format!("open@{}", e.raised_at()) } }
}
fn main() {
    let tol = Tol::witness(); let eps = tol.eps();
    println!("eps {eps}");
    let mut out: BTreeMap<String, (usize, String)> = BTreeMap::new();
    let mut note = |k: String, w: String| { let e = out.entry(k).or_insert((0, w)); e.0 += 1; };
    // radii, sweeps, tilt in units of eps over the claimed arm
    for &rad in &[1e-7, 1e-4, 1.0, 1e3, 1e6] {
    for &sw in &[1e-6, 1e-2, 1.0, PI, 5.0, 2.0 * PI - 1e-3, 2.0 * PI - 1e-6] {
    for sgn in [1.0, -1.0] {
    for &t in &[0.0, 0.3, 0.8, 3.0, 8.0, 20.0, 1e3, f64::INFINITY] {
    for rev in [false, true] {
    for lead in 0..5 {
        let sweep: f64 = sw * sgn;
        let chord = 2.0 * rad * (sw / 2.0).sin();
        if chord < 20.0 * eps { continue }
        let own = rad.min(chord);
        let wall = 1.0f64; // incoming leg length
        let arm = if lead <= 1 { own.min(wall) } else { own };
        let tilt = if t.is_infinite() { 0.4 } else { (t * eps / arm).min(0.4) };
        let dir = 0.7f64; // bound heading
        // leg: actual start tangent = heading + tilt (+pi)
        let lv = dir + tilt + if rev { PI } else { 0.0 };
        let (s, c) = lv.sin_cos();
        let ctr = Point2::new(-s * rad * sgn, c * rad * sgn);
        let at = |a: f64| { // rotate -ctr by a about ctr
            let (sa, ca) = a.sin_cos(); let d = (-ctr.x, -ctr.y);
            Point2::new(ctr.x + ca * d.0 - sa * d.1, ctr.y + sa * d.0 + ca * d.1) };
        let (p, q) = (at(sweep), at(sweep / 2.0));
        let lead_steps: Vec<Step<f64>> = {
            let (ds, dc) = dir.sin_cos();
            let back = Point2::new(-dc * wall, -ds * wall);
            match lead {
                0 => vec![Step::At(back), Step::LineTo(Target::Point(Point2::new(0.0, 0.0))), Step::Tangent],
                1 => vec![Step::At(Point2::new(dc * wall, ds * wall)), Step::LineTo(Target::Point(Point2::new(0.0, 0.0))), Step::Cusp],
                2 => vec![Step::At(Point2::new(0.0, 0.0)), Step::Angle(dir)],
                3 => vec![Step::At(Point2::new(0.0, 0.0)), Step::Toward { dx: dc, dy: ds }],
                _ => vec![Step::At(Point2::new(-ds * -wall, dc * -wall)), Step::LineTo(Target::Point(Point2::new(0.0, 0.0))), Step::Turn(dir - (dc).atan2(-ds))],
            } };
        for (m, spec) in [("bulge", ArcData::Bulge { target: Target::Point(p), b: (sweep / 4.0).tan() }),
            ("via", ArcData::Via { q, target: Target::Point(p) }),
            ("center", ArcData::Center { c: ctr, winding: if sgn > 0.0 { ArcSweep::Ccw } else { ArcSweep::Cw }, target: Target::Point(p) })] {
            let mut st = lead_steps.clone(); st.push(Step::ArcTo(spec));
            let a = replay_open(&st, tol);
            let i: Vec<Step<Interval>> = st.iter().map(|x| x.fixture_at(Real::from_f64)).collect();
            let b = replay_open(&i, tol);
            let k = |e: Option<String>| e.unwrap_or("ok".into());
            let ka = k(a.as_ref().err().map(|e| match &e.kind { ReplayErrorKind::Path(p) => format!("{:?}", p.kind()), _ => "T".into() }));
            let kb = k(b.as_ref().err().map(|e| match &e.kind { ReplayErrorKind::Path(p) => format!("{:?}", p.kind()), _ => "T".into() }));
            let real = tilt.sin() * arm / eps;
            let want = if real < 0.95 { if rev { "JunctionCusp" } else { "ok" } } else if real > 10.5 { "DepartureOffDirection" } else { "Undecidable" };
            let w = format!("lead {lead} {m} rad {rad} sweep {sweep} t {t} rev {rev} arm {arm} chord {chord}: {:?}", a.as_ref().err().map(|e| e.to_string().chars().take(160).collect::<String>()));
            let tag = |k: &str| k == want || (want == "Undecidable" && k.contains("scal"));
            if !tag(&ka) { note(format!("f64 {m}: want {want} got {ka}"), w.clone()); } else { note(format!("AGREE f64 {want}"), String::new()); }
            if !tag(&kb) { note(format!("ival {m}: want {want} got {kb}"), w.clone()); } else { note(format!("AGREE ival {want}"), String::new()); }
            // constructed joint only where declared
            if let Ok(ch) = &a { if lead != 0 && lead != 1 {
                for j in ch.joints() { if matches!(j.kind, JointKind::Tangent) { note(format!("undeclared tangent joint lead {lead}"), w.clone()); } } } }
        }
    }}}}}}
    for (k, (n, w)) in out { println!("{n:6} {k}\n         {w}"); }

    // tiny-chord Bulge: is it always caught?
    println!("--- tiny chords");
    let mut res: BTreeMap<String, (usize, String)> = BTreeMap::new();
    for &ch in &[1e-300, 1e-15, 1e-12, 0.5 * eps, 0.99 * eps, 1.01 * eps, 3.0 * eps, 9.0 * eps, 11.0 * eps] {
    for &b in &[0.0, 1e-9, 0.4, 1.0, -1.0, 5.0, 1e3, 1.0 / eps, -1.0 / eps, 3.0 / ch.max(1e-200)] {
    for a in 0..8 { for closing in [false, true] { for d in 0..3 {
        let th = a as f64 * PI / 4.0 + 0.1;
        let tip = Point2::new(2.0, 5.0); let end = Point2::new(2.0 + ch * th.cos(), 5.0 + ch * th.sin());
        let dirs = match d { 0 => Step::Tangent, 1 => Step::Angle(1.0), _ => Step::Cusp };
        let st = if closing {
            vec![Step::At(end), Step::LineTo(Target::Point(Point2::new(4.0, 1.0))), Step::LineTo(Target::Point(Point2::new(2.0, 0.0))), Step::LineTo(Target::Point(tip)), dirs, Step::ArcTo(ArcData::Bulge { target: Target::Start, b })]
        } else {
            vec![Step::At(Point2::new(2.0, 0.0)), Step::LineTo(Target::Point(tip)), dirs, Step::ArcTo(ArcData::Bulge { target: Target::Point(end), b }), Step::LineTo(Target::Point(Point2::new(-3.0, 0.0))), Step::LineTo(Target::Start)]
        };
        let r = replay(&st, tol);
        let k = match &r { Ok(l) => { let v = ConstructedProfile::new(SketchPlane::xy(), vec![l.clone()]).validate(tol); match v { Ok(_) => "VALID".into(), Err(e) => format!("invalid {}", format!("{e:?}").split(|c: char| !c.is_alphanumeric()).next().unwrap()) } } _ => kind(&r) };
        let key = format!("chord/eps {:8.2e} : {k}", ch / eps);
        let e = res.entry(key).or_insert((0, format!("b {b:e} a {a} closing {closing} d {d}"))); e.0 += 1;
    }}}}}
    for (k, (n, w)) in res { println!("{n:5} {k}   e.g. {w}"); }
}
