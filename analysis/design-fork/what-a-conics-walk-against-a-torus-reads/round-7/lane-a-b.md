# The lane's measurements (a) and (b), received 2026-12-11 22:34Z

Its claims, as sent. Rows and code: `oneround/conic-distance-walk-wip-alt-probe` at `a7dd76479`, `analysis/oneround/conic-distance-walk/` (`trace.tsv`, `fallback*.tsv`, `*_pos.tsv` with every meeting's parameter, `truth_all.tsv`: the exact oracle on all 960 bodies, `fallback-charge-deleted.patch`).

**New basis for "right": root positions, not counts.** Every meeting of every row (a solved t, or a proposal's candidate) against the exact oracle's nearest true crossing, as arc (Δθ times the carrier's size): base 2,456 roots, head 2,454, the switched amplitude route 2,490, every one within ε of a true crossing. So the base's 81 answers the head loses are right in place too, not only in count.

## (a) The 44 rows the amplitude route still refuses

Binding term at the smallest cell each walk reached (the trace), the exact oracle's sampled max |δ⁗| over that same cell beside it.

- **closed300 (R 300, r 299.99) Villarceau-like, 30 rows, and its 1e-12 winding (2).** The carrier passes the 0.01 m hole at θ ≈ π, so the least ρ over the cell is about 1e-2 and ρ's rates explode (W2 1e7, W3 4e11, W4 3.6e16). Present bound 3.6e16, all of it the W₄ term; the D⁴ term is 9e2. The amplitude route gives 4.7e13 (1e-8) to 1e8 (1e-12, smaller cells): its numerator is the Σ C(4,j)·|δ⁽ʲ⁾|·|D⁽⁴⁻ʲ⁾| term (1.3e17), not the harmonics (Σk⁴Aₖ = 2e3 at s = 1e-5, 2e1 at 1e-7) and not D's floor (6e3 against a linear term of 3.6e3: room 2.7e3, so the floor is not what refuses but it is within 2× of failing). True |δ⁗| 1e5 (s 1e-5), 1e4 (1e-6), 1e3 (1e-7), and 1e2 to 1e4 at 1e-12's cells. Looseness: present bound about 3e11×, amplitude route about 1e5 to 5e8×. On the nearly closed ring neither bound is in reach: what binds is ρ's rates near the axis, which both routes share (D's derivatives are built from them).
- **R 600 / r 300 winding at 1e-8 (6).** Refused on the root slack (Meter), not the bound: at the root's cell (w 7e-11) true 0.31, amplitude route 11.7 (38×), present 2.2e4 (7e4×). The amplitude route's numerator is again Σ|δ⁽ʲ⁾||D⁽⁴⁻ʲ⁾| (3.6e9) with Σk⁴Aₖ = 1.4e9 beside it.
- **fat (R 1, r 0.9) Villarceau ±1e-6 at 1e-8 (3, Touch).** At w 6e-3 true 2.5e-4, amplitude route 6.8e-3 (27×), present 1.5e3 (6e6×; W₄ term 9.5e2, D² term 4.4e2).
- **t1 Villarceau far, −1e-6 at 1e-8 (1, root-slack Meter).** True 2.0e-6, amplitude 6.0e-5 (30×), present 23 (1e7×).

## (b) Main's walk with the charge deleted, values read at the point, no distance

Patch on `7e37b47ce`: circle × torus noise and its 16·dropped zeroed, its jet's and root slack's running bounds zeroed; ellipse × torus walked on `conic_torus_jet` values with Σk⁴Aₖ and noise 0, root slack zeroed; sphere/wall ladder noise 0 (which also zeroes the first-harmonic pose's noise) and root slack zeroed.

Over the 2,880 rows against base: answered → refused 0; refused → answered 610; decided → different decided count 0. Cost: total 0.12 s (base 0.13, head 0.31); Villarceau median 28 µs, winding 22, max 3.4 ms.

**But by position:** of its 610 new answers, 277 rows hold a root more than Kε of arc from every true crossing (516 roots; up to 2e8 bands): families closed300 / closed100 / t300 / t20 / thin300 along the tube, t300 Villarceau, closed300 and t20 winding. All 1,677 rows base answered, and the 81 the head loses, stay within ε under it.

One body: torus R 600, r 300 at the origin, axis z; circle centre (0, 300, 0), normal (0.5, 0, 0.8660), radius 600 + 1e-7, arc (−3, 3), ε 1e-12, K 10: with the charge deleted the door certifies two crossings at θ −2.6179937635, −0.5235994256, about 2e8 zero bands (2e-4 m) of arc from the true ones; base refuses it. So deleting the charge alone does change answers: refusals become wrong certified roots.

PR branch still held; unit branch untouched by these probes.
