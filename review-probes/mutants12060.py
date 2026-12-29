import re
f='crates/topo/src/replace_face.rs'; s=open(f).read()
def r(a,b,n=1):
    global s
    assert s.count(a)>=1,(a[:60],s.count(a)); 
    if n==1: assert s.count(a)==1,(a[:60],s.count(a))
    s=s.replace(a,b)
s=s.replace("type Reanchored<T> = (EdgeKey","/// Review mutants.\npub(crate) fn m12060(name: &str) -> bool { std::env::var(\"MUT12060\").is_ok_and(|v| v == name) }\ntype Reanchored<T> = (EdgeKey",1)
r("""            if is_start {
                t0 = t_new;""","""            let t_new = if let (Some(turn), Curve3::Periodic(_)) = (carrier.period(), carrier.curve()) {
                let len = turn.length();
                let mut t = t_new;
                if m12060("turn_canonical") { while (t - len).middle().is_some_and(|x| x >= 0.0) { t = t - len; } while t.middle().is_some_and(|x| x < 0.0) { t = t + len; } }
                if m12060("turn_plus_end") && !is_start { t = t + len; }
                if m12060("turn_plus_both") { t = t + len; }
                if m12060("turn_near_mid") { t = turn.near(t, geom::mid_param(span.0, span.1)); }
                t
            } else { t_new };
            if is_start {
                t0 = t_new;""")
r("if !is_ahead(&carrier, (t0, t1), band)? {","if !m12060(\"noguard\") && !m12060(\"noguard1\") && !is_ahead(&carrier, (t0, t1), band)? {")
r("            corners_in_order(body, edge, (&carrier, (t0, t1)), at, band)?;\n        }\n        // The sketch","            if !m12060(\"noguard\") && !m12060(\"noguard2\") { corners_in_order(body, edge, (&carrier, (t0, t1)), at, band)?; }\n        }\n        // The sketch")
r("""        let spec = EdgeCurveSpec {
            description,
            carrier,
            param_start: t0,""","""        let carrier = if m12060("store_view") { geom_brep::StatedCurve::new(crate::offset_restate::as_read(edge, &carrier, (t0, t1))?.into_owned()) } else if m12060("store_copy") { geom_brep::StatedCurve::new(carrier.curve().clone()) } else { carrier };
        let spec = EdgeCurveSpec {
            description,
            carrier,
            param_start: t0,""")
r("""        if carrier.period().is_some()
            && made == Made::Kept""","""        if carrier.period().is_some() && !m12060("no_noroot")
            && made == Made::Kept""")
r("""                                (seed, leaves(is_start)),
                                (&chart""","""                                (if m12060("start_mid") { geom::mid_param(inc.span.0, inc.span.1) } else if m12060("start_other") { if is_start { inc.span.1 } else { inc.span.0 } } else { seed }, leaves(is_start)),
                                (&chart""")
open(f,'w').write(s)
f='crates/topo/src/offset_derive.rs'; s=open(f).read()
r("""    Ok(Ok(Travel {
        from,
        way,
        old,""","""    let way = if matches!(carrier, Curve3::Periodic(_)) && crate::replace_face::m12060("way") { if way == ParamSide::Above { ParamSide::Below } else { ParamSide::Above } } else { way };
    Ok(Ok(Travel {
        from,
        way,
        old,""")
open(f,'w').write(s)
