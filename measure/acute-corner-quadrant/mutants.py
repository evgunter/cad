import sys
p=sys.argv[2] if len(sys.argv)>2 else "crates/topo/src/injective.rs"
s=open(p).read()
M={
'unshared': [("            _ => None,\n        };\n        if acute && let Some((e, ev, nv, on)) = shared {",
              "            _ => Some((e1, a, n1, (v1, w1))),\n        };\n        if acute && let Some((e, ev, nv, on)) = shared {")],
'ray': [("        let ray = if acute {\n            let (t1, t2)", "        let ray = if false {\n            let (t1, t2)")],
'oblique': [("            let (x, y) = if acute {", "            let (x, y) = if false {")],
'spike': [("            positive(lean(n, w), SELF_INTERSECTION_CORNER)\n                && positive(lean(e, w), SELF_INTERSECTION_CORNER)",
           "            let _ = n;\n            let (u1, u2) = (unit(n1), unit(n2));\n            let bis = [u1[0] + u2[0], u1[1] + u2[1]];\n            positive(lean(bis, u1) * length(a), SELF_INTERSECTION_CORNER)\n                && positive(lean(bis, u2) * length(bv), SELF_INTERSECTION_CORNER)\n                && positive(lean(e, w), SELF_INTERSECTION_CORNER)")],
'decide': [("        if acute && let Some((e, ev, nv, on)) = shared {", "        if let Some((e, ev, nv, on)) = shared {")],
'sine': [("                    a: ev,\n                    b: nv,\n", "                    a: ev,\n                    b: {\n                        let (t1, t2) = (unit(a), unit(bv));\n                        let r = unit([t1[0] + t2[0], t1[1] + t2[1]]);\n                        let l = length(ev);\n                        [r[0] * l, r[1] * l]\n                    },\n")],
}

M['inflate2']=[("                x: (0.0, x.hi()),\n                y: (0.0, y.hi()),\n                zero: zero(e, on)(x),", "                x: (0.0, 2.0 * x.hi()),\n                y: (0.0, 2.0 * y.hi()),\n                zero: zero(e, on)(x),")]
M['inflate4']=[("                x: (0.0, x.hi()),\n                y: (0.0, y.hi()),\n                zero: zero(e, on)(x),", "                x: (0.0, 4.0 * x.hi()),\n                y: (0.0, 4.0 * y.hi()),\n                zero: zero(e, on)(x),")]
M['undercover']=[("                x: (0.0, x.hi()),\n                y: (0.0, y.hi()),\n                zero: zero(e, on)(x),", "                x: (0.0, x.hi()),\n                y: (0.0, 1e-3 * y.hi()),\n                zero: zero(e, on)(x),")]
M['wrongside']=[("                    a: ev,\n                    b: nv,\n", "                    a: ev,\n                    b: [-nv[0], -nv[1]],\n")]
for a,b in M[sys.argv[1]]:
    assert s.count(a)==1,(sys.argv[1],s.count(a))
    s=s.replace(a,b)
open(p,'w').write(s)
