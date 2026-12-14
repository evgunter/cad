import sys
name=sys.argv[1]
C='crates/topo/src/clearance.rs'; I='crates/topo/src/injective.rs'
def sub(p,a,b,n=1):
    s=open(p).read()
    assert s.count(a)==n, (name,p,s.count(a))
    open(p,'w').write(s.replace(a,b))
XIN="""    if !inside(x_is_b, u, v) {
        return None;
    }
"""
YIN="    inside(!x_is_b, at.0, at.1).then_some(crate::clearance::SideChange {"
SIDE="""            Ok(Sign::Positive) => Some((true, s.lo())),
            Ok(Sign::Negative) => Some((false, s.hi())),
            _ => None,"""
MEET="""    let (s0, s1) = where_it_meets(x, &psi, (p, q), (0.0, 1.0), band)
        .ok()
        .flatten()?;"""
if name=='a':   # sides read without the trim placements
    sub(I,XIN,"    let _ = u;\n"); sub(I,YIN,"    let _ = &inside;\n    Some(crate::clearance::SideChange {"); 
elif name=='b': # one side only past the band
    sub(I,SIDE,"""            Ok(Sign::Positive) => Some((true, s.lo())),
            Ok(Sign::Negative) => Some((false, s.hi())),
            _ if s.hi() < 0.0 => Some((false, s.hi())),
            _ => None,""")
elif name=='c': # a side read inside the band
    sub(I,SIDE,"""            Ok(Sign::Positive) => Some((true, s.lo())),
            Ok(Sign::Negative) => Some((false, s.hi())),
            _ if s.hi() < 0.0 => Some((false, s.hi())),
            _ if s.lo() > 0.0 => Some((true, s.lo())),
            _ => None,""")
elif name=='d': # the crossing point taken as decided: one point, linear
    sub(I,MEET,"""    let _ = where_it_meets(x, &psi, (p, q), (0.0, 1.0), band);
    let (s0, s1) = (dp / (dp - dq), dp / (dp - dq));""")
elif name=='e': # the cells' shared part not excluded: anything not decided Outside
    sub(C,"region.ask(side_b, index, w, Cell::on(w, u, v)) == CellRegion::Inside","region.ask(side_b, index, w, Cell::on(w, u, v)) != CellRegion::Outside")
elif name=='m2': # the path's own cell is not placed inside its face
    sub(I,XIN,"    let _ = u;\n")
elif name=='m3': # where the path meets the carrier is not placed inside the other face
    sub(I,YIN,"    Some(crate::clearance::SideChange {")
elif name=='R3': # the routing off
    sub(C,"                } else if !same\n                    && sh.shares_edge()","                } else if false && !same\n                    && sh.shares_edge()")
elif name=='NOX': # the change of side never read
    sub(C,"if !same && matches!(read, Outcome::Split { .. }) {","if false && !same && matches!(read, Outcome::Split { .. }) {")
elif name=='b2': # one side only past the band: the positive side read inside it
    sub(I,SIDE,"""            Ok(Sign::Positive) => Some((true, s.lo())),
            Ok(Sign::Negative) => Some((false, s.hi())),
            _ if s.lo() > 0.0 => Some((true, s.lo())),
            _ => None,""")
elif name=='y2': # a routed pair is discharged unasked when either cell holds no boundary of its face
    sub(C,"""                        injective::strip(&px, &py, sh, band, faces).unwrap_or_else(|| {
                            injective::certify_pair_in(&px, &py, near, band, faces)
                        })""","""                        if injective::holds_no_boundary(la) || injective::holds_no_boundary(lb) {
                            let _ = sh;
                            Outcome::Certified { corner: false }
                        } else {
                            injective::strip(&px, &py, sh, band, faces).unwrap_or_else(|| {
                                injective::certify_pair_in(&px, &py, near, band, faces)
                            })
                        }""")
    sub(I,"impl Local {","/// Mutant y2's reading.\npub(crate) fn holds_no_boundary(l: &Local) -> bool {\n    l.edges.is_empty() && l.vertices.is_empty()\n}\n\nimpl Local {")
elif name=='BASE': # the routing off and the change of side never read
    sub(C,"                } else if !same\n                    && sh.shares_edge()","                } else if false && !same\n                    && sh.shares_edge()")
    sub(C,"if !same && matches!(read, Outcome::Split { .. }) {","if false && !same && matches!(read, Outcome::Split { .. }) {")
else: raise SystemExit('unknown '+name)
