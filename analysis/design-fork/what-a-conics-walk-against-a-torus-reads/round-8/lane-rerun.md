# The lane's crate re-run of both remedies, received 2026-12-11 22:45Z

The implementing lane's claims, as sent. All on `oneround/conic-distance-walk-wip-alt-probe` at `caffdeaf1`, behind env switches; the unit branch is untouched. Rows, script and examples: `analysis/oneround/conic-distance-walk/round6/` on that branch (`v2_<mode>.tsv` with every meeting's parameter; `v2_truth.tsv` = the exact oracle; `analyze.py`).

Battery v2 = the 2,880 rows + 102 constant stand-off rows (a Villarceau circle of (R, r) against the torus (R, r + d), d = 1e-6 and 1e-3, every torus, ε 1e-8 / 1e-9 / 1e-12): 2,982. "Placed" = every root within ε of arc of an exact crossing. "Base" is main at `7e37b47ce`; "head" is the distance walk as built on the unit branch.

## Remedy two (`CDW_R2`), built first

Torus only (circle and ellipse doors); cone not built. Steps F = G(G + 4Rρ), G = δ(δ + 2r), its jet by the product rule from δ's and ρ's jets at the point; M₄ = Σ_{k≤deg} k⁴Aₖ, Aₖ from a 16-point DFT of F's point values; clear margin least|F| over a per-cell ceiling on the cofactor (δ + 2r)((ρ + R)² + z² − r²), no reach cap (the ceiling holds over the whole cell); values, signs, bisection on δ. The root slack keeps its charged residual, read as F: res·2r·Q at the point (Q at the point), ceiling 1. A first try used a whole-carrier ceiling 2r(|q|+R)² and lost 90 rows to the meter alone, so the meter's form matters.

