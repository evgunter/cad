import sys
p='crates/topo/src/injective.rs'
s=open(p).read()
def rep(a,b):
    global s
    assert s.count(a)==1,(a,s.count(a)); s=s.replace(a,b)
B6="geom_core::Band::linear_at(geom_core::Tol::witness(), 1e-6).expect(\"band\")"
m=sys.argv[1]
if m=='chord': rep("    if let Some(s) = p.zero.leaving() {","    if let Some(s) = p.zero.leaving() && false {")
elif m=='negheading': rep("        return unit(vmid(p.across(s)));","        return unit(-vmid(p.across(s)));")
elif m=='aminusb': rep("    let m = if apart.norm() >= sum.norm() {","    let m = if true {")
elif m=='always': rep("graph_advances(advance * at(away * onward)).then(","true.then(")
elif m=='alwaysown': rep("    if !graph_advances(advance) {\n        return None;","    if false {\n        return None;")
elif m=='nodir': rep("graph_advances(advance * at(away * onward)).then(","{ let _ = (away, onward); graph_advances(advance) }.then(")
elif m=='runlength': rep("graph_advances(advance * at(away * onward)).then(",
    f"(interval_sign_as(advance * at(away * onward * (reached.1 - reached.0)), SELF_INTERSECTION_GRAPH, {B6}) == Some(Sign::Positive)).then(")
elif m=='ownlength': rep("    if !graph_advances(advance) {",
    f"    if interval_sign_as(advance * at(piece.1 - piece.0), SELF_INTERSECTION_GRAPH, {B6}) != Some(Sign::Positive) {{")
elif m=='ownlength9': rep("    if !graph_advances(advance) {",
    f"    if interval_sign_as(advance * at(piece.1 - piece.0), SELF_INTERSECTION_GRAPH, {B6.replace('1e-6','1e-9')}) != Some(Sign::Positive) {{")
elif m=='acrossflip': rep("        f * at(s.into())\n","        f\n")
else: raise SystemExit('?')
open(p,'w').write(s)
