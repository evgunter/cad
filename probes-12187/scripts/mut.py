p='/root/.local/share/cad-work/review-12187/cad/crates/topo/src/shell.rs'
s=open(p).read()
def r(a,b,n=1):
    global s
    assert s.count(a)>=1,(a,s.count(a))
    if n==1: assert s.count(a)==1,(a,s.count(a))
    s=s.replace(a,b)
r("""        let slope = self.carrier.deriv(if at_start { t0 } else { t1 }).dot(m);
        let bend =""","""        let at_start = at_start != (rvm() == 16);
        let slope = self.carrier.deriv(if at_start { t0 } else { t1 }).dot(m);
        let slope = match rvm() { 3 => slope * T::from_f64(2.0), 15 => T::from_f64(1e9), 20 => self.carrier.deriv(if at_start { t0 } else { t1 }).norm(), _ => slope };
        let halfm = match rvm() { 4 => 0.0, 5 => 0.25, 6 => 1.0, _ => 0.5 };
        if rvm() == 2 { return (slope - T::from_f64(0.5) * geom::carrier_speed::accel_hi_over(&self.carrier, geom_brep::curve_face::ascending((t0, t1))) * width) * width; }
        let bend =""")
r("(slope.abs() - T::from_f64(0.5) * bend * width) * width","(slope.abs() - T::from_f64(halfm) * bend * width) * if rvm() == 18 { T::one() } else { width }")
r("(a.up != b.up).then(|| match (a.on_line, b.on_line) {","(a.up != b.up).then(|| if rvm() == 7 { root() } else if rvm() == 8 && (a.on_line || b.on_line) { if a.on_line { line.height(q) } else { line.height(p) } } else { match (a.on_line, b.on_line) {")
r("""                _ => root(),
            })""","""                _ => root(),
            }})""")
r("on_line: sign == Sign::Zero,","on_line: sign == Sign::Zero && rvm() != 11,")
r("(Stand { on_line: true, .. }, Stand { clear: true, .. }) => Some(true),","_ if rvm() == 17 => None,\n                        (Stand { on_line: true, .. }, Stand { on_line: false, .. }) if rvm() == 14 => Some(true),\n                        (Stand { on_line: false, .. }, Stand { on_line: true, .. }) if rvm() == 14 => Some(false),\n                        (Stand { on_line: true, .. }, Stand { clear: true, .. }) => Some(true),")
r("PieceWay::Misses => (ShellRead::WallBallMisses, perp - rho),","PieceWay::Misses if rvm() == 19 => (ShellRead::WallBallMisses, T::one()),\n                                PieceWay::Misses => (ShellRead::WallBallMisses, perp - rho),")
r("if wide && splits < ARC_SPLIT_BUDGET {","let wide = match rvm() { 9 => false, 10 => matches!(decide(ShellRead::WallBallRadius, Margin::of(rho), band), Ok(Sign::Positive)), _ => wide };\n                        if wide && splits < ARC_SPLIT_BUDGET {")
s+="""
/// REVIEW PROBE: which mutant runs, 0 for none.
#[allow(clippy::all, clippy::disallowed_methods)]
fn rvm() -> u32 {
    static M: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
    *M.get_or_init(|| std::env::var("RV_MUT").ok().and_then(|v| v.parse().ok()).unwrap_or(0))
}
"""
open(p,'w').write(s)
