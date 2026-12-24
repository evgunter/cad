import re
p='crates/geom/src/curves/nurbs.rs';s=open(p).read()
def rep(a,b,n=1):
    global s
    assert s.count(a)==n,(a,s.count(a)); s=s.replace(a,b)
helper='''
/// REVIEW PROBE (planted).
pub(crate) fn rp_log<T>(what: &str, n: usize, d: &dyn core::fmt::Debug) {
    if n > 60 && std::env::var_os("RP_TRACE").is_some() {
        use std::hash::{Hash as _, Hasher as _};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        format!("{d:?}").hash(&mut h);
        eprintln!("RP\\t{what}\\t{}\\t{:016x}\\t{:?}", core::any::type_name::<T>(), h.finish(), std::thread::current().id());
    }
}

macro_rules! nurbs_curve {'''
rep('\nmacro_rules! nurbs_curve {',helper)
rep('session_memo(&self.memo.speed, || self.speed_lower_bound_uncached())','session_memo(&self.memo.speed, || { rp_log::<T>("speed", self.control.len(), self); self.speed_lower_bound_uncached() })')
rep('''                session_memo(&self.memo.speed_sup, || {
                    geom_core::SupSpeed::new(''','''                session_memo(&self.memo.speed_sup, || { rp_log::<T>("speed_sup", self.control.len(), self);
                    geom_core::SupSpeed::new(''')
rep('session_memo(&self.memo.accel, || self.accel_upper_bound_uncached())','session_memo(&self.memo.accel, || { rp_log::<T>("accel", self.control.len(), self); self.accel_upper_bound_uncached() })')
rep('session_memo(&self.memo.accel_spans, || Arc::new(self.accel_spans_uncached()))','session_memo(&self.memo.accel_spans, || { rp_log::<T>("accel_spans", self.control.len(), self); Arc::new(self.accel_spans_uncached()) })')
rep('''                #[cfg(any(test, feature = "test-support"))]
                speed_cuts::one::<T>();''','''                rp_log::<T>("CUT", self.control.len(), self);
                #[cfg(any(test, feature = "test-support"))]
                speed_cuts::one::<T>();''')
rep('''        session_memo(&self.memo.brackets, || {
            Arc::new(geom_core::scalar_map::Reads::read_brackets(self))''','''        session_memo(&self.memo.brackets, || { rp_log::<T>("BRACKETS", self.control.len(), self);
            Arc::new(geom_core::scalar_map::Reads::read_brackets(self))''')
rep('''                Self { knots, control, weights, memo: Arc::default(), $($spans: None,)? }''','''                let born = Self { knots, control, weights, memo: Arc::default(), $($spans: None,)? };
                rp_log::<T>("BIRTH", born.control.len(), &born);
                born''')
rep('''                Ok(Self { knots, control, weights, memo: Arc::default(), $($spans: None,)? })''','''                let born = Self { knots, control, weights, memo: Arc::default(), $($spans: None,)? };
                rp_log::<T>("BIRTH", born.control.len(), &born);
                Ok(born)''')
# Sym-session probe
s+='''
#[cfg(test)]
mod review_probe2 {
    use super::NurbsCurve3;
    use crate::Curve3;
    use geom_core::spline::KnotVector;
    use geom_core::{Point3, Real as _, Sym};
    use std::sync::Arc;
    #[test]
    fn rp_sym_counts() {
        use geom_core::SymBudget;
        use geom_core::sym::with_session;
        let control = [-2.0, 2.0, -2.0, 2.0, -2.0].into_iter().zip(0..)
            .map(|(x, z)| Point3::new(x, 0.0, f64::from(z))).collect();
        let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 2.0, 2.0, 2.0, 2.0], 3).unwrap();
        let n = NurbsCurve3::new(knots, control, vec![1.0; 5]).unwrap();
        let budget = SymBudget { max_terms: 64, max_degree: 8 };
        let mk = || Curve3::Nurbs(Arc::new(n.fixture_at(Sym::<f64>::from_f64)));
        let (a, half) = with_session(budget, || { let c = mk(); crate::carrier_speed::speed_sup(&c).get().value() });
        let (b, pair) = with_session(budget, || { let c = mk(); crate::carrier_speed::speed_range(&c).1.get().value() });
        eprintln!("sym: half {a} {half:?}\\nsym: pair {b} {pair:?}");
    }
}
'''
open(p,'w').write(s)
# planted sweep test: ball minus stub, counts
p='crates/sweep/tests/a_ball_and_rod_boolean_reads_what_its_doors_keep.rs';s=open(p).read()
s+='''
#[test]
fn rp_ball_minus_stub() {
    let tol = Tol::witness();
    let ball = finished("a", ball_poled(1.0, Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0), tol), tol);
    let lp = profile::circle(Point2::new(0.5, 0.2), 0.4, tol).unwrap();
    let plane = SketchPlane::xy_at(Point3::new(0.0, 0.0, 0.3));
    let profile = Profile::new(plane, vec![lp.into()]).validate(tol).unwrap();
    let body = extrude(&profile, Extrusion::Distance { depth: 1.7, side: ExtrudeSide::Along }, tol).unwrap().body.into_body();
    let stub = at_rest(&body, tol);
    eprintln!("RPSTART");
    let (cuts, ok) = geom::test_support::certified_speed_cuts_by(|| topo::boolean::subtract(&ball, &stub, tol).expect("minus").body().is_some());
    eprintln!("RPEND minus stub: certified cuts on this thread {cuts}, body {ok}");
}
'''
s=s.replace('''    let rod = rod(tol);
    let (cuts, (locus, row))''','''    let rod = rod(tol);
    eprintln!("RPSTART");
    let (cuts, (locus, row))''')
s=s.replace('''    assert!(
        (1..=4).contains(&cuts),''','''    eprintln!("RPEND union rod: certified cuts on this thread {cuts}");
    assert!(
        (1..=4).contains(&cuts),''')
open(p,'w').write(s)
