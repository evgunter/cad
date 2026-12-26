//! stdin: one case a line, `eps k lane mode share A.. B..`; stdout: what the reader says.
use geom::{Curve3, Frame, StoresFoot, Surface};
use geom_brep::curve_pair::on_surface::Charted;
use geom_brep::curve_pair::*;
use geom_brep::keys::SurfaceKey;
use geom_core::lift::Stated;
use geom_core::*;
use std::io::{BufRead, Write};

struct Sp { c: Curve3<f64>, t: (f64, f64), v: [[f64; 2]; 2] }
fn frame() -> Frame<f64> {
    Frame::new(Point3::origin(), Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0))
}
fn span(it: &mut dyn Iterator<Item = &str>) -> Sp {
    let kind = it.next().unwrap();
    let n = match kind { "L" => 4, "A" => 8, "E" => 11, _ => panic!("{kind}") };
    let x: Vec<f64> = (0..n).map(|_| it.next().unwrap().parse().unwrap()).collect();
    let v = [[x[0], x[1]], [x[2], x[3]]];
    let p = |x: f64, y: f64| Point3::new(x, y, 0.0);
    match kind {
        "L" => {
            let (l, len) = geom::Line::chord(p(x[0], x[1]), p(x[2], x[3]));
            Sp { c: Curve3::Line(l), t: (0.0, len), v }
        }
        // centre, r, sweep; seamed at the start vertex
        "A" => {
            let on = Frame::new(p(x[4], x[5]), Vec3::new(0.0, 0.0, x[7].signum()),
                Vec3::new(x[0] - x[4], x[1] - x[5], 0.0));
            Sp { c: Curve3::Circle(geom::Circle::new(on, Size::fixture(x[6]))), t: (0.0, x[7].abs()), v }
        }
        // centre, p, q, tilt, t0, t1
        _ => {
            let on = Frame::new(p(x[4], x[5]), Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(x[8].cos(), x[8].sin(), 0.0));
            Sp { c: Curve3::Ellipse(geom::Ellipse::new(on, Size::fixture(x[6]), Size::fixture(x[7]))), t: (x[9], x[10]), v }
        }
    }
}
trait Up: StoresFoot { fn up(x: f64) -> Self; fn curve(c: &Curve3<f64>) -> Curve3<Self>; fn fr() -> Frame<Self>; }
impl Up for f64 { fn up(x: f64) -> f64 { x } fn curve(c: &Curve3<f64>) -> Curve3<f64> { c.clone() } fn fr() -> Frame<f64> { frame() } }
macro_rules! up { ($t:ty) => { impl Up for $t {
    fn up(x: f64) -> Self { <$t as Real>::from_f64(x) }
    fn curve(c: &Curve3<f64>) -> Curve3<Self> { c.fixture_at(Stated(<$t as Real>::from_f64)) }
    fn fr() -> Frame<Self> { frame().fixture_at(<$t as Real>::from_f64) } } } }
