//! Review probe: a body of two pieces whose planes cross, one of them known
//! only to a box, through the readers that read two edges' meeting.
#![allow(clippy::all, clippy::pedantic, unused, clippy::disallowed_methods)]
use super::*;
use geom_core::Interval;

/// A circle's piece over `span` closed by its chord, alone in its plane.
fn piece<T: geom_core::Decide + crate::props::AtRestPolicy>(body: &mut Body<T>, c: Point3<T>, n: Vec3<T>, u: Vec3<T>, (t0, t1): (f64, f64)) -> FaceKey {
    let tol = Tol::witness();
    let k = T::from_f64;
    let circle = Curve3::circle(c, n, geom_core::Size::one(), u);
    let (p0, p1) = (circle.eval(k(t0)), circle.eval(k(t1)));
    let seed = body.mvfs(p0, geom_brep::FaceSense::ALONG).expect("a seed");
    let plane = body.add_surface(Surface::Plane { frame: geom::Frame::new(Point3::origin(), n, u) });
    let arc = body.mev(MevSite::Lone { r#loop: seed.r#loop }, p1, EdgeCurveSpec {
        description: EdgeDescriptionSpec::Chart { surface: plane, image: None, wrap: false, declared: None },
        carrier: geom_brep::StatedCurve::new(circle), param_start: k(t0), param_end: k(t1),
    }, tol).expect("the arc");
    body.mef(MefSite::Chords { he1: arc.he_minus, he2: arc.he_plus }, EdgeCurveSpec::line_between(p1, p0),
        FaceSurface::Shared { key: plane, sense: geom_brep::FaceSense::AGAINST }, tol).expect("the chord").face
}

fn arc_in<T: geom_core::Decide>(body: &Body<T>, f: FaceKey) -> EdgeKey {
    let curved = |&e: &EdgeKey| body.proven_edge(e).certified().unwrap().carrier().is_curved();
    body.proven_face(f).edge_set().into_iter().find(curved).unwrap()
}

fn read<T: geom_brep::ScalarLanes + geom::StoresFoot + crate::props::AtRestPolicy + geom_core::Decide + geom_core::Bounds>(what: &str, d: T, len: f64) {
    let mut body = Body::<T>::new();
    let (x, y, z) = (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z());
    let k = T::from_f64;
    let fa = piece(&mut body, Point3::new(k(0.0), d, k(0.0)), z, x, (-len, len));
    let fb = piece(&mut body, Point3::new(k(2.0), k(0.0), k(0.0)), y, x, (PI - 1.0, PI + 1.0));
    let (ea, eb) = (arc_in(&body, fa), arc_in(&body, fb));
    let watched = |f: &mut dyn FnMut() -> String| { let b = k_stats::Bracket::open(); let said = f(); let r = b.finish(); format!("{said}, {} escalations on the record", r.escalations.len()) };
    println!("== {what}");
    println!("  meet_off_joints: {}", watched(&mut || format!("{:?}", curved::meet_off_joints(&body, ea, eb, None, band())).chars().take(100).collect()));
    println!("  pass 5' meeting: {}", watched(&mut || match curved_meeting(&body, ea, eb, band()) { None => "unread".into(), Some(None) => "CLEAR".into(), Some(Some(m)) => format!("meets, {:?}", m.kind) }));
    let bound = crate::face_boundary::face_boundary(&body, fb).unwrap().unwrap();
    let edge = body.proven_edge(ea);
    let curve = edge.certified().unwrap();
    let span = geom_brep::curve_pair::Span::new(curve.carrier(), curve.params());
    println!("  face_boundary meets: {}", watched(&mut || format!("{:?}", bound.edges.iter().map(|e| e.meets(&span, band())).collect::<Vec<_>>())));
    println!("  boundary pass: {}", watched(&mut || { let l = bound.located(&span, band()); format!("{} meetings, {} undecided", l.meetings().len(), l.undecided().len()) }));
    let b = k_stats::Bracket::open();
    let errors = census_with(&body, &ContactRecords::default(), band(), Tol::witness(), None, CensusStrategy::Realized, None, Asked::Every, None);
    let r = b.finish();
    println!("  census: {} errors, {} escalations", errors.len(), r.escalations.len());
    for e in errors.iter().take(6) { println!("    {}", format!("{e:?}").chars().take(230).collect::<String>()); }
}

#[test]
#[ignore = "review probe"]
fn rev2_body() {
    use geom_core::sym::{ParamSymbol, with_session_retry}; use geom_core::{Sym, SymBudget, SymRetry, SymRules};
    for (len, w) in [(0.01, 0.02), (0.01, 0.05), (0.003, 0.02), (0.03, 0.05), (0.1, 0.1)] {
        let budget = SymBudget { max_terms: 4096, max_degree: 128 };
        with_session_retry(budget, SymRules::shipped(), SymRetry::kept_atom(), || {
            read::<Sym<Interval>>(&format!("Sym<Interval> len {len} w {w}"), Sym::param_over(ParamSymbol::new(1), Interval::from_bounds(-w, w), -w, w), len)
        });
        read::<f64>("the member at 0", 0.0, len);
        read::<f64>("the member at len/2", len / 2.0, len);
    }
}

fn rss() -> String {
    let s = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    s.lines().filter(|l| l.starts_with("VmHWM")).collect::<String>()
}

/// One reading of the two arcs at the drive's scalar and budget, by stages:
/// what each takes. `P_LEN`, `P_W`, `P_STAGE` (0 the meeting, 1 whether they
/// stand apart, 2 the census's door).
#[test]
#[ignore = "review probe"]
fn rev2_cost() {
    use geom_core::sym::{ParamSymbol, with_session_retry};
    use geom_core::{Sym, SymBudget, SymRetry, SymRules};
    let env = |k: &str, d: f64| std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d);
    let (len, w, stage) = (env("P_LEN", 0.01), env("P_W", 0.02), env("P_STAGE", 0.0) as u32);
    let budget = SymBudget { max_terms: 4096, max_degree: 128 };
    let t = std::time::Instant::now();
    let said = with_session_retry(budget, SymRules::shipped(), SymRetry::kept_atom(), || {
        type S = Sym<Interval>;
        let d: S = Sym::param_over(ParamSymbol::new(1), Interval::from_bounds(-w, w), -w, w);
        let k = <S as Real>::from_f64;
        let mut body = Body::<S>::new();
        let (x, y, z) = (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z());
        let fa = piece(&mut body, Point3::new(k(0.0), d, k(0.0)), z, x, (-len, len));
        let fb = piece(&mut body, Point3::new(k(2.0), k(0.0), k(0.0)), y, x, (PI - 1.0, PI + 1.0));
        let (ea, eb) = (arc_in(&body, fa), arc_in(&body, fb));
        println!("built {:?} {}", t.elapsed(), rss());
        let [a, b] = [ea, eb].map(|e| { let c = body.proven_edge(e).certified().unwrap(); geom_brep::curve_pair::Span::new(c.carrier(), c.params()) });
        match stage {
            0 => format!("{:?}", geom_brep::curve_pair::meet(&a, &b, band()).map(|m| m.points.len()).map_err(|r| r.fault)),
            1 => format!("{:?}", geom_brep::curve_pair::apart_past_ends(&a, &b, &[], None, band())),
            _ => format!("{:?}", curved::meet_off_joints(&body, ea, eb, None, band())),
        }
    });
    println!("stage {stage} len {len} w {w}: {:?} {} {}", t.elapsed(), rss(), format!("{:?}", said.0).chars().take(160).collect::<String>());
}
