import sys
name=sys.argv[1]
C='crates/topo/src/clearance.rs'; I='crates/topo/src/injective.rs'
def sub(p,a,b,n=1):
    s=open(p).read()
    assert s.count(a)==n, (name,p,s.count(a))
    open(p,'w').write(s.replace(a,b))
if name in ("M2","M2b"):  # the grown pieces keep the cell's own ball and Local; near is every shared feature
    sub(I,"""        let near = Near::of(shared, &lx, &ly);
        if near.is_empty() {
            return None;
        }
        let (hx, hy) = (x.grown((ux, vx), &lx, bx), y.grown((uy, vy), &ly, by));""",
"""        let _ = (&lx, &ly, bx, by);
        let near = shared.as_near();
        let (hx, hy) = (x.grown((ux, vx), x.local, x.ball), y.grown((uy, vy), y.local, y.ball));""")
elif name=='M4':  # the grown rectangle is the edge's box alone
    sub(I,"    let (mut u, mut v) = (p.u, p.v);\n    for t in [*t0, *t1] {",
          "    let (mut u, mut v) = ((f64::INFINITY, f64::NEG_INFINITY), (f64::INFINITY, f64::NEG_INFINITY));\n    for t in [*t0, *t1] {")
elif name=='M5':  # the strip takes the grown pair's answer whatever it is
    sub(I,"""            certified @ Outcome::Certified { .. } => Some(certified),
            _ => None,""","""            any => Some(any),""")
elif name=='M6':  # vertex-only pairs routed too
    sub(C,"} else if !same && sh.shares_edge() {","} else if !same {")
elif name=='M7a': # as_near drops the shared vertices
    sub(I,"""        Near {
            edges: self.edges.clone(),
            vertices: self.vertices.clone(),
        }""","""        Near {
            edges: self.edges.clone(),
            vertices: Vec::new(),
        }""")
elif name=='M7b': # as_near drops the shared edges
    sub(I,"""        Near {
            edges: self.edges.clone(),
            vertices: self.vertices.clone(),
        }""","""        Near {
            edges: Vec::new(),
            vertices: self.vertices.clone(),
        }""")
elif name=='M8':  # only the first piece is grown
    sub(I,"        let (hx, hy) = (x.grown((ux, vx), &lx, bx), y.grown((uy, vy), &ly, by));",
          "        let _ = (uy, vy, by);\n        let near = shared.as_near();\n        let (hx, hy) = (x.grown((ux, vx), &lx, bx), y.grown((y.u, y.v), y.local, y.ball));")
elif name=='M9':  # a routed pair the strip does not certify goes back to distance
    sub(C,"""                } else if !same && sh.shares_edge() {
                    routed = true;
                    Some((sh.as_near(), la, lb))""","""                } else if !same && sh.shares_edge() {
                    let certified = {
                        let (px, py) = (piece_of(x, pair.a, &la), piece_of(y, pair.b, &lb));
                        injective::strip(&px, &py, sh, band, (&x.poses, &y.poses)).is_some()
                    };
                    if certified {
                        routed = true;
                        Some((sh.as_near(), la, lb))
                    } else {
                        None
                    }""")
else: raise SystemExit('unknown '+name)
