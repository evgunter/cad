f='crates/topo/src/injective.rs'
s=open(f).read()
def r(a,b,n=1):
    global s
    assert s.count(a)==n,(s.count(a),a)
    s=s.replace(a,b)
i=s.index("/// Whether the first-order arms left a pair open")
s=s[:i]+'''pub(crate) fn r10600(k: u32) -> bool {
    static M: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
    *M.get_or_init(|| std::env::var("R10600_MUT").ok().and_then(|x| x.parse().ok()).unwrap_or(0)) == k
}

'''+s[i:]
r("    if two && unparted(&got) {\n        match (bowed","    if two && unparted(&got) && !r10600(1) {\n        match (bowed")
r("let read = |ways, width| bows_off(psi, sep, face, across, ways, width, band);","let read = |ways, width| !(r10600(23) && ways == Ways::Both) && !(r10600(24) && ways != Ways::Both) && bows_off(psi, sep, face, across, ways, width, band);")
r("(turns && b.closes)\n            .then","(turns && (b.closes || r10600(18)))\n            .then")
r("            .take_while(|&k| k <= last)\n            .map(|k| {\n                (\n                    certified_lo","            .take_while(|&k| k <= last)\n            .filter(|&k| !r10600(15) || k == first.max(0.0).min(last))\n            .map(|k| {\n                (\n                    certified_lo")
r("if read(Ways::Down, (lo, part.1)) || read(Ways::Up, (part.0, hi)) {","if read(Ways::Down, (if r10600(17) { part.0 } else { lo }, part.1)) || read(Ways::Up, (part.0, if r10600(17) { part.1 } else { hi })) {")
r("        if !(near.0 || near.1) || part.0 == part.1 {","        if r10600(21) || !(near.0 || near.1) || part.0 == part.1 {")
a=s.index("fn bows_off(\n"); b=s.index("/// `(ψ∘Φ)′` and `(ψ∘Φ)″` along `across`")
h,t,z=s[:a],s[a:b],s[b:]
s=t
r("if !(lo <= cell.0 && cell.1 <= hi) {","if !(lo <= cell.0 && cell.1 <= hi) && !r10600(13) {")
r("    let run = match nappe {\n        Some((true, _))","    let run = match nappe {\n        _ if r10600(10) => run,\n        Some((true, _))")
r("        .any(|v| !sep.boundary.vertices.contains_key(v))","        .any(|v| !sep.boundary.vertices.contains_key(v) && !r10600(9))")
r("if nappe.is_some() && psi.linear()","if (nappe.is_some() || (r10600(11) && matches!(face.surface, Surface::Cone { .. }))) && psi.linear()")
r("if !(leaving.is_certified() && Real::is_bounded(leaving)) {","if r10600(19) { return true; }\n            if !(leaving.is_certified() && Real::is_bounded(leaving)) {")
r("if !off.is_some_and(|off| is_zero(at(certified_hi(off)) + deep, band)) {","let off = if r10600(6) { Some(at(0.0)) } else { off };\n                if !r10600(7) && !off.is_some_and(|off| is_zero(at(certified_hi(off)) + deep, band)) {")
r("        if e.arc.is_none() {\n            return false;","        if e.arc.is_none() {\n            if r10600(12) { continue; }\n            return false;")
r("if matches!(named(face, sep, e.key), Named::Tie | Named::Slit) {","if matches!(named(face, sep, e.key), Named::Tie | Named::Slit) && !r10600(8) {")
r("                    on == Some(side)\n","                    on == Some(side) || (r10600(16) && on.is_some())\n")
r("(None, Some(curve), _) if !turns =>","(None, Some(curve), _) if !turns || r10600(14) =>")
r("(None, None, Some([p, q])) if !turns && line_edge(e) => {","(None, None, Some([p, q])) if !turns && line_edge(e) => {\n                    if r10600(25) { panic!(\"r10600 chord arm reached\"); }")
r("            if !read {","            if !read && !r10600(2) {")
r("        None => ways == Ways::Both,\n        Some(_) => false,","        None => ways == Ways::Both || r10600(3) || r10600(4),\n        Some(_) => r10600(4),")
r("held_to_turns(&classes, |_| true, psi, sep, side).is_ok()","(r10600(5) || held_to_turns(&classes, |_| true, psi, sep, side).is_ok())")
r("(decided || !classes.is_empty())","(decided || !classes.is_empty() || r10600(20))")
s=h+s+z
r("    /// How far the tilted cut of [`horned_wall`] leans off the wall.\n","    include!(\"../../../r10600-tests.rs\");\n\n    /// How far the tilted cut of [`horned_wall`] leans off the wall.\n")
open(f,'w').write(s)