up!(Interval); up!(Dual64);
fn say<T: Up>(eps: f64, k: f64, mode: &str, share: &str, s: [&Sp; 2]) -> String {
    let band = Band::new(eps, k * eps).unwrap();
    let cs = s.map(|s| T::curve(&s.c));
    let spans = [0, 1].map(|i| {
        let v = s[i].v.map(|v| Point3::new(T::up(v[0]), T::up(v[1]), T::up(0.0)));
        Span::new(&cs[i], (T::up(s[i].t.0), T::up(s[i].t.1)))
            .joined(SpanEnd::Start, v[0], band).joined(SpanEnd::Stop, v[1], band)
    });
    let got = if mode == "space" { meet(&spans[0], &spans[1], band) } else {
        let rec = Charted::record(SurfaceKey::default(), &Surface::Plane { frame: T::fr() });
        let [a, b] = spans;
        let pair = InOnePlane::on_record(&rec, [(rec.key(), a), (rec.key(), b)]).unwrap();
        #[cfg(feature = "head")]
        let pair = {
            let e = |c| if c == '0' { SpanEnd::Start } else { SpanEnd::Stop };
            let vs: Vec<_> = share.split(',').filter(|s| s.len() == 2)
                .map(|s| { let mut c = s.chars(); (e(c.next().unwrap()), e(c.next().unwrap())) }).collect();
            if vs.is_empty() { pair } else { pair.sharing(&vs, band) }
        };
        #[cfg(not(feature = "head"))]
        let _ = share;
        pair.meet(band)
    };
    let hit = |h: Hit<T>| match h { Hit::On { t, .. } => format!("{:?}", t.middle().unwrap()),
        Hit::End(SpanEnd::Start) => "start".into(), Hit::End(SpanEnd::Stop) => "stop".into() };
    let one = |m: &Meeting<T>| {
        let k = match &m.kind { MeetingKind::Crossing => "X".into(), MeetingKind::Touch { parting: p } => format!("T{:?}{:?}", p.of_first, p.of_second),
            MeetingKind::AtEnd => "E".into(), MeetingKind::Along => "A".into(), MeetingKind::Undecided => "U".to_string() };
        format!("{:?},{:?},{},{},{k}", m.point.x.middle().unwrap(), m.point.y.middle().unwrap(), hit(m.on_a), hit(m.on_b))
    };
    match got {
        Err(r) => format!("R|{:?}|{}", match r.fault { MeetFault::Escalated(i) => format!("esc {}", i.predicate.map_or("?", |p| p.name())),
            MeetFault::Touch(i) => format!("touch {}", i.predicate.map_or("?", |p| p.name())), f => format!("{f:?}") },
            r.found.iter().map(one).collect::<Vec<_>>().join(";")),
        Ok(m) => {
            #[cfg(feature = "head")]
            let j = m.took_in.iter().map(|(k, m)| format!("{k}@{}", one(m))).collect::<Vec<_>>().join(";");
            #[cfg(not(feature = "head"))]
            let j = String::new();
            format!("{}|{}|{j}", if m.shared.is_some() { "S" } else { "P" }, m.points.iter().map(one).collect::<Vec<_>>().join(";"))
        }
    }
}
/// A host and the hull of two members of a leg, read as sketch segments over the box.
#[cfg(feature = "head")]
fn hulled(eps: f64, k: f64, share: &str, it: &mut dyn Iterator<Item = &str>) -> String {
    let band = Band::new(eps, k * eps).unwrap();
    let mut raw = || { let kind = it.next().unwrap().to_owned(); let n = if kind == "L" { 4 } else { 8 };
        (kind, (0..n).map(|_| it.next().unwrap().parse::<f64>().unwrap()).collect::<Vec<_>>()) };
    let (h, b0, b1) = (raw(), raw(), raw());
    let hull = |(k, x): &(String, Vec<f64>), (_, y): &(String, Vec<f64>)| {
        let v: Vec<Interval> = x.iter().zip(y).map(|(a, b)| Interval::from_bounds(a.min(*b), a.max(*b))).collect();
        let (a, b) = (Point2::new(v[0], v[1]), Point2::new(v[2], v[3]));
        if k == "L" { SketchSpan::line(&geom_brep::SketchLine::through(a, b).unwrap(), b) }
        else { SketchSpan::arc(a, b, Arc2 { centre: Point2::new(v[4], v[5]), radius: v[6], sweep: v[7] }).unwrap() } };
    let e = |c| if c == '0' { SpanEnd::Start } else { SpanEnd::Stop };
    let mut c = share.chars(); let v = (e(c.next().unwrap()), e(c.next().unwrap()));
    match InOnePlane::in_sketch(hull(&h, &h), hull(&b0, &b1)).sharing(&[v], band).meet(band) {
        Err(r) => format!("R|{:?}|", match r.fault { MeetFault::Escalated(i) => i.predicate.map_or("?", |p| p.name()), _ => "other" }),
        Ok(m) => format!("{}|{}|{}", if m.shared.is_some() { "S" } else { "P" }, m.points.len(), m.took_in.len()),
    }
}
#[cfg(not(feature = "head"))]
fn hulled(_: f64, _: f64, _: &str, _: &mut dyn Iterator<Item = &str>) -> String { panic!() }
fn main() {
    let out = std::io::stdout(); let mut out = std::io::BufWriter::new(out.lock());
    for l in std::io::stdin().lock().lines() {
        let l = l.unwrap(); let mut it = l.split_whitespace();
        let eps: f64 = it.next().unwrap().parse().unwrap(); let k: f64 = it.next().unwrap().parse().unwrap();
        let (lane, mode, share) = (it.next().unwrap(), it.next().unwrap(), it.next().unwrap());
        if lane == "b" { writeln!(out, "{}", hulled(eps, k, share, &mut it)).unwrap(); continue; }
        let a = span(&mut it); let b = span(&mut it);
        let r = std::panic::catch_unwind(|| match lane {
            "f" => say::<f64>(eps, k, mode, share, [&a, &b]), "i" => say::<Interval>(eps, k, mode, share, [&a, &b]),
            "d" => say::<Dual64>(eps, k, mode, share, [&a, &b]), _ => panic!() }).unwrap_or("PANIC".into());
        writeln!(out, "{r}").unwrap();
    }
}
