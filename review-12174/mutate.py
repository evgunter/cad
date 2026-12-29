import re
p='/root/.local/share/cad-work/review-12174/mut/crates/topo/src/offset_axial.rs'
s=open(p).read()
def r(a,b,n=1):
    global s
    assert s.count(a)==n,(s.count(a),a); s=s.replace(a,b)
r("Ok(Meeting::Crosses(crossing(sense).at))","let sense = if mu(1) { -sense } else { sense };\n    Ok(Meeting::Crosses(crossing(sense).at))")
r("let over = two * across / (sum.powi(2) + (ka * across).powi(2));","let sum = if mu(3) { two * self.sine() } else { sum };\n        let over = two * across / (sum.powi(2) + if mu(2) { T::zero() } else { (ka * across).powi(2) });")
r("let v = (n.0 * out - n.1 * along, n.1 * out + n.0 * along);\n        self.followed(v, (d, d)","let along = if mu(4) { T::zero() } else { along };\n        let out = if mu(5) { d / cos } else { out };\n        let v = (n.0 * out - n.1 * along, n.1 * out + n.0 * along);\n        self.followed(v, (d, d)")
r("    let common = if picks(","    let common = if mu(6) { T::zero() } else if picks(")
r("    let together = |zero","    let near = (near || mu(8)) && !mu(7);\n    let together = |zero")
r("        let Some(zero) = apart?.at_zero() else {","        if mu(10) { return Ok(Meeting::Unplaced); }\n        let Some(zero) = apart?.at_zero() else {")
r("        return match decide(OffsetAxialRead::SameWay","        if mu(11) { return Ok(together(zero)); }\n        return match decide(OffsetAxialRead::SameWay")
r("        Sign::Zero => return apart.map(|_| Meeting::Tied),","        Sign::Zero if mu(12) => T::one(),\n        Sign::Zero if mu(19) => return Ok(Meeting::Tied),\n        Sign::Zero => return apart.map(|_| Meeting::Tied),")
r("clear: self.clear.min(clear / scale),","clear: if mu(13) { clear / scale } else { self.clear.min(clear / scale) },")
r("    for &arm in arms {\n        let resolved =","    for &arm in arms {\n        if mu(14) { break; }\n        let resolved =")
r("Margin::of(start.sine() / start.spread()),","Margin::of(if mu(15) { start.sine() } else { start.sine() / start.spread() }),")
r("picks(a.d.abs() - b.d.abs())","picks(if mu(17) { b.d.abs() - a.d.abs() } else { a.d.abs() - b.d.abs() })")
r("let b = if picks(-(a.m.0","let b = if !mu(18) && picks(-(a.m.0")
r("Ok(Meeting::Tied) => Rung::Aborts(Err(tie(vertex, surfaces))),","Ok(Meeting::Tied) if mu(20) => Rung::Passes,\n            Ok(Meeting::Tied) => Rung::Aborts(Err(tie(vertex, surfaces))),")
r("            let p = match met {","            if mu(21) && matches!(met, Meeting::Carried(_)) { return Err(refuse(\"m21\")); }\n            let p = match met {")
r("        Meeting::Carried(_) | Meeting::Unplaced => {","        Meeting::Carried(at) if mu(22) => at,\n        Meeting::Carried(_) | Meeting::Unplaced => {")
r("(sin, cos_after), cos_after)","(sin, cos_after), if mu(25) { one } else { cos_after })")
r("                carried.push(at);","                if !mu(27) { carried.push(at); }")
r("        && let Some(zero) = on.at_zero()\n    {\n        return Ok(together(zero));","        && let Some(zero) = on.at_zero()\n        && !mu(9)\n    {\n        return Ok(together(zero));")
# expose rows
t=s
a=t.index("mod tests {"); 
def fn(name):
    i=t.index("fn "+name+"(",a); 
    d=0;j=t.index("{",i)
    k=j
    while True:
        c=t[k]
        if c=='{':d+=1
        if c=='}':
            d-=1
            if d==0:break
        k+=1
    return "    pub fn"+t[i+2:k+1]+"\n"
def blk(start):
    i=t.index(start,a);j=t.index("{",i);d=0;k=j
    while True:
        if t[k]=='{':d+=1
        if t[k]=='}':
            d-=1
            if d==0:break
        k+=1
    return t[i:k+1]+"\n"
names=["an_unresolved_pair_answers_the_corner_it_carries","a_smooth_joints_corner_does_not_hang_on_a_rounding","a_smooth_joint_whose_sides_part_carries_no_corner","a_followed_corner_keeps_the_sense_its_curves_cross_in","a_shallow_cut_is_not_carried_at_its_old_azimuth","a_plane_that_all_but_touches_a_wall_keeps_its_corner","the_corner_pairs_climb_the_ladder","a_cap_pairs_refusal_is_read_at_both_bounds","a_corner_arm_between_two_bounds_straddles_where_they_disagree"]
i=t.index("mod tests {"); hdr=t[i+11:t.index("#[test]",i)]
hdr=hdr[:hdr.rindex("///")] if False else hdr
open('/root/.local/share/cad-work/review-12174-scratch/hdr.txt','w').write(hdr)
extra=blk("struct Drawn {")+blk("impl Drawn {")+"const CIRCLE: Profile<f64> = Profile::Circle { rho_c: 10.0, h_c: 0.0, r: 1.0 };\n"
fns=[fn("station").replace("pub fn","fn"),fn("pairs"),fn("between"),fn("beside_a_plane")]+[fn(x) for x in names]
mod='''
fn mu(k: u32) -> bool {
    static M: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
    *M.get_or_init(|| std::env::var("MUT").ok().and_then(|x| x.parse().ok()).unwrap_or(0)) == k
}
#[cfg(feature = "test-support")]
#[allow(warnings)]
pub mod review_rows {
    use super::*;
    use geom_core::Tol;

'''+extra+"".join(fns)+'''
    pub const ROWS: &[(&str, fn())] = &['''+",".join('("%s",%s)'%(x,x) for x in names)+'''];
    /// meet, from outside: a curve as (circle?, a, b, c) = line n,c or circle centre,r.
    pub fn meet_at(p: [(bool, f64, f64, f64); 2], old: (f64, f64), arm: f64, band: Band) -> String {
        let f = |x: (bool, f64, f64, f64)| if x.0 { Profile::Circle { rho_c: x.1, h_c: x.2, r: x.3 } } else { Profile::Line { n: (x.1, x.2), c: x.3 } };
        format!("{:?}", meet((&f(p[0]), &f(p[1])), old, &[between(arm, arm)], band))
    }
    pub fn pairs_at(p: &[(bool, f64, f64, f64)], old: (f64, f64), arm: f64, band: Band) -> String {
        let f = |x: &(bool, f64, f64, f64)| if x.0 { Profile::Circle { rho_c: x.1, h_c: x.2, r: x.3 } } else { Profile::Line { n: (x.1, x.2), c: x.3 } };
        let v: Vec<_> = p.iter().map(f).collect();
        format!("{:?}", solve_pairs(&v, &[between(arm, arm)], old, (VertexKey::default(), v.len()), band))
    }
}
'''
s=s+mod
open(p,'w').write(s)
