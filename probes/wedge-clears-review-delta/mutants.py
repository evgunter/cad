import sys
name=sys.argv[1]
C='crates/topo/src/clearance.rs'; I='crates/topo/src/injective.rs'
def sub(p,a,b,n=1):
    s=open(p).read()
    assert s.count(a)==n, (name,p,s.count(a))
    open(p,'w').write(s.replace(a,b))
ASK="""                        injective::strip(&px, &py, sh, band, faces).unwrap_or_else(|| {
                            injective::certify_pair_in(&px, &py, near, band, faces)
                        })"""
if name=='R1':   # a routed pair certified unasked
    sub(C,ASK,"""                        {
                            let _ = (&px, &py, sh, faces);
                            Outcome::Certified { corner: false }
                        }""")
elif name=='R3': # the routing off (the base's behaviour)
    sub(C,"} else if !same && sh.shares_edge() {","} else if false && !same && sh.shares_edge() {")
elif name=='STRIPOFF': # the strip never answers
    sub(C,ASK,"""                        {
                            let _ = sh;
                            injective::certify_pair_in(&px, &py, near, band, faces)
                        }""")
elif name=='R4': # the grown rectangle is the edge's box alone
    sub(I,"    let (mut u, mut v) = (p.u, p.v);\n    for t in [*t0, *t1] {",
          "    let (mut u, mut v) = ((f64::INFINITY, f64::NEG_INFINITY), (f64::INFINITY, f64::NEG_INFINITY));\n    for t in [*t0, *t1] {")
elif name=='S5': # the strip takes any answer
    sub(I,"""            certified @ Outcome::Certified { .. } => Some(certified),
            _ => None,""","""            any => Some(any),""")
elif name=='M9': # a routed pair the strip does not certify goes back to distance
    sub(C,"""                } else if !same && sh.shares_edge() {
                    Some((sh.as_near(), la, lb, true))""","""                } else if !same && sh.shares_edge() {
                    let certified = {
                        let (px, py) = (piece_of(x, pair.a, &la), piece_of(y, pair.b, &lb));
                        injective::strip(&px, &py, sh, band, (&x.poses, &y.poses)).is_some()
                    };
                    if certified {
                        Some((sh.as_near(), la, lb, true))
                    } else {
                        None
                    }""")
elif name=='VPLUS': # as_near names the shared vertices too (the first head)
    sub(I,"""            edges: self.edges.clone(),
            vertices: Vec::new(),""","""            edges: self.edges.clone(),
            vertices: self.vertices.clone(),""")
elif name=='A1': # the grown rectangle holds the cell and the edge's first end only
    sub(I,"    for t in [*t0, *t1] {","    let _ = t1;\n    for t in [*t0] {")
elif name=='A2': # the strip reads a grown pair's split as certified
    sub(I,"""            certified @ Outcome::Certified { .. } => Some(certified),
            _ => None,""","""            certified @ Outcome::Certified { .. } => Some(certified),
            Outcome::Split { .. } => Some(Outcome::Certified { corner: false }),
            _ => None,""")
elif name=='A3': # a routed pair neither of whose cells holds any boundary is certified unasked
    sub(C,ASK,"""                        if injective::holds_no_boundary(la) && injective::holds_no_boundary(lb) {
                            let _ = sh;
                            Outcome::Certified { corner: false }
                        } else {
                            injective::strip(&px, &py, sh, band, faces).unwrap_or_else(|| {
                                injective::certify_pair_in(&px, &py, near, band, faces)
                            })
                        }""")
    sub(I,"impl Local {","/// Mutant A3's reading.\npub(crate) fn holds_no_boundary(l: &Local) -> bool {\n    l.edges.is_empty() && l.vertices.is_empty()\n}\n\nimpl Local {")
else: raise SystemExit('unknown '+name)
