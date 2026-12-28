import re
p='crates/topo/src/injective.rs'
s=open(p).read()
def sub(a,b,n=1):
    global s
    assert s.count(a)>=1,(a,s.count(a))
    s=s.replace(a,b,n)
s=s.replace("fn one_depth(psi","""fn r12034_m(n: u32) -> bool {
    static M: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
    *M.get_or_init(|| std::env::var("R12034_M").ok().and_then(|v| v.parse().ok()).unwrap_or(0)) == n
}
fn one_depth(psi""",1)
sub("""    let off = psi.value(p.corner(s, w)).map(|x| x / psi.gradient_norm());
    off.is_some_and""","""    if r12034_m(1) { return true; }
    let off = psi.value(p.corner(s, w)).map(|x| x / psi.gradient_norm());
    if r12034_m(7) { return off.is_some_and(|off| zero_at(InjectiveRead::TangentDepth, off.abs(), band)); }
    if r12034_m(8) { return off.is_some_and(|off| zero_at(InjectiveRead::TangentDepth, t.depth - off.abs(), band)); }
    off.is_some_and""")
sub("""                Part::Whole | Part::Cut => t.toward,""","""                Part::Cut if r12034_m(3) => None,
                Part::Cut if r12034_m(9) => t.toward.map(|w| w * at(-1.0)),
                Part::Whole | Part::Cut => t.toward,""")
sub("""                && parts([t.sine], &sep.psi, Some(extent), band)
                && held_to_facts(of, sep, n, t, (extent, band))
        })
        .map(|t| t.side)""","""                && ((r12034_m(10) && matches!(part, Part::Cut)) || parts([t.sine], &sep.psi, Some(extent), band))
                && ((r12034_m(2) && matches!(part, Part::Cut)) || held_to_facts(of, sep, n, t, (extent, band)))
        })
        .map(|t| t.side)""")
sub("at.filter(|_| x.face != y.face)","at.filter(|_| (x.face != y.face || r12034_m(4)) && !r12034_m(6))")
sub("let parts = [part(cx.is_ok()), part(cy.is_ok())];","let parts = if r12034_m(5) { [Part::Whole; 2] } else { [part(cx.is_ok()), part(cy.is_ok())] };")
sub("e.0 = [0, 1].map(|k| e.0[k] - at(back) * e.1[k]);","let back = if r12034_m(11) { 0.0 } else { back };\n    e.0 = [0, 1].map(|k| e.0[k] - at(back) * e.1[k]);")
sub("known(0, i) || known(1, j) || parted(qx, qy) || set_aside(0, i) || set_aside(1, j)","known(0, i) || known(1, j) || parted(qx, qy) || set_aside(0, i) || (!r12034_m(15) && set_aside(1, j))")
sub("""    if two
        && let Some(at) = node.zip(extent)
        && part_or""","""    if two
        && !r12034_m(14)
        && let Some(at) = node.zip(extent)
        && part_or""")
# scratch test
a=s.index("    /// **A face whose corner is a line one way and an arc the other is parted half")
b=s.index("    /// **The half over the edge with no fact is parted by a plane or not at")
t=s[a:b]
i=t.index("        let v3 ="); j=t.index("        let read =\n")
body=t[i:j]
body=body.replace("let read_moved = |turn: f64, of: Wall, facts: &[KeptAlong], moved: (f64, f64, f64)| {",
 "let read_moved = |turn: f64, of: Wall, facts: &[KeptAlong], moved: (f64, f64, f64), (beta, dx, dy, da): (f64,f64,f64,f64)| {\n let down = chord_segment(at_1 + v3([dx, dy, 0.0]), at_1 + v3([dx + beta.sin(), dy - beta.cos(), 0.0])).0;")
