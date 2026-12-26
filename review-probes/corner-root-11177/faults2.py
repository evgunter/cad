b='@W@/crates/topo/src/'
def rep(s,a,c):
    assert s.count(a)==1,(s.count(a),a); return s.replace(a,c)
p=b+'offset_derive.rs'; s=open(p).read()
s=rep(s,"/// **Which of a plane's roots along a spline carrier is the corner's.**","""/// Planted fault `n`, by the environment.
pub(crate) fn fault(n: u32) -> bool {
    static F: std::sync::OnceLock<Option<u32>> = std::sync::OnceLock::new();
    *F.get_or_init(|| std::env::var("FAULT").ok().and_then(|v| v.parse().ok())) == Some(n)
}
/// Whether the walk prints what it decides.
pub(crate) fn logging() -> bool {
    static F: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *F.get_or_init(|| std::env::var("PLOG").is_ok())
}

/// **Which of a plane's roots along a spline carrier is the corner's.**""")
s=rep(s,"    let way = match leads {\n","    if fault(1) {\n        leads.swap(0, 1);\n    }\n    let way = match leads {\n")
s=rep(s,"        && !travel.outward\n","        && !travel.outward\n        && !fault(2)\n")
s=rep(s,"        walk.is_some_and(|(_, (lo, hi))| w.window.1","        !fault(7) && walk.is_some_and(|(_, (lo, hi))| w.window.1")
s=rep(s,"        Sought::Beside(_) => true,\n","        Sought::Beside(_) => true,\n        Sought::Along(_) if fault(8) => true,\n")
s=rep(s,"            Sign::Zero => return Ok(Err(CornerVerdict::Graze { sine })),\n        };\n    }\n    if fault(1)","            Sign::Zero if fault(12) => true,\n            Sign::Zero => return Ok(Err(CornerVerdict::Graze { sine })),\n        };\n    }\n    if fault(1)")
s=rep(s,"        let most = past(0.0, cover.support_from(old.origin(), away));","        let most = if fault(11) { [piece.0, piece.1].map(depth).into_iter().fold(0.0, past) } else { past(0.0, cover.support_from(old.origin(), away)) };")
open(p,'w').write(s)
p=b+'replace_face.rs'; s=open(p).read()
F='crate::offset_derive::fault'
s=rep(s,"    if edges == 0 {\n        return Ok(None);","""    if %s(3) { outward = true; }
    if %s(4) { outward = false; }
    if edges == 0 || %s(16) {
        return Ok(None);"""%(F,F,F))
s=rep(s,"            outward |= matches!(way, Ok(Ok(travel)) if travel.outward);","""            let this = matches!(way, Ok(Ok(travel)) if travel.outward);
            if crate::offset_derive::logging() { eprintln!("WAY plan {:?} outward {this} read {}", plan.edge, matches!(way, Ok(Ok(_)))); }
            if %s(14) { outward = (edges == 1 || outward) && this; } else { outward |= this; }"""%F)
s=rep(s,"""    let (from, off) = passes_nearest(&path, span, corner, band);
    if gaps_apart""","""    let (from, off) = passes_nearest(&path, span, corner, band);
    if crate::offset_derive::logging() { eprintln!("PATH edges {edges} outward {outward} start gap {off:?} shift {:?} on {:?} from {from:?}", line.shift.norm(), span); }
    if !%s(5) && gaps_apart"""%F)
s=rep(s,"""    let place = (group[0], inc.edge, Made::Derived, a.d);
    let rooted = rooting.travelled(
        (&path, span),
        (from, |_| outward),
        (&line.old, &line.new),
        place,
    );""","""    let place = (group[0], inc.edge, Made::Derived, a.d);
    let rooted = if %s(10) { rooting.of(&path, &line.new, Sought::Beside(from), place) } else { rooting.travelled(
        (&path, span),
        (from, |_| outward),
        (&line.old, &line.new),
        place,
    ) };
    if crate::offset_derive::logging() { eprintln!("PATHROOT {:?}", rooted.as_ref().map(|r| r.as_ref().map(|x| path.eval(x.0)))); }"""%F)
s=rep(s,"                                    landed = Some(point.0);","                                    if !%s(15) { landed = Some(point.0); }"%F)
s=rep(s,"                                let at = landed.map_or(seed, |at| {","                                let at = landed.filter(|_| !%s(9)).map_or(seed, |at| {"%F)
s=rep(s,"                if let Ok(Some((_, gap))) = gaps_apart(&off, tol, band) {\n                    return Err(ReplaceFaceError::VertexD","                if crate::offset_derive::logging() { eprintln!(\"OFF {off:?}\"); }\n                if !%s(6) && let Ok(Some((_, gap))) = gaps_apart(&off, tol, band) {\n                    return Err(ReplaceFaceError::VertexD"%F)
s=rep(s,"        let at = crate::offset_derive::passes_nearest(carrier, over, p, band).0;","        if %s(13) { return end; }\n        let at = crate::offset_derive::passes_nearest(carrier, over, p, band).0;"%F)
s=rep(s,"                                (seed, leaves(is_start)),","                                (seed, leaves(is_start != %s(17))),"%F)
s=rep(s,"        (&seed, (-half, half)),","        (&seed, (if %s(18) { half - half } else { -half }, half)),"%F)
open(p,'w').write(s)
