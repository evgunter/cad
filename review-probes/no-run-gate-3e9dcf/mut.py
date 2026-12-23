import re,sys
root=sys.argv[1]
I=root+'/crates/topo/src/injective.rs'; P=root+'/crates/topo/src/clearance/part_distance.rs'; L=root+'/crates/topo/src/lib.rs'; C=root+'/crates/topo/src/clearance.rs'
def sub(f,pairs):
    s=open(f).read()
    for a,b in pairs:
        assert s.count(a)==1,(f,s.count(a),a[:90])
        s=s.replace(a,b)
    open(f,'w').write(s)
M='crate::rmut'
sub(L,[('pub mod attach;','''#[doc(hidden)]
#[allow(missing_docs, clippy::unwrap_used)]
pub fn rmut(n: &str) -> bool {
    static M: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    M.get_or_init(|| std::env::var("REVIEW_MUT").unwrap_or_default()) == n
}
pub mod attach;''')])
sub(P,[('''    let shared = sh.cell(x.boundary).unwrap_or(SharedCell::Face(x.face));
    let (kx, ky)''','''    if crate::rmut("asks_off") {
        return None;
    }
    let shared = sh.cell(x.boundary).unwrap_or(SharedCell::Face(x.face));
    let (kx, ky)'''),
('        if parts.is_empty() {\n','        if parts.is_empty() && crate::rmut("whole_off") {\n            continue;\n        }\n        if parts.is_empty() {\n'),
('        for (stranger, at) in parts {\n','        for (stranger, at) in parts {\n            if crate::rmut("part_off") {\n                continue;\n            }\n'),
])
sub(C,[('            let lower_refusal = held.or(lower_refusal);','            let lower_refusal = if crate::rmut("held_dropped") { lower_refusal } else { held.or(lower_refusal) };')])
if len(sys.argv)>2: sys.exit()
sub(I,[
('        departing(rate / (grad_norm * p.leaving(s).norm()))\n','''        let sine = rate / (grad_norm * p.leaving(s).norm());
        if (crate::rmut("ns_carrier") && on.is_none()) || (crate::rmut("ns_plane") && on.is_some()) {
            let m = sine.lo() + sine.hi();
            return Some(Departs::At(if m < 0.0 { Sign::Negative } else { Sign::Positive }, sine.abs()));
        }
        departing(sine)
'''),
('                && end.far.is_none_or(|chord| {\n                    definite_as(\n                        SELF_INTERSECTION_DEPARTURE,\n                        Margin::of(chord.dot(n) / n.norm() * face),\n                        band,',
 '''                && end.far.is_none_or(|chord| {
                    let h = chord.dot(n) / n.norm() * face;
                    if crate::rmut("h_none") {
                        return true;
                    }
                    if crate::rmut("h_zero") {
                        return h.lo() > band.zero();
                    }
                    let h = if crate::rmut("h_above") {
                        at(h.hi())
                    } else if crate::rmut("h_unsigned") {
                        h.abs()
                    } else {
                        h
                    };
                    definite_as(
                        SELF_INTERSECTION_DEPARTURE,
                        Margin::of(h),
                        band,'''),
('.map(|f| carrier.eval(at(f)) - carrier.eval(at(end.pick(span)))),','.map(|f| carrier.eval(at(if crate::rmut("h_near") { end.pick(span) } else { f })) - carrier.eval(at(end.pick(span)))),'),
# contact depth
('''    if toward.is_some_and(|t| t != sign) {
        return Err(refused(Failed::AgainstTheParting, least));
    }''','''    if toward.is_some_and(|t| (t != sign) != crate::rmut("s1")) {
        return Err(refused(if crate::rmut("c2") { Failed::Deep } else { Failed::AgainstTheParting }, least));
    }
    if crate::rmut("m1") {
        return Ok(());
    }'''),
('        return Err(refused(Failed::NotOneSign, 0.0));','        return Err(refused(if crate::rmut("c2") { Failed::Deep } else { Failed::NotOneSign }, 0.0));'),
('        let within = sine_along(psi, p, s, t).is_some_and(|sine| {','        let within = crate::rmut("m1") || sine_along(psi, p, s, t).is_some_and(|sine| {'),
('''    if let Err(refused) = beside_contact(here, point, band, None) {
        return Depth::Refuse(refused);
    }''','''    if let Err(refused) = beside_contact(here, point, band, None)
        && !crate::rmut("m6")
    {
        return Depth::Refuse(refused);
    }
    let kappa = if crate::rmut("m3") { here } else { kappa };'''),
('''    let mut pieces = vec![span];
    let mut read = 0;''','''    let least = if crate::rmut("m4") { least_curvature(here).unwrap_or(least) } else { least };
    let mut pieces = vec![span];
    let mut read = 0;'''),
('        if read > CONTACT_PIECES {','        if read > (if crate::rmut("p1") { 1 } else { CONTACT_PIECES }) {'),
('''    let (bx, by) = p.side_box(s, t);
    let (fx, fy, fxy) = p.jet_on(bx, by);''','''    if crate::rmut("m2") {
        let (fx, fy, _) = p.jet_on(p.x, p.y);
        let (fw, _) = pick(fx, fy);
        return Some(psi.rate(p.image(p.x, p.y), fw) / (psi.gradient_norm() * fw.norm()));
    }
    let (bx, by) = p.side_box(s, if crate::rmut("q1") { (m, m) } else { t });
    let (fx, fy, fxy) = p.jet_on(bx, by);'''),
('        x: hair((x, x), p.x),\n        y: hair((y, y), p.y),','        x: if crate::rmut("a1") { (x, x) } else { hair((x, x), p.x) },\n        y: if crate::rmut("a1") { (y, y) } else { hair((y, y), p.y) },'),
('''    let Some(here) = cornered(psi, &point, (s, t), band) else {
        return Depth::Split;
    };
    match corner_within(psi, &point, rate, here, band) {
        None => return Depth::Split,''','''    let (point, k2) = if crate::rmut("kc") { (Presented { zero: p.zero.clone(), cache: Cache::default(), ..point_of(p) }, false) } else { (point, crate::rmut("k2") || crate::rmut("m6")) };
    let Some(here) = cornered(psi, &point, (s, t), band) else {
        return Depth::Split;
    };
    match corner_within(psi, &point, rate, here, band) {
        _ if k2 => {}
        None => return Depth::Split,'''),
('/// **`G` at the corner `(x, y)`**, bounded','''fn point_of<'a>(p: &Presented<'a>) -> Presented<'a> {
    Presented { surface: p.surface, map: p.map, x: p.x, y: p.y, zero: p.zero.clone(), corner: p.corner, cache: Cache::default(), origin: p.origin }
}

/// **`G` at the corner `(x, y)`**, bounded'''),
('''    if let Err(refused) = read(y.bend_at - x.bend_at) {
        return Depth::Refuse(refused);
    }''','''    if let Err(refused) = read(y.bend_at - x.bend_at)
        && !crate::rmut("m6")
    {
        return Depth::Refuse(refused);
    }'''),
('    if x.side != y.side {\n        return false;\n    }\n    let steep','    if crate::rmut("o1") {\n        return true;\n    }\n    if x.side != y.side {\n        return false;\n    }\n    let steep'),
('    let [(i, _)] = near.edges.as_slice() else {\n        return None;\n    };\n    let nx = px.shared_normal','    if crate::rmut("c1") {\n        return None;\n    }\n    let [(i, _)] = near.edges.as_slice() else {\n        return None;\n    };\n    let nx = px.shared_normal'),
('    Some(second / (psi.gradient_norm() * fw.norm_squared()))\n','    if crate::rmut("g1") {\n        return Some(second / fw.norm_squared());\n    }\n    Some(second / (psi.gradient_norm() * fw.norm_squared()))\n'),
('                return rect_jet(self.surface, hair(x, self.x), hair(y, self.y));','                if crate::rmut("j1") && (x.0 == x.1 || y.0 == y.1) {\n                    return rect_jet(self.surface, self.x, self.y);\n                }\n                return rect_jet(self.surface, hair(x, self.x), hair(y, self.y));'),
# asks of the opposite sides
('        (Some(a), Some(b)) if a.side() == flip(b.side())\n    )\n}','        (Some(a), Some(b)) if a.side() == flip(b.side()) || crate::rmut("same_side")\n    )\n}'),
])
