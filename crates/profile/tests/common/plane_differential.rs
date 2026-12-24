//! **`profile::seg`'s pair and ray readers against
//! `geom_brep::curve_pair::InOnePlane`**, the reader that takes a pair of
//! coplanar curves everywhere else. `seg` is the oracle.
use geom::StoresFoot;
use geom_brep::SketchLine;
use geom_brep::curve_pair::{Hit, InOnePlane, MeetFault, SketchSpan};
use geom_core::{Band, Interval, Point2, Real, Sym, UnitVec2, Vec2};
use profile::test_support::{CarrierAsRead, ContactAsRead, PairAsRead, RayAsRead, SegmentAsRead};

/// A scalar the two are compared at.
pub trait Lane: StoresFoot {
    /// Its value, or the middle of what encloses it.
    fn mid(self) -> f64;
}
impl Lane for f64 {
    fn mid(self) -> f64 { self }
}
impl Lane for Interval {
    fn mid(self) -> f64 { geom_core::interval::middle_of(self) }
}
impl Lane for Sym<Interval> {
    fn mid(self) -> f64 { self.value().mid() }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Said {
    Apart,
    Meets(Vec<(f64, f64)>, String),
    Run,
    Undecided(String),
}

impl Said {
    pub fn word(&self) -> &'static str {
        match self {
            Self::Apart => "apart",
            Self::Meets(..) => "meets",
            Self::Run => "run",
            Self::Undecided(_) => "undecided",
        }
    }
}

fn lowered<T: Lane>(s: &SegmentAsRead<T>) -> SketchSpan<T> {
    let [a, b] = s.ends;
    match s.carrier {
        CarrierAsRead::Line(along, length) => SketchSpan::line(&SketchLine::along(a, along, length), b),
        CarrierAsRead::Arc(arc) => SketchSpan::arc(a, b, arc).expect("an arc as profile holds it"),
        CarrierAsRead::FullTurn(arc) => SketchSpan::arc(a, b, arc).expect("a turn as profile holds it").endless(),
    }
}

fn meet<T: Lane>(a: SketchSpan<T>, b: SketchSpan<T>, band: Band) -> Said {
    match InOnePlane::in_sketch(a, b).meet(band) {
        Err(e) => Said::Undecided(match e.fault {
            MeetFault::Escalated(i) => i.predicate.map_or("none".into(), |p| p.to_string()),
            other => format!("{other:?}").chars().take(60).collect(),
        }),
        Ok(m) if m.shares_a_run() => Said::Run,
        Ok(m) if m.points.is_empty() => Said::Apart,
        Ok(m) => Said::Meets(
            m.points.iter().map(|p| (p.point.x.mid(), p.point.y.mid())).collect(),
            m.points.iter().map(|p| { let w = |h: &Hit<T>| match h { Hit::End(e) => format!("{e:?}"), Hit::On { .. } => "on".into() }; format!("{}/{}", w(&p.on_a), w(&p.on_b)) }).collect::<Vec<_>>().join(","),
        ),
    }
}

pub fn both<T: Lane>(p: &PairAsRead<T>, band: Band) -> (Said, Said) {
    let seg = match &p.read {
        Err(e) => Said::Undecided(e.map_or("none".into(), |p| p.to_string())),
        Ok(None) => Said::Run,
        Ok(Some(c)) if c.is_empty() => Said::Apart,
        Ok(Some(c)) => Said::Meets(c.iter().map(|(p, _)| (p.x.mid(), p.y.mid())).collect(),
            c.iter().map(|(_, k)| format!("{k:?}")).collect::<Vec<_>>().join(",")),
    };
    (seg, meet(lowered(&p.pair[0]), lowered(&p.pair[1]), band))
}

/// Furthest any point of one is from the nearest of the other.
pub fn spread(a: &[(f64, f64)], b: &[(f64, f64)]) -> f64 {
    let from = |a: &[(f64, f64)], b: &[(f64, f64)]| a.iter().map(|p| b.iter().map(|q| (p.0 - q.0).hypot(p.1 - q.1)).fold(f64::INFINITY, f64::min)).fold(0.0, f64::max);
    from(a, b).max(from(b, a))
}

pub fn ray<T: Lane>(r: &RayAsRead<T>, band: Band) -> Said {
    let far = r.segment.ends.iter().map(|p| (p.x.mid() - r.origin.x.mid()).abs() + (p.y.mid() - r.origin.y.mid()).abs()).fold(1.0, f64::max)
        + match r.segment.carrier { CarrierAsRead::Line(..) => 0.0, CarrierAsRead::Arc(a) | CarrierAsRead::FullTurn(a) => 4.0 * a.radius.mid().abs() };
    let dir = UnitVec2::chord(Vec2::new(T::from_f64(r.dir.0), T::from_f64(r.dir.1))).0;
    let len = T::from_f64(2.0 * far);
    let line = SketchLine::along(r.origin, dir, len);
    let end = r.origin + dir.get() * len;
    meet(SketchSpan::line(&line, end), lowered(&r.segment), band)
}

/// Prints how the two read a pair.
pub fn report<T: Lane>(corpus: &str, what: &str, p: &PairAsRead<T>, band: Band) {
    let (s, i) = both(p, band);
    let sp = match (&s, &i) { (Said::Meets(a, _), Said::Meets(b, _)) => spread(a, b), _ => 0.0 };
    let show = |s: &Said| match s { Said::Meets(_, w) => format!("[{w}]"), Said::Undecided(w) => format!("({w})"), _ => String::new() };
    println!("D|{corpus}|{}|{}/{}|{}|{sp:.2e}|{}|{}|{what}|{:?}", std::any::type_name::<T>().replace("geom_core::", "").replace("interval::", "").replace("sym::scalar::", ""), s.word(), i.word(), if p.neighbours { "nb" } else { "" }, show(&s), show(&i),
        p.pair.iter().map(|s| s.ends.map(|p| (p.x.mid(), p.y.mid()))).collect::<Vec<_>>());
}

pub fn report_ray<T: Lane>(corpus: &str, r: &RayAsRead<T>, band: Band) {
    let i = ray(r, band);
    println!("R|{corpus}|{}|{:?}|{:?}", std::any::type_name::<T>(), r.count, i);
}
