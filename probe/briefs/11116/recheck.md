# Re-check of PR 11116, delta 607a7b11bf → 25f21ecd41

**Verdict: NOT-MERGEABLE-AS-IS, for one reason: a new row is red.** The kernel change itself I would approve. No wrong body anywhere.

The PR's head has moved to f8feb0c0be (one commit, that test file only). I ran its 24 rows too, and the red is there as well.

## New: must be fixed

**`a_ball_on_a_cone_meets_it_at_the_rim_alone` fails**, on 25f21ecd41 and on f8feb0c0be. DEMONSTRATED, sure (ε 1e-9, my dev build).

- It panics at "a whole zone on a cone leaning 0.3, a ∖ b": `FallbackExtentUnsupported { operand: A, .. }`.
- The row says that all six operations build. In my draws only unions do. Of 383 poses with the cone junction glued alone, none builds a ∖ or a ∩; at best they refuse `FallbackExtentUnsupported`. Unions build in just over half (209 and 205, by order).
- This is no regression: with the cone rule off, `cone` 106 refuses all six. Either the row asks for unions alone, or the ∖/∩ refusal wants its own mend. If the row is cut down, the refusal wants a tracker row.
- **CI does not show it.** On both commits I see only `change filter`, `gate ok` and `merge ref`, all green; the test jobs were skipped. The PR is a draft.

## 1. The regression (M1): fixed

- All ten seeds answer as main does or better, and `plate` 113 no longer ends in a kernel fault.
- Same ranges again, against main:

| range | operations | right, main → fix | built by main, refused now | wrong |
|---|---|---|---|---|
| `wall` 0+ | 2,346 | 449 → 745 | 0 | 0 |
| `plate` 0+ | 3,168 | 138 → 204 | 0 | 0 |
| `wall` 20000+ | 1,608 | 233 → 421 | 0 | 0 |
| `short` 20000+ | 864 | 270 → 280 | 0 | 0 |

## 2. A cone and a sphere, with no pose read: not falsified

New family `cones`: lean 0.01 to 30 both ways (half angles about 0.6° to 88°), solid and as a bore, walls down to 0.999 of the way to the apex, walls 1e-4 tall, part turns, overlaps, the sphere's radius off by 0.2 to 3 ε, its centre off by 0.3 ε to 1e-6.

- About 1,970 operations with the junction glued alone: 327 right, none wrong. The rest refuse, so this is a hunt of moderate power. Right answers came at every lean.
- Same seeds with the cone rule off: right 60 → 144, nothing lost.
- **By reading, the argument holds.** The weak point was the routing's arm: a short one would let a sphere tilt enough to cross for real. But `rim_routing` levers at the farther of the two faces' reaches, so within the faces they part by about ε at most. The doc of `meet_at_the_rim_alone` argues only the exact case; the arm is what carries the band, and it is not said (NOTE, likely).
- The far nappe: a cone face lies on one nappe, so the far one could only matter through the cover's sign, and the sphere is inside the near nappe. I drew no body that itself reaches the far nappe.

**NOTE: more kernel faults for legal inputs.** Unions `cones` 4, 203, 286, 557, 769 end as `ClassificationInvariant` "single-on-edge crossing without a flanking record", where the rule off gives a typed refusal. All are flush, with a step in band past the rim, two of them (4 and 557, both orders of 557) at everyday slopes. It is likely the thin-strip family, but that row names only `UnpairedLooseEnds`, so this ending should be added to it. DEMONSTRATED; the cause is a guess.

## 3. Mutants

| mutant | rows of the sweep file | unit rows |
|---|---|---|
| unread side answers | green at 25f21ecd41, **red at f8feb0c0be** | red (2) |
| one parent alone, `reduce.rs` (first; last) | first: red (2); last: not run | red; red |
| one face alone, sectors (first; last) | not run | red; red |
| `climb_agreeing` takes the first answer | green | red (2) |
| cone claims nothing | not told: the cone row is red anyway | green |

So f8feb0c0be was needed: before it, the new wall row could not go red. The cone rule has no working guard until its row is mended.

## 4. The earlier findings

- **MINOR 1, 3, 4: fixed**, but for the red row that guards 3.
- **MINOR 2 (two tori): filed**, with a *Not yet* in the README. Enough.
- **NOTES:** the strips' row is extended, except for the ending above. The spline edge has a row in the sector half only; `off_the_rim` with a spline still has none. The fix handles an unread parent beside one that decides.
- **Style:** `climb_agreeing` in both places, one type for the rim, both clippy exemptions gone, the docs of the cover, the table and `rims` corrected, the README's plane sentence corrected, the open row retitled. All done.
- **One stale link:** `GluedPairs::junction`'s doc (`mod.rs`, near line 3363) cites `JunctionCert::alone`. It is a method now, so it resolves, but the text lives on `JunctionRim::alone`.

## Ran, and only read

Ran: the probe at 25f21ecd41 (main's side from my saved binary), the sweep file's 24 rows at both commits, 36 unit rows (`junction_end_rows`, `edge_on_carrier_rows`) at 25f21ecd41. ε 1e-9 only. The `work/` rows I only read; the new trace in the quarter ball's row I did not check. Probe and mutants: `review/one-circle` at 65e7224815.