- **vs base:** answered → refused 6, refused → answered 69, decided → different decided 0. Every answer placed (1,919 / 1,919).
- **the 81 rows head loses:** 75 answered (all placed), 6 refused: the R 600 / r 300 winding rows at 1e-8, root-slack Meter, as on head.
- **the 55 rows head gains:** 49 kept, 6 lost (winding 1e-7 at 1e-8 on fat / t1 / closed100 / thin300: Tangency or Touch).
- **as-built answers remedy two refuses:** those 6, nothing else (no along-the-tube, no steep loss).
- **the 73 Villarceau-like rows head lost:** 71 answered. Villarceau family overall: 102 answered, 170 root-slack Meter (base: 102 / 170 too), 34 never leave the gap (s = ±1e-7 at 1e-8: 32 PoseInBand + 2 Touch), refused under base, head, both remedies and the fallback.
- **constant stand-off:** 102 / 102 certified misses (base 98: thin's 4 escalate; head 94: closed100 / closed300 d = 1e-6 Exhausted).
- **cost:** battery 0.122 s (base 0.129, head 0.354 on the unit branch); Villarceau median 24 µs (base 25, head 217); winding 22 (base 22, head 40); max 3.4 ms (base 3.3).
- **oracle row:** unchanged (it checks the distance bound). Remedy two's M₄ is Bernstein's on F, exact up to the interpolation's rounding.
- **Rounding of the interpolated Σk⁴Aₖ** against double-double (F in Dd at the 16 points, Dd DFT with exact cos/sin of jπ/8; the conic's stored datum shared), times a starting sixteenth's w⁴/24 = 6.2e-5, over the cofactor's sampled floor, in u·1000 m (the admission floor is 16):
  - closed100 (R 100, r 99.9) circles (winding, Villarceau, constant stand-off): ≤ 0.1; its ellipses: ≤ 2.1.
  - closed300 (R 300, r 299.99) circles: ≤ 7.8 (winding), Villarceau ≤ 5.7, constant stand-off ≤ 3.1; its ellipses (degree 4): 33 to 180, i.e. 2.1× to 11× the floor (2e-11 m).
  - Where it passes the floor: closed300 winding ellipses. Remedy two answers −1e-7 at 1e-8 (a miss, true), +1e-5 at 1e-8 (two crossings, placed), and Apart from the pose at −1e-5 / −1e-6; the other 12 refuse (root slack, Touch). None wrong. The designer's 1e5 to 6e6 u·size is not what the crate shows for circles; ellipses on R 300 / r 299.99 do pass the floor.
- **spindle / horn:** unreachable. `Surface::Torus` holds a `geom::RingTorus`, minted only where R − r is decided past the band, so the cofactor's Q ≥ R² − r² > 0 on every torus the kernel holds; remedy two never meets a vanishing cofactor (its floor is small on R − r = 0.01, which the rounding above measures).

## Remedy one (`CDW_ALT` + `CDW_R1`)

δ = F·(1/D), D = (g + r)Q, Leibniz Σ C(4,j)·Fⱼ·(1/D)⁽⁴⁻ʲ⁾, Fⱼ = Σ kʲAₖ off `conic_torus_harmonics` (uncharged), 1/D's rates by Faà di Bruno on 1/x from D's per-cell rates and D's floor; the lesser of it and the present bound. Differs from `CDW_ALT`: that one solved F = δ·D for δ⁗ with δ⁽ʲ⁾ from the jet's Taylor; this one bounds F⁽ʲ⁾ by the amplitudes and needs no solve.

Result: vs base answered → refused 52, refused → answered 59, decided → different 0, all placed; the 81: 35 answered (`CDW_ALT` 37); the 55: all kept; as-built answers lost: 0; constant stand-off 96 / 102 (closed300 d = 1e-6 Exhausted). Oracle row passes with it on (worst 0.977). Same attribution as `CDW_ALT` on the 44: both are bound by D's derivatives through ρ near the axis on R 300 / r 299.99 (the carrier passes within 1 cm of it), not by the amplitudes (Σk⁴Aₖ about 2e3·s). Its timings on this branch are inflated by per-cell env reads, so no cost figure for it.

## (a) Attribution of `CDW_ALT`'s 44 (confirmed)

- closed300 Villarceau / winding (32): numerator Σ C(4,j)|δ⁽ʲ⁾||D⁽⁴⁻ʲ⁾| 1.3e17 against Σk⁴Aₖ 2e3; D's floor 6e3 vs linear 3.6e3 (not binding); ρ's rates at ρ ≈ 0.01 (W₄ 3.6e16) drive D⁽ᵏ⁾; true |δ⁗| 1e2 to 1e5.
- R 600 / r 300 winding (6): root slack, not the bound.
- fat / t1 Villarceau (4): bound 27 to 30× the true value, refusal Touch / Meter.

## (b) The fallback (main with its charge deleted: centre harmonics uncharged), re-run on v2, separate from remedy two

vs base refused → answered 610, nothing else by count; but 277 rows' roots are more than Kε off a true crossing (516 roots, up to 2e8 bands; families closed300 / closed100 / t300 / t20 / thin300 along the tube, t300 Villarceau, closed300 and t20 winding); constant stand-off as base (thin's 4 escalate). One body: torus R 600, r 300 at the origin, axis z; circle centre (0, 300, 0), normal (0.5, 0, 0.8660), radius 600 + 1e-7, arc (−3, 3), ε 1e-12, K 10: with the charge deleted the door certifies two crossings at θ −2.6179937635, −0.5235994256, about 2e8 zero bands (2e-4 m) of arc from the true ones; base refuses it.

How it differs from remedy two: it reads F's harmonics expanded about the centre (and walks them through the ladder on the circle), its jet's charge zeroed, and reads roots off the polynomial; remedy two interpolates F from its own point values (16, no centre expansion), steps F's point jet built from δ, and reads signs and roots on δ. Remedy two places every root; the fallback does not.

Root positions over the first battery (2,880 rows), every meeting against the exact oracle's nearest true crossing: base 2,456 roots, head 2,454, `CDW_ALT` 2,490, every one within ε.

## The cover state (a run of same-slope pieces read as one monotone piece)

Not built: it changes `subdivision`, which the coplanar ellipses and the cone share.
