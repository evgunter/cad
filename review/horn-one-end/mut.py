import sys
path,m=sys.argv[1],sys.argv[2]
s=open(path).read()
def rep(a,b,n=1):
    global s
    assert s.count(a)==n,(m,s.count(a))
    s=s.replace(a,b)
if m=="M1":  # tie branch at V off
    rep("    match horn(o, &h, c.vertex, vx) {","    match horn(o, &h, c.vertex, vx).filter(|_| false) {")
elif m=="M4":  # tie direction unread in lens_parts
    rep("""            definite_as(
                SELF_INTERSECTION_DEPARTURE_SIDE,
                Margin::sign_of(end.past.dot(n) * face),
                Band::enclosure_sign(),
            ) == Some(Sign::Positive)
                && lens_bends""","""            lens_bends""")
elif m=="M9":  # one-ended run: a piece outside the run meeting r is let through
    rep("if runs > 1 || (runs == 0 && meets(k, t)) {","if runs > 1 || (ends.len() != 1 && runs == 0 && meets(k, t)) {")
elif m=="M10":  # tied() matches any tie at the vertex
    rep("ties.iter().any(|t| t.edges == [e, o] || t.edges == [o, e])","{ let _ = (e, o); !ties.is_empty() }")
elif m=="M13":  # slope guard in lens_bends off
    rep("    !off && definite_as(","    definite_as(")
open(path,"w").write(s)
s=open(path).read()
if m=="M12":
    rep("        match horn(rim, &path, f.vertex, 1.0 - vx) {","        match horn(rim, &path, f.vertex, 1.0 - vx).filter(|_| false) {")
elif m=="M3":
    rep("ties.iter().any(|t| t.edges == [e, o] || t.edges == [o, e])","ties.iter().any(|t| t.edges == [e, o])")
open(path,"w").write(s)
