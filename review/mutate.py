import re,os
R=os.path.expanduser('~/.local/share/cad-work/mut/')
G='crates/geom/src/surfaces/screw_fit.rs'; ME='crates/geom/src/surfaces/screw_fit/measure.rs'; CO='crates/geom/src/surfaces/screw_fit/contact.rs'; SP='crates/geom/src/surfaces/screw_fit/span.rs'
SW='crates/sweep/src/screw.rs'; SC='crates/geom-brep/src/screw_contact.rs'
M='crate::surfaces::screw_fit::mutant'; X='geom::surfaces::screw_fit::mutant'
def r(f,a,b):
    s=open(R+f).read(); assert s.count(a)==1,(f,a,s.count(a)); open(R+f,'w').write(s.replace(a,b))
r(G,"/// A certificate that was derived, handed","""/// Reviewer.
pub fn mutant(n: u32) -> bool {
    static N: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
    *N.get_or_init(|| std::env::var("MUTANT").ok().and_then(|x| x.parse().ok()).unwrap_or(0)) == n
}

/// A certificate that was derived, handed""")
r(G,"let hull_sup = up(up(section_sup, turn_sup), net_sup);",f"""let section_sup = if {M}(1) {{ 0.0 }} else {{ section_sup }};
    let turn_sup = if {M}(2) {{ 0.0 }} else if {M}(6) {{ turn_sup / 2.0 }} else {{ turn_sup }};
    let net_sup = if {M}(3) {{ 0.0 }} else {{ net_sup }};
    let hull_sup = up(up(section_sup, turn_sup), net_sup);""")
r(G,"for (j, e) in turn.iter().enumerate() {\n            let z",f"for (j, e) in turn.iter().enumerate() {{\n            if {M}(4) && j > 5 {{ break; }}\n            let z")
s=open(R+G).read(); i=s.index("fn strays(fit"); j=s.index("{\n",i)+2
s=s[:j]+f"    let rest = if {M}(5) {{ zero() }} else {{ rest }};\n"+s[j:]
open(R+G,'w').write(s)
r(G,"for (at, beside, end) in [(0, 1, ends[0]), (last, last - 1, ends[1])] {",f"for (at, beside, end) in [(0, 1, ends[0]), (last, last - 1, ends[1])] {{\n            if {M}(22) {{ self.poles[at] = end; continue; }}")
r(G,"    poles[1] = add(ends[0][0], scale(ends[0][1], step));",f"    if {M}(23) {{ poles[last] = ends[1][0]; return Ok(poles); }}\n    poles[1] = add(ends[0][0], scale(ends[0][1], step));")
r(ME,"        certified_hi(skew)\n",f"        if {M}(7) {{ return 0.0; }}\n        certified_hi(skew)\n")
r(ME,"        let by = point(self.net_sup) * Interval::integer(2 * DEGREE);",f"        if {M}(8) {{ return (0.0, 0.0); }}\n        let by = point(self.net_sup) * Interval::integer(2 * DEGREE);")
r(ME,"        // Back to the world.",f"        let (area_off, flux_off) = if {M}(11) {{ (0.0, 0.0) }} else {{ (area_off, flux_off) }};\n        // Back to the world.")
r(ME,"let flux = climb * (n.0 * m.1 - mul(conj(o), mul(q_run, l)).1) + mul(conj(m), k_sum).1;",f"let k_term = mul(conj(m), k_sum).1;\n        let k_term = if {M}(12) {{ -k_term }} else {{ k_term }};\n        let o_term = mul(conj(o), mul(q_run, l)).1;\n        let o_term = if {M}(13) {{ -o_term }} else {{ o_term }};\n        let flux = climb * (n.0 * m.1 - o_term) + k_term;")
r(ME,"let fine = step * g(mid) + step.powi(3) / point(24.0) * bend;",f"let bend = if {M}(14) {{ Interval::zero() }} else {{ bend }};\n        let fine = step * g(mid) + step.powi(3) / point(24.0) * bend;")
r(SP,"read.filter(|r|",f"""let read = read.map(|mut r| {{
                if {M}(9) {{ r.sup = (r.sup.0 / 2.0, r.sup.1 / 2.0); }}
                if {M}(10) {{ r.inf = (r.inf.0 * 2.0, r.inf.1 * 2.0); r.area_inf *= 2.0; }}
                r
            }});
            read.filter(|r|""")
