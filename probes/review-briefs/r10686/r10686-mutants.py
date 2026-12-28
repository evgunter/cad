p='crates/topo/src/injective.rs'
s=open(p).read()
def rep(a,b,c=1):
    global s
    assert s.count(a)==c,(s.count(a),a)
    s=s.replace(a,b)
rep("""            Surface::Torus { .. } if curve.wall().is_some() => {
                if parallel(e) {
                    Reflex::OneRun
                } else {""","""            Surface::Torus { .. } if curve.wall().is_some() => {
                if !parallel(e) && (r10686(1) || r10686(3)) {
                    return None;
                }
                if parallel(e) || r10686(4) {
                    Reflex::OneRun
                } else {""")
rep("""                reads_curve(s, e, band).then_some(Reading::Curve)
            };""","""                (!r10686(2) && !r10686(3) && reads_curve(s, e, band)).then_some(Reading::Curve)
            };""")
rep("""            match read(t, AtOrder::First) {
                Some(Sign::Positive) => {}
""","""            match read(t, AtOrder::First) {
                Some(Sign::Positive) if r10686(5) => return Walked::Holds,
                Some(Sign::Positive) => {}
""")
rep("""        AtOrder::First => enclosure_sign_as(h.rate(held, t) * up, InjectiveRead::CornerDeparts),
""","""        AtOrder::First => {
            let q = h.rate(held, t) * up;
            let q = if r10686(6) && q.is_certified() { at(geom::mid_param(certified_lo(q), certified_hi(q))) } else { q };
            enclosure_sign_as(q, InjectiveRead::CornerDeparts)
        }
""")
rep("""    let (wx, wy) = hull_of((reach.x, reach.y), cell);
    let walked = Presented::corner_rect(surface, Map::Chart, (wx, wy));
    if c.lens {""","""    let (wx, wy) = hull_of((reach.x, reach.y), cell);
    let (wx, wy) = if r10686(7) { (reach.x, reach.y) } else { (wx, wy) };
    let walked = Presented::corner_rect(surface, Map::Chart, (wx, wy));
    if c.lens {""")
rep("""        Some(Sign::Negative) => Leaves::Reflex,
        _ if at_order_two() => Leaves::Face,""","""        Some(Sign::Negative) if r10686(8) => Leaves::Face,
        Some(Sign::Negative) => Leaves::Reflex,
        None if r10686(9) => Leaves::Face,
        _ if at_order_two() => Leaves::Face,""")
rep("""/// How [`present_corner`] reads a corner.
enum Reading {""","""fn r10686(n: u32) -> bool {
    static ON: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("R10686").ok().and_then(|s| s.parse().ok()).unwrap_or(0)) == n
}

/// How [`present_corner`] reads a corner.
enum Reading {""")
open(p,'w').write(s)
