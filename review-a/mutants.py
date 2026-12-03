import sys
p='/home/user/cad/crates/topo/src/injective.rs'
s=open(p).read()
m=sys.argv[1]
def rep(a,b):
    global s
    assert s.count(a)==1,(m,a)
    s=s.replace(a,b)
if m=='MU1':  # verify at a wider lean, present the narrowest
    rep("""        read = quadrant(piece, v, walls, vc, axes(lean), legs, band);
        if read.is_ok() {
            break;
        }""","""        read = quadrant(piece, v, walls, vc, axes(lean), legs, band);
        if let Ok(Presentation::Of(mut q)) = read {
            if let Map::Affine { o, .. } = q.map {
                let (a, b) = axes(LEANS[0]);
                q.map = Map::Affine { o, a, b };
            }
            return Ok(Presentation::Of(q));
        }""")
    rep("const LEANS: [f64; 2] = [1.0 / 16.0, 1.0 / 4.0];","const LEANS: [f64; 3] = [1.0 / 64.0, 1.0 / 16.0, 1.0 / 4.0];")
elif m=='MU2':
    rep("conic(e) && conic(o) && under_a_turn && opposed && undecided()","conic(e) && conic(o) && opposed && undecided() && (under_a_turn || true)")
elif m=='MU3':
    rep("""            && matches!(
                r.arc.as_ref(),
                Some((Curve3::Circle(_) | Curve3::Ellipse(_), _))
            )""","")
elif m=='MU4':
    rep("let opposed = away_product(e, o, v).is_some_and(|p| p.hi() < 0.0);","let opposed = away_product(e, o, v).is_some();")
elif m=='MU5':  # premise of run: drop the stuck change? -> stuck as before
    pass
open(p,'w').write(s)
