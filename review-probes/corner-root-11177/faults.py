import re
b='/root/wt-mut/crates/topo/src/'
p=b+'offset_derive.rs'; s=open(p).read()
def rep(s,a,c):
    assert s.count(a)==1,(s.count(a),a); return s.replace(a,c)
s=rep(s,"/// **Which of a plane's roots along a spline carrier is the corner's.**","""/// Planted fault `n`, by the environment.
pub(crate) fn fault(n: u32) -> bool {
    static F: std::sync::OnceLock<Option<u32>> = std::sync::OnceLock::new();
    *F.get_or_init(|| std::env::var("FAULT").ok().and_then(|v| v.parse().ok())) == Some(n)
}
pub(crate) fn logging() -> bool {
    static F: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *F.get_or_init(|| std::env::var("PLOG").is_ok())
}

/// Probe door: the corner travelled to, as `travelled` reads it.
#[doc(hidden)]
pub fn probe_travel(
    old: &Surface<f64>,
    new: &Surface<f64>,
    net: &std::sync::Arc<NurbsCurve3<f64>>,
    from: f64,
    span: (f64, f64),
    is_start: bool,
    band: Band,
) -> String {
    let carrier = Curve3::Nurbs(std::sync::Arc::clone(net));
    let way = travel((old, new), &carrier, from, span, band);
    let Ok(Ok(way)) = way else { return format!("way {way:?}") };
    let got = plane_spline_root(
        new,
        net,
        Sought::Along(Travel { from, way, old, outward: is_start == (way == geom::ParamSide::Below) }),
        band,
    );
    match got {
        Ok(Ok(SplineRoot::At(st))) => format!("way {way:?} At {}", st.into_parts().0),
        Ok(Ok(SplineRoot::Short { end, near_gap, near })) => format!("way {way:?} Short end {end} gap {near_gap} near {near}"),
        other => format!("way {way:?} {other:?}"),
    }
}

/// **Which of a plane's roots along a spline carrier is the corner's.**""")
s=rep(s,"""    Ok(match leads {
        [true, false]""","""    if fault(1) {
        leads.swap(0, 1);
    }
    Ok(match leads {
        [true, false]""")
s=rep(s,"let comes_back = |v: f64| rate(v, travel.way) * out < 0.0;","let comes_back = |v: f64| !fault(2) && rate(v, travel.way) * out < 0.0;")
s=rep(s,"    match unread {\n        None => Ok(Ok(())),","    match unread.filter(|_| !fault(13)) {\n        None => Ok(Ok(())),")
s=rep(s,"        walk.is_some_and(|(_, (lo, hi))| w.window.1","        !fault(7) && walk.is_some_and(|(_, (lo, hi))| w.window.1")
s=rep(s,"""        Sought::Near(_) => true,
        Sought::Along(travel) => match travel.way {
            geom::ParamSide::Below => v <""","""        Sought::Near(_) => true,
        Sought::Along(_) if fault(8) => true,
        Sought::Along(travel) => match travel.way {
            geom::ParamSide::Below => v <""")
s=rep(s,"            Sign::Zero => return Ok(Err(CornerVerdict::Graze { sine })),\n        };\n    }\n    if fault(1)","            Sign::Zero if fault(12) => true,\n            Sign::Zero => return Ok(Err(CornerVerdict::Graze { sine })),\n        };\n    }\n    if fault(1)")
open(p,'w').write(s)
p=b+'lib.rs'; s=open(p).read()
s=s.replace("    plane_wall_level_row, root_along,","    plane_wall_level_row, probe_travel, root_along,"); assert "probe_travel" in s
open(p,'w').write(s)
p=b+'replace_face.rs'; s=open(p).read()
s=rep(s,"""                let at = crate::offset_derive::passes_nearest(carrier, over, p, band).0;
                carrier""","""                if crate::offset_derive::fault(3) { return end; }
                let at = crate::offset_derive::passes_nearest(carrier, over, p, band).0;
                carrier""")
s=rep(s,"(Some(chart), _) if !inc.boundary => Some(","(Some(chart), _) if !inc.boundary && !crate::offset_derive::fault(4) => Some(")
s=rep(s,"""                            None if is_spline && inc.boundary => {""","""                            None if is_spline && inc.boundary && !crate::offset_derive::fault(5) => {""")
s=rep(s,"""                            crate::offset_derive::passes_nearest(&inc.carrier, inc.span, at, band).0
                        };""","""                            let (t, g) = crate::offset_derive::passes_nearest(&inc.carrier, inc.span, at, band);
                            if crate::offset_derive::logging() { eprintln!("NEARGAP landed {} gap {:?}", landed.is_some(), g); }
                            t
                        };""")
s=rep(s,"""                        if !inc.boundary {
                            landed.get_or_insert(at);""","""                        if crate::offset_derive::logging() { eprintln!("CORNER {vertex:?} edge {edge:?} boundary {} at {at:?}", inc.boundary); }
                        if !inc.boundary && !crate::offset_derive::fault(6) {
                            landed.get_or_insert(at);""")
s=rep(s,"outward: is_start == (way == geom::ParamSide::Below),","outward: (is_start == (way == geom::ParamSide::Below)) != crate::offset_derive::fault(9),")
s=rep(s,"(Some(chart), Some(Ok(at))) if landed.is_none() => {","(Some(chart), Some(Ok(at))) if landed.is_none() && !crate::offset_derive::fault(10) => {")
s=rep(s,"        Sought::Along(travel) => match travel.way {\n            geom::ParamSide::Above => (at,","        Sought::Along(_) if crate::offset_derive::fault(11) => {\n            let lo = at - turn.half();\n            (lo, lo + turn.length())\n        }\n        Sought::Along(travel) => match travel.way {\n            geom::ParamSide::Above => (at,")
open(p,'w').write(s)
