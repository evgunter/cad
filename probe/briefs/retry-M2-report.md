retry-rows: M2, the ladder per rung, on main (origin/main 81dc0f23b2) and on M1's tree (boxfinish/probe-fillet-radials a55fcceacc). Measuring only; nothing pushed beyond the M1 commit.

SETTINGS: no ladder (SymRetry::none); the rule-G mask alone (kept_atom with slot 2 blanked); the rule-A mask alone (`sqrt(X)² = X` shut, slot 1 blanked); shipped (kept_atom). Each runs over the root leaf and every half-box, so 5 to 9 leaves, on a fresh drive table per setting. The column is decisions closed symbolically against no ladder.

| document | main: G alone | main: A alone | main: shipped | M1: G alone | M1: A alone | M1: shipped |
|---|---|---|---|---|---|---|
| bracket(10ε) | 0 | 0 | 0 | 72: cmms 54, carrier_on_surface_1/2 9+9 | 0 | 72, same |
| pad(10ε) | 0 | 0 | 0 | 0 | 0 | 0 |
| pad_first_leg_by_angle(10ε) | 0 | 90 tangent_gap | 90 | 0 | 90 tangent_gap | 90 |
| link(10ε) | 0 | 0 | 0 | 0 | 0 | 0 |
| plate | 0 | 0 | 0 | 0 | 0 | 0 |
| annulus(10ε) | 0 | 0 | 0 | 0 | 0 | 0 |
| tour, first drive | 0 | 0 | 0 | 0 | 0 | 0 |

The tour's first drive is tolerance.rs real_study: starved(), 512 leaves, run serially. Every setting reads certified 211 / refused 301, symbolic 997425, numeric 1075173, retried 0, frozen 8, on both trees.

WHY THE LADDER CLOSES. I aligned the ladder-off and shipped runs decision by decision on the root leaf; shape counts match and the predicates agree at every index. Every decision the ladder closes is NumericZero with the ladder off, and its explanation (explain_depth 40) shows nodes FROZEN on its walk:
- pad_angle, main and M1: 18 tangent_gap per leaf. Each has 2 or 3 frozen Mul/Add nodes; plain (51,58)/(2,55) and early (8,2)/(2,1), or plain (9,46)/(2,43) and early (2,1)/(1,0).
- bracket, M1: 6 cmms per leaf (3 to 5 frozen nodes: Sub, Powi ^2, Mul) and carrier_on_surface_1/2 1+1 (2 frozen Mul each).
So wherever the ladder closes a decision, it is getting past a freeze. On the bracket under M1 it does so with no rim registration.

WHICH RUNGS CLOSE NOTHING:
- The rule-G mask closes nothing on any document on main. It closes only the bracket's 72 on M1's tree; that is the decision the fillet's recorded radial restores.
- The rule-A mask closes only the angle-spelled pad's tangent_gap, on both trees.
- No mask closes anything on pad, link, plate, annulus or the tour's first drive, on either tree.

A CORRECTION TO PR #8382's BODY, now edited; the head is unchanged. I first wrote that the pad's 18 per leaf split as tangent_gap 14, dihedral_wedge 2 and carrier_endpoint_end 2. That split came from pairing shapes with profile records in order, which I have since found misaligned on main: 1430 decisions asked against 1402 decision-origin records on the bracket's root leaf. Index-aligned, it is 18 tangent_gap per leaf (90 over the row's 5 leaves), all closed by the rule-A mask, all past a freeze. The same caveat covers my earlier M1 report: its rung attributions were by knockout and by the ladder tally, not by that pairing. Its outcome counts stand.

On M1's tree the angle-spelled pad also proves more with no ladder: symbolic 7370 → 7475 over its 5 leaves. Its fillets go through the same verb.

All my local probes and instrumentation (env knockouts in arc.rs and swept.rs, the seg.rs radial-arm print, the tour probe) are uncommitted and being reverted now. The 39e0 and 4dd7 builds stay as they were. Stopped; waiting for your next step.
