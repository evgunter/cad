//! Review probe: a direction with no length at a member, at every door that reads a zero.
use super::*;
type S = Sym<Interval>;
fn doors(l: (f64, f64)) {
    let ((), _) = with_session(budget(), || {
        let v = |n: &str, lo: f64, hi: f64| S::param_over(ParamSymbol::new(test_utils::symbol_id(n)), Interval::from_bounds(lo, hi), lo, hi);
        let (l, b) = (v("l", l.0, l.1), v("b", 0.5, 0.6));
        let one = S::from_f64(1.0);
        let k = S::from_f64;
        for (what, ang) in [("direction_angle", (l * l * b).direction_angle(l * l)), ("atan2", (l * l * b).atan2(l * l))] {
            let (s, c) = ang.sin_cos();
            let (s, c) = (s * s, c * c);
            let want = one / (one + b * b);
            let gap = c - want;
            let sign = |m: S| match crate::k_stats::decide(SymAsked::SymTest, Margin::of(m), band()) { Ok(s) => format!("{s:?}"), Err(e) => format!("Err({e:?})").chars().take(30).collect() };
            println!("{what}: structural zero {}", gap.expression().and_then(crate::Expression::proves_zero).is_some());
            println!("  gap             {}", sign(gap));
            println!("  c > 0.5         {}", sign(c - k(0.5)));
            println!("  s²+c²−1         {}", sign(s + c - one));
            println!("  select by c−.5  {}", sign((c - k(0.5)).select_le_zero(k(1.0), k(2.0)) - k(2.0)));
            println!("  select by gap   {}", sign(gap.select_le_zero(k(1.0), k(2.0)) - k(1.0)));
            println!("  max(c, want)−want {}", sign(c.max(want) - want));
            println!("  min(c, 0)       {}", sign(c.min(k(0.0))));
            println!("  |gap|           {}", sign(gap.abs()));
            println!("  copysign(2, c)−2 {}", sign(k(2.0).copysign(c) - k(2.0)));
            println!("  same_number     {}", c.same_number(want));
            println!("  c ends {:?}, bounded {}, poison {}", c.ends(), c.is_bounded(), c.is_poison());
            println!("  0·c             {}", sign(c * k(0.0)));
            println!("  angle to itself {}", sign(ang - ang));
        }
    });
}
#[test]
#[ignore]
fn rv_origin() {
    for l in [(-1e-2, 1e-2), (0.0, 1e-2), (0.0, 0.0), (1e-3, 1e-2)] { println!("== lambda in {l:?}"); doors(l); }
}

/// The PR's own origin row, asked where the direction has a length: does the tier prove it at all?
#[test]
#[ignore]
fn rv_vacuous() {
    for at in [0.0, 1.0e-3, 0.5] {
        let (rows, _) = with_session(budget(), || {
            let (l, b) = (p("lambda", at), p("b", 1.0e-4));
            let one = Sym::from_f64(1.0);
            let (d, a) = ((l * l * b).direction_angle(l * l).sin_cos().1, (l * l * b).atan2(l * l).sin_cos().1);
            let z = |g: Sym<f64>| g.expression().and_then(crate::Expression::proves_zero).is_some();
            let (w, w2) = (one / (one + b * b).sqrt(), one / (one + b * b));
            [z(d - w), z(a - w), z(d * d - w2), z(a * a - w2), z(l.atan2(b).sin_cos().1 - b / (l * l + b * b).sqrt())]
        });
        println!("lambda {at}: [direction row, atan2 row, direction squared, atan2 squared, atan2(l,b) row] proven {rows:?}");
    }
}