body=body.replace("let flat = halves(true, 11, Some((down.clone(), moved.0)));","let mut flat = halves(true, 11, Some((down.clone(), moved.0)));\n flat.edges[0].recut(|_, span| span.0 = iv0(da));")
body=body.replace("        let down = chord_segment(at_1, at_1 + v3([0.0, -1.0, 0.0])).0;\n","")
new='''    #[test]
    fn r12034_sweep() {
'''+body+'''
        let mut st: u64 = std::env::var("R12034_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(1);
        let mut rnd = move || { st = st.wrapping_add(0x9E3779B97F4A7C15); let mut z = st; z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9); z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB); ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64 };
        let zero = band().zero();
        let n: usize = std::env::var("R12034_N").ok().and_then(|v| v.parse().ok()).unwrap_or(4000);
        let mode: u32 = std::env::var("R12034_MODE").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
        let mut tally: BTreeMap<(bool, bool, bool), (usize, usize, f64)> = BTreeMap::new();
        let mut asym = 0;
        let mut worst: Vec<(f64, String)> = Vec::new();
        for _ in 0..n {
            let turn = 360.0 * rnd();
            let r = 0.05 * 60f64.powf(rnd());
            let toward = if rnd() < 0.75 { 1.0 } else { -1.0 };
            let way = if rnd() < 0.7 { -1.0 } else { 1.0 };
            let size = (10.0 * zero).sqrt() * (1.0 / (10.0 * zero).sqrt()).powf(if rnd() < 0.5 { 0.0 } else { rnd() });
            let off = if rnd() < 0.3 { 0.0 } else { (2.6 * rnd() - 0.8) * zero };
            let deep = if rnd() < 0.3 { 0.0 } else { 1.3 * rnd() * zero };
            let small = (2.0 * deep / r).sqrt() * if rnd() < 0.8 { 1.0 } else { -1.0 };
            let beta = if mode >= 1 && rnd() < 0.7 { 0.9 * (rnd() - 0.2) } else { 0.0 };
            let g = if mode >= 2 { zero } else { 0.0 };
            let (dx, dy) = (1.4 * g * (rnd() - 0.5), 1.4 * g * (rnd() - 0.5));
            let da = 1.8 * g * (rnd() - 0.5);
            // tangent to the line (way < 0), or to the arc
            let tilt = if way < 0.0 { toward * beta + small } else { small * -1.0 };
            let line = fact(11, End::Start, 2, true);
            let arc = fact(10, End::Start, 2, toward > 0.0 || r < 1.0);
            let got = read_moved(turn, (r, toward, way), &[line, arc], (size, off, tilt), (beta, dx, dy, da));
            if got[0] != got[1] { asym += 1; }
            // truth
            let o = (-toward * tilt.cos(), tilt.sin());
            let h = 0.004 * size;
            let mut pen = f64::NEG_INFINITY;
            for k in 0..=400 {
                let phi = -toward * way * h * f64::from(k) / 400.0;
                // o turned by phi, less o, without cancelling
                let (s, v) = (phi.sin(), 2.0 * (phi / 2.0).sin().powi(2));
                let p = (r * (-o.0 * v - o.1 * s) - off, r * (o.0 * s - o.1 * v));
                // inside F by polar angle about its own corner
                let (px, py) = (p.0 - dx, p.1 - dy);
                let e1 = (beta.sin(), -beta.cos());
                let along = px * e1.0 + py * e1.1;
                let d_line = -(px * beta.cos() + py * beta.sin());
                let d_arc = -p.0 - (p.0 * p.0 + p.1 * p.1) / 2.0;
                let reflex = beta > 1e-6;
                let convex = beta < -1e-6;
                let inside = if reflex { d_line.max(d_arc) } else if convex { d_line.min(d_arc) } else if along > 0.0 { d_line } else { d_arc };
                pen = pen.max(inside);
            }
            for (k, &c) in got.iter().enumerate() {
                let e = tally.entry((way < 0.0, toward > 0.0, c)).or_insert((0, 0, 0.0));
                e.0 += 1;
                if beta != 0.0 { e.1 += 1; }
                if c { e.2 = e.2.max(pen / zero); }
                if c && pen > 1.05 * zero { worst.push((pen / zero, format!("order {k} turn {turn} r {r} toward {toward} way {way} size {size} off {} deep {} small {small} beta {beta} d {} {} {}", off/zero, deep/zero, dx/zero, dy/zero, da/zero))); }
            }
            if way < 0.0 && toward > 0.0 && pen < 0.4 * zero && off.abs() < 0.3 * zero && deep < 0.3 * zero && beta >= 0.0 && got != [true; 2] && worst.len() < 1 {
                println!("LOST {got:?} pen {} turn {turn} r {r} size {size} off {} deep {} small {small} beta {beta} {} {} {}", pen/zero, off/zero, deep/zero, dx/zero, dy/zero, da/zero);
            }
        }
        println!("(line side, off face, certified) -> (count, turned, worst pen in eps)");
        for (k, v) in &tally { println!("{k:?}: {v:?}"); }
        println!("asymmetric {asym}");
        worst.sort_by(|a, b| b.0.total_cmp(&a.0));
        println!("over: {}", worst.len());
        for w in worst.iter().take(12) { println!("{w:?}"); }
    }

'''
s=s[:b]+new+s[b:]
open(p,'w').write(s)
