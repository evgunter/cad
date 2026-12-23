# Blinded correspondence coding, reports A and B, frozen head 63dc0c30ce7

Coded under protocol rules 6 and 7. Overall verdicts: A NOT-MERGEABLE-AS-IS (A says it drops to APPROVE-WITH-FIXES if its MAJOR is ruled an accepted concession); B APPROVE-WITH-FIXES. "Run" means demonstrated by execution, as the report states it; I re-ran nothing. "Checked" means I read the frozen code.

## Bilateral

| # | Finding | A: severity, confidence, basis | B: severity, confidence, basis | Divergence |
|---|---|---|---|---|
| 1 | A corner offset within ε is levered by a small angle between the planes, so curved corners are certified whose faces meet far beyond 1.41ε; main already does this for two-line corners, and the PR extends it to curved rims | MAJOR-1, sure, run | 1, MAJOR, sure, run | Severity none. Framing: A calls it a false certificate (code) that blocks; B calls it a misstated grant (claim/doc) that does not. Fact: see F1 |
| 2 | Claim 7 false: `Cut::Smaller` turns main's early `Refuse` into `Split` at every size where no smaller cell can be cut | MINOR-2, sure, run | 2, MINOR, sure, run | Severity none. Different triggers: A valid 90° poses with large radii, drawn rims of 150-500 m, near-slits; B corners 2π−d only. See F4 |
| 3 | Conditions the PR adds that no topo row guards | MINOR-3, sure, run | 5, MINOR, sure, run | Severity none. Shared mutants: `leans_in`, convex decline, two-lines decline, `origin` = `None`, `held_at`'s vertex check. B alone adds: `at_v` filter, `held_at` always false or either half, `origin` from the wrong wall, `slid_from` on a curved chart |
| 4 | A corner's slide past ε is unread under a face's carrier (same on main) | MINOR-4, sure, run | 3, MINOR, sure, run | Severity none. Extent: A slides 2.3-2.6ε; B up to 1 mm. B alone adds, by inspection, that `Anchor::Through` and conic planes skip it too |
| 5 | The rows' oracle (`meet`) cannot see finding 1 | MINOR-5, sure, inspection and run | Closing bullets of 1, no severity of its own, inspection | A MINOR, B unranked inside a MAJOR. Different mechanism: see F5 |
| 6 | Stale docs on who sets `origin` (`:4194`, `:4200`) | Style Q4 "matters", sure, inspection | 6 first item, NOTE, sure, inspection | Label only. A alone adds `Anchor::Through`'s doc (`:24596`) |
| 7 | `Cut::Unread`'s doc (`:22938`) does not cover the unpresented-partner return (`:22973`); one state, two meanings | Style Q2 and Q7, unsure, inspection | 6 last item, NOTE, sure, inspection | Confidence only |
| 8 | `present_cut_corner` derives again, in its own way, which side of an edge the face is on | Style Q1 "matters", likely, inspection | Style Q1 "matters most", likely, inspection | None. Different twin named: A `present_plane`; B `present_vertex_corner` and `present_curves_corner` |

## Unilateral, A only (all style, by inspection)

| # | Finding | Label, confidence |
|---|---|---|
| 9 | `:17008` "parted in no smaller cell" is enforced by nothing | Q2, unsure |
| 10 | The drawn row's count guard (`:434`) is all that keeps it from passing on nothing | Q3, sure |
| 11 | The new concession is not on the README's "embedding question" | Q5, unsure |
| 12 | `cut_apart` runs in every vertex-alone cell before the ordinary pairs, rebuilding chart curves | Q7, unsure |
| 13 | `cut_corner_rows.rs` carries its own xorshift, `dot` and `along` | Q1, likely |
| 14 | Dropping PR 10028's reading "when the gate takes it" has no row | Q6, unsure |

## Unilateral, B only

| # | Finding | Label, confidence, basis |
|---|---|---|
| 15 | On a cylinder `held_at` can admit a corner 2ε along the face | 4, MINOR, likely, inspection |
| 16 | `:21302` and `:23069` still say a corner is read by its value alone | 6, NOTE, sure, inspection |
| 17 | A tracker file cites two renamed tests by their old names | 6, NOTE, sure, inspection |
| 18 | `quadrant`'s `vc` must be the end of `walls[0]`, held by a comment only | Style Q2, sure, inspection (its wrong-wall mutant is run, under 3) |
| 19 | `held_at` returns true for a spelling, not a measured distance; name and doc over-promise | Style Q5, likely, inspection |
| 20 | `present_cut_corner`'s `None` means five different declines | Style Q7, unsure, inspection |
| 21 | `present_quadrant`'s caller list omits the new caller of `quadrant` | Style Q4, sure, inspection |

## Divergences in fact

- **F1, does the lever turn up in drawn pairs?** A: 7, 9 and 6 certified pairs (ε = 1e-6, 1e-9, 1e-12) in 1,500 drawn meet beyond 1.5ε. B: none of head's new certificates in 450 moved pairs meets past 1.415ε, and the finding "needs a chosen pose". The observations can both hold for different batteries; B's generalisation does not survive A's battery.
- **F2, claim 6 (no certificate lost).** A: five lost against main over 1,500 drawn pairs, each with a slide of 1.10-2.14ε, and A still holds the claim. B: none lost on any drawn pair, nor on the finished bodies compared. Different batteries again, but the flat statements disagree.
- **F3, the end pins' row at 1e-12.** A: `a_corner_a_rounding_past_straight…` goes red with `with_end_pins` a no-op. B: it passes with `held_at` always false. Different mutants, so compatible; B's reading (the pins matter there to how the corner is spelled) reconciles them.
- **F4, who pays for claim 7.** B ties it to near-full-turn pairs that cross. A shows a valid 90° pose paying it too. A's scope is the wider; B did not deny it.
- **F5, what `meet` samples.** A: "the common line", at too coarse a step. B: the line through the origin, which is not the common line once a face is lifted. Checked: `meet` starts at `[0.0; 3]`, so B is right for lifted faces and A's wording is right only for unlifted ones. The step A gives (0.01/500 = 2e-5 m) is also right.

## Unsure pairings

- **5**: B has it as support for finding 1 and gives a different reason. Paired because both say the rows cannot catch the lever. If split: one more A-only MINOR and one more B-only unranked item.
- **2**: disjoint triggers. Paired because both trace to one line: any failed half in `cut_apart` returns `Cut::Smaller` (checked).
- **3**: paired as one test-gap finding on five shared mutants; B's extras could be coded as a separate B-only MINOR.
- **8**: same complaint about the same function, different duplicate named.
- **1**: the pairing is sure; only the class (code against claim) differs.

## Totals

- Distinct findings 21: bilateral 8, A only 6, B only 7.
- Unilateral MAJOR 0. Unilateral MINOR: A 0, B 1 (15). The rest are notes or style.
- Severity divergences on the MAJOR/MINOR ladder: 0. Finding 5 is arguable (MINOR against unranked); 6 is a label difference (style against NOTE). The overall verdicts diverge.

## Tally

**Nothing qualifies.** The only MAJOR in either report is finding 1, and both raised it as MAJOR with execution, so it fails 6(a). Splitting it into A's "false certificate" and B's "misstated grant" would not change this: 6(c) counts one underlying defect once, and B reports the same wrong certificates. No unilateral finding is a MAJOR.

6(e), fair pair: neither report discloses an interruption or a glimpse of the other. B notes some finished-body runs hit a time limit. Whether the methods were equal is not visible to a blinded coder, and is moot for the tally but not for the pair count.
