import re
R='/root/.local/share/cad-work/review-d/crates/geom-brep/src/'
def sub(f,a,b,n=1):
    s=open(R+f).read(); assert s.count(a)>=1,(f,a); s=s.replace(a,b,n); open(R+f,'w').write(s)
sub('lib.rs','pub mod curve_face;','''/// review
pub mod review_i {
    /// 1 old clear, 2 old centred, 4 old charge
    pub static OLD: core::sync::atomic::AtomicU8 = core::sync::atomic::AtomicU8::new(0);
    /// on
    pub fn old(bit: u8) -> bool { OLD.load(core::sync::atomic::Ordering::Relaxed) & bit != 0 }
}
pub mod curve_face;''')
f='curve_face/conic_elliptic.rs'
sub(f,'for halved in 0..=Allowed::fixed(HALVINGS).limit() {','for halved in 0..=(if crate::review_i::old(1) { 40 } else { Allowed::fixed(HALVINGS).limit() }) {')
sub(f,'(halved == 0).then_some','(halved == 0 && !crate::review_i::old(1)).then_some')
f='pair_section/ruling.rs'
sub(f,'''        let (mid, _) = self.axis_distance(&Cell::at(cell.mid()));
''','''        if crate::review_i::old(2) { return (delta, slope); }
        let (mid, _) = self.axis_distance(&Cell::at(cell.mid()));
''')
s=open(R+f).read()
k=s.index('    /// **The cells a sweep takes beside a tangency grow')
s=s[:k]+r'''
    #[test]
    fn review_i_centred() {
        use super::{Form, RuledCone};
        let n: usize = std::env::var("RI_N").ok().and_then(|s| s.parse().ok()).unwrap_or(200_000);
        let mut seed = 77u64;
        let mut next = || { seed = seed.wrapping_add(0x9E3779B97F4A7C15); let mut z = seed; z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9); z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB); ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64 };
        let (mut bad, mut wide, mut pole, mut zero, mut tighter, mut checks) = (0, 0, 0, 0, 0, 0u64);
        let mut worst = f64::NEG_INFINITY;
        for i in 0..n {
            let mut r = |a: f64, b: f64| a + (b - a) * next();
            let unit = |r: &mut dyn FnMut(f64, f64) -> f64| loop { let v = Vec3::new(r(-1.0, 1.0), r(-1.0, 1.0), r(-1.0, 1.0)); if v.norm() > 0.2 && v.norm() < 1.0 { break v.normalize(); } };
            let axis = unit(&mut r); let nn = axis.orthonormal_basis().0; let m = axis.cross(nn);
            let al = r(0.02, 1.5); let size = 10f64.powf(r(-3.0, 2.0));
            let apex = Point3::origin() + unit(&mut r) * (size * r(0.0, 5.0));
            // a chosen ruling, which the axis is (nearly) along, or meets, or neither
            let phi = r(0.0, core::f64::consts::TAU); let v0 = axis * al.cos() + (nn * phi.cos() + m * phi.sin()) * al.sin();
            let how = i % 5; let hair = 10f64.powf(r(-16.0, -1.0));
            let d = match how { 0 | 1 => (v0 + unit(&mut r) * if how == 0 { hair } else { 0.0 }).normalize(), _ => unit(&mut r) };
            let at = match how { 0 | 1 => apex + unit(&mut r) * (size * r(0.0, 1.0)), 2 => apex + v0 * (size * r(0.1, 2.0)), 3 => apex + v0 * (size * r(0.1, 2.0)) + unit(&mut r) * (size * hair), _ => apex + unit(&mut r) * (size * r(0.0, 2.0)) };
            let ratio = 10f64.powf(r(0.0, 1.3)); let rad = size * r(0.05, 1.0);
            let partner = if r(0.0, 1.0) < 0.5 { Form::cylinder(geom::Line { origin: at, dir: geom_core::UnitVec3::along(d) }, rad) } else {
                let (a, b) = if r(0.0, 1.0) < 0.5 { (rad * ratio, rad) } else { (rad, rad * ratio) };
                Form::elliptic(at, &geom::Frame::new(at, d, d.orthonormal_basis().0), geom::SectionAxes::fixture(a, b, geom_core::Tol::witness())) };
            let cone = RuledCone { apex, axis, n: nn, m, sc: al.sin_cos(), partner, lever: ExtentBall::fixture(apex, 10.0 * size).lever() };
            let w = 10f64.powf(r(-12.0, 0.0)); let off = r(-2.0, 2.0);
            let (lo, hi) = ((phi + w * (off - 1.0)).clamp(-0.049, 6.33), (phi + w * (off + 1.0)).clamp(-0.049, 6.33)); if hi <= lo { continue; }
            let cell = Cell::new(lo, hi);
            let (c, s) = cone.centred_axis_distance(&cell); let (direct, _) = cone.axis_distance(&cell);
            if s.size() > 1e300 { wide += 1; }
            let den = cone.dir(&cell).cross(cone.partner.d).norm(); if den.lo <= 0.0 { pole += 1; }
            if direct.lo <= 0.0 { zero += 1; }
            if c.hi - c.lo < 0.9 * (direct.hi - direct.lo) { tighter += 1; }
            if !(c.lo.is_finite() && c.hi.is_finite() && c.lo <= c.hi) { bad += 1; println!("NOT FINITE {i} {c:?}"); continue; }
            for k in 0..=12 {
                let t = (lo + (hi - lo) * if k < 9 { f64::from(k) / 8.0 } else { r(0.0, 1.0) }).clamp(lo, hi);
                let (p, _) = cone.axis_distance(&Cell::at(t)); checks += 1;
                let miss = (c.lo - p.hi).max(p.lo - c.hi); 
                if miss > 0.0 { bad += 1; if bad < 20 { println!("MISS {i} how {how} {miss:e} w {w:e} {c:?} {p:?} slope {s:?}"); } }
                let mid = 0.5 * (p.lo + p.hi); worst = worst.max(((c.lo - mid).max(mid - c.hi)) / (p.hi - p.lo + 1e-300));
            }
        }
        println!("cells {n} checks {checks} bad {bad} slopes unbounded {wide} pole {pole} zero {zero} tighter {tighter} worst {worst}");
        assert_eq!(bad, 0);
    }

'''+s[k:]
open(R+f,'w').write(s)
f='curve_face/conic_elliptic_rows.rs'
s=open(R+f).read()
s+=r'''
#[test]
fn review_i_cut_edges() {
    use std::collections::BTreeMap;
    let (zero, kappa) = (band().zero(), band().escalate());
    let n: usize = std::env::var("RI_N").ok().and_then(|s| s.parse().ok()).unwrap_or(20_000);
    let mut rng = test_utils::fuzz::start("review-i");
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    let mut slow = core::time::Duration::ZERO;
    let mut bad = 0;
    for case in 0..n {
        let axis = unit(|lo, hi| rng.range(lo, hi));
        let ratio = [1.0, 1.4, 5.0, 20.0][case % 4];
        let short = rng.log_uniform(0.05, 1.0);
        let semi = if rng.unit() < 0.5 { [short * ratio, short] } else { [short, short * ratio] };
        let post = Post::new(Point3::new(rng.range(-3.0, 3.0), rng.range(-3.0, 3.0), 0.5), axis, semi);
        let big = short * ratio * rng.log_uniform(0.05, 20.0);
        let small = if rng.unit() < 0.5 { big } else { big * rng.range(0.05, 1.0) };
        let centre = post.at([rng.range(-1.5, 1.5) * semi[0] + rng.range(-1.0, 1.0) * big, rng.range(-1.5, 1.5) * semi[1] + rng.range(-1.0, 1.0) * big, rng.range(-2.0, 2.0)]);
        let nn = unit(|lo, hi| rng.range(lo, hi)).to_array(); let u = unit(|lo, hi| rng.range(lo, hi)).to_array();
        let carrier = ellipse(centre.to_array(), nn, u, big, small);
        let distance = |t: f64| post.distance(carrier.eval(t));
        let t0 = rng.range(-PI, PI);
        let roots = crossings(distance, t0, t0 + TAU);
        let roots: Vec<f64> = roots.iter().map(|r| r.0).collect();
        if roots.is_empty() { continue; }
        let root = roots[(rng.unit() * roots.len() as f64) as usize % roots.len()];
        let next = roots.iter().map(|&x| { let d = (x - root).rem_euclid(TAU); if d < 1e-9 { TAU } else { d } }).fold(TAU, f64::min);
        let h = 1e-6; let rate = ((distance(root + h) - distance(root - h)) / (2.0 * h)).abs();
        let over = [-30.0, -12.0, -5.0, -0.5, 0.0, 0.5, 5.0, 9.0, 11.0, 12.0, 30.0, 1000.0][(rng.unit() * 12.0) as usize % 12];
        let start = root + over * zero / rate.max(1e-3);
        let len = (next * [0.1, 0.5, 0.97][(rng.unit() * 3.0) as usize % 3]).max(1e-6);
        let span = (start, start + len);
        let [(least, _), (most, _)] = extremes(&post, &carrier, span);
        let ends = [distance(span.0), distance(span.1)];
        let least = least.min(ends[0]).min(ends[1]); let most = most.max(ends[0]).max(ends[1]);
        let off = if least > 0.0 { least } else if most < 0.0 { -most } else { 0.0 };
        let read = |old: u8| { crate::review_i::OLD.store(old, core::sync::atomic::Ordering::Relaxed); let clock = std::time::Instant::now();
            let r = match pose(&Span::new(&carrier, span), &post.wall(), band()) {
            Ok(Pose::Apart) => "apart", Ok(Pose::Lies(_)) => "on", Ok(Pose::Isolated(_)) => "walked", Ok(_) => "other",
            Err(Undecided { why: PoseRefusal::InBand { rung: PoseRung::Extreme, .. }, .. }) => "extreme",
            Err(Undecided { why: PoseRefusal::InBand { rung: PoseRung::WithinBand, .. }, .. }) => "within", Err(_) => "other error" }; (r, clock.elapsed()) };
        let (old, _) = read(1); let (new, took) = read(0); slow = slow.max(took);
        let reach = (centre - post.frame.origin()).norm() + big; let grain = 16.0 * f64::EPSILON * reach * reach / short;
        let truth = if off > kappa + grain { "past" } else if off > zero + grain { "gap" } else { "meets" };
        *tally.entry(format!("{truth:6} old {old:8} new {new}")).or_default() += 1;
        if new == "apart" && off < kappa - grain - 1e-3 * kappa || new == "extreme" && off > 1.05 * kappa + grain { bad += 1; println!("BAD {case} {new} old {old} off {:.3} ε ratio {ratio} {span:?} over {over}", off / zero); }
        if truth == "meets" && new == "extreme" { println!("REFUSED {case} new {new} old {old}: off {:.3} least {:.3} most {:.3} over {over} rate {rate:.3} ratio {ratio} grain {:.2}", off / zero, least / zero, most / zero, grain / zero); }
    }
    for (k, v) in &tally { println!("{v:7} {k}"); }
    println!("slowest {slow:?} bad {bad}");
    assert_eq!(bad, 0);
}
'''
# within-band refusals in the fuzz row: how far the span's farthest point is
a='''        if said == Said::Gap {
            assert!(off.abs() < 1.05 * kappa, "{what}");'''
assert s.count(a)==1
s=s.replace(a,a+'''
            let far_out = least.abs().max(most.abs());
            println!("GAP case {case} off {:.2} far {:.2} within {}", off / zero, far_out / zero, matches!(pose(&Span::new(&carrier, span), &post.wall(), band()), Err(Undecided { why: PoseRefusal::InBand { rung: PoseRung::WithinBand, .. }, .. })));''')
open(R+f,'w').write(s)