r(SP,"let pad = Interval::from_bounds(-off, off);",f"let off = if {M}(20) {{ 0.0 }} else {{ off }};\n        let pad = Interval::from_bounds(-off, off);")
r(CO,"        let turned = n.cross(m).dot(s);",f"        let turned = n.cross(m).dot(s);\n        let turned = if {M}(17) {{ -turned }} else {{ turned }};")
r(CO,"        certified_hi(sine)\n",f"        if {M}(15) {{ return 0.0; }}\n        if {M}(16) {{ return 1.0; }}\n        certified_hi(sine)\n")
r(CO,"out.map(|(lo, hi)| Interval::from_bounds(lo, hi))",f"out.map(|(lo, hi)| if {M}(18) {{ Interval::from_bounds(-hi, -lo) }} else {{ Interval::from_bounds(lo, hi) }})")
r(CO,"        let side = Interval::from_bounds(-across, across);",f"        let across = if {M}(19) {{ 0.0 }} else {{ across }};\n        let side = Interval::from_bounds(-across, across);")
r(CO,"        self.spans == other.spans && self.of",f"        if {M}(21) {{ return true; }}\n        self.spans == other.spans && self.of")
r(SW,"    let n = base.len();\n    for turns",f"    let n = base.len();\n    let copies = if {X}(25) {{ 0 }} else if {X}(26) {{ copies.min(1) }} else {{ copies }};\n    for turns")
r(SW,"                if turns == 0 && j <= i {",f"                if turns == 0 && (j <= i || {X}(27)) {{")
r(SW,"let beside = runs_on && far == i + 1;",f"let beside = !{X}(30) && (runs_on && far == i + 1 || {X}(31));")
r(SW,"                    runs_on && end(i, on_x) == end(far, on_y)",f"                    !{X}(29) && ({X}(28) || runs_on && end(i, on_x) == end(far, on_y))")
r(SW,"    if copies > MOST_COPIES {",f"    if copies > MOST_COPIES && !{X}(33) {{")
r(SW,"    )? != Sign::Positive\n    {\n        return Err(ScrewSweepError::MeetsAxis);",f"    )? != Sign::Positive && !{X}(34)\n    {{\n        return Err(ScrewSweepError::MeetsAxis);")
r(SW,"take(frame.axial(arc.centre), arc.radius)?;",f"if !{X}(35) {{ take(frame.axial(arc.centre), arc.radius)?; }}")
r(SW,"Margin::norm2(off), band)? != Sign::Zero {",f"Margin::norm2(off), band)? != Sign::Zero && !{X}(32) {{")
r(SW,"None => (up, right_handed != left),",f"None => (up, (right_handed != left) != {X}(36)),")
r(SC,"        Ok((a, b)) if a == b =>",f"        Ok((a, _)) if {X}(39) => if a == Sign::Positive {{ NonzeroSign::Positive }} else {{ NonzeroSign::Negative }},\n        Ok((a, b)) if a == b =>")
r('crates/topo/src/side_reader.rs',"let normal =\n                geom_brep::OutwardNormal::from_chart(jet.du.cross(jet.dv).normalize(), f.sense());",f"let area = jet.du.cross(jet.dv);\n            let normal =\n                geom_brep::OutwardNormal::from_chart(if {X}(40) {{ area }} else {{ area.normalize() }}, f.sense());")
r('crates/topo/src/transform.rs',"climb: handed(swept.screw.climb),",f"climb: if {X}(43) {{ swept.screw.climb }} else {{ handed(swept.screw.climb) }},")
r('crates/geom/src/surfaces/screw.rs',"    if surface.screw().is_some() {\n        GENERAL",f"    if surface.screw().is_some() && !{M}(37) {{\n        GENERAL")
