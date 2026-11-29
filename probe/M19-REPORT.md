# M19 — the form reading's differential over documents

Tree: `boxfinish/probe-switch-off` (today's main merged, PR 7712 in, box arm
off). ON = `BOXFINISH_M16_ON=7`: the shipped walk's atoms plus trig, `Select` and
hull entered, frozen nodes closed, depth 8, answering where today is undecided.
Every population here is a **document run through the driver**; no hand-built
fixture. **Measured** unless marked *inferred*. Tables and the probe row:
`probe/m19/`.

## 1. The decisive case: a tilted cut through the kernel's verbs

`m19_tilted_cut` (`probe/m19/boxfinish_m19_probe.rs`): a unit-square prism of
height 1; a tool prism of height 3 over the polygon (−1, lift), (2, 0.9), (2, 3),
(−1, 3), slid −1 in z; `Subtract`. The cut wall is a slanted plane pivoting on
`lift = 0.5 ± half`. (The slant is in the tool's profile; M16b's rotated brick was
not expressible as nodes short of a mate.) `drive`, `max_leaves: 64`.

| half | OFF certified / refused / splits | ON certified / refused / splits |
|---|---|---|
| 0.05 | 16 / 0 / 15 | 0 / 4 `FlipCrossing` / 3 |
| 0.1 | 32 / 0 / 31 | 0 / 8 `FlipCrossing` / 7 |
| 0.2 | 53 / 11 `Budget` / 63 | 5 / 13 `FlipCrossing` / 17 |
| 0.4 | 0 / 64 `Budget` / 63 | 42 / 13 `FlipCrossing` + 9 `Budget` / 63 |

**Both directions happen.**

- **A box that certifies turns.** ± 0.05 and ± 0.1 certify whole with the reading
  off and are refused with it on, every leaf `FlipCrossing` with EMPTY flip
  evidence. The row-level diff of the leaf's decision log against the witness's
  (a probe print in `classify_replay`): same 6 rows; in the `Subtract` node 4,319
  verdicts against 4,346; a common prefix of 4,291, then the witness reads
  `side_at_infinity_advance` where the leaf reads `side_at_infinity_denom`. No
  verdict of the prefix differs in sign and no decided ask has an `f64` member
  disagreeing. With the reading off, an earlier undecided ask makes the leaf
  `Bisect` before its log is compared; with it on those asks are answered, the
  side reader's still-undecided rays are set aside, the leaf completes, and its
  log is a different ray sequence from the witness's. `classify_replay` reads any
  vector difference as `FlipCrossing`, which is terminal. The same with the
  reading's answers marked proven or not.
- **Leaves stopped at the budget certify.** At ± 0.4, 42 leaves (lift offsets
  −0.4 … 0.35, widths 0.003 … 0.025) and at ± 0.2, 5 leaves, where the reading off
  certifies none of those boxes. **Each replayed at `f64`** at its two corners and
  five interior members (the document rebuilt at the member), certifying vector
  against the witness's: 47 leaves × 7 = 329 builds, **all equal**, no node fails.
  The drive's own member replay (corners + 3 interior through `param_box`) agrees:
  235 equal, 0 differ.

So "it builds with the reading on" was not "the leaf certifies": through every
finish tier and the vector comparison, some leaves newly certify (and replay
clean) and some certified boxes are refused.

## 2. The populations, off against on

| population (all verb-built documents, driven) | drives | identical | certified OFF → ON | refused | splits | leaf time |
|---|---|---|---|---|---|---|
| tilted cut, four widths | 4 | 0 | 101 → 47 | 75 → 47 | 172 → 90 | – |
| the tour (4 drives; it stops at chaintol on this tree) | 4 | 3 | 213 → 214 | 302 → 301 | 511 → 511 | 657 → 673 s |
| editor-core's tests that drive (113 tests, run one at a time) | 312 | 109 of 113 tests | 694 → 604 | 16,386 → 16,292 | 16,768 → 16,584 | 783 → 782 s |

**The tour.** Its first drive is unchanged (211 / 301 / 511, same boxes). One
leaf differs: the `cut_wall` probe (`demos/tour/src/tolerance.rs`: the cut plate's
whole box at 1e-9 of the study, `max_leaves: 1`): refused `Budget` off (Bisect at
its Subtract's node), **certified on**; the reading decides its 24
`curve_carrier_gap` asks (band 1e-9). Replayed at `f64` at 8 corners and 3
interior members: 11 equal, 0 differ. Over all the tour's ON-certified leaves:
2,354 member builds equal, 0 differ.

**The corpus.** Of 113 tests that drive, 109 have identical drives (the study
rows among them: the stack-up plates, the pins, the clearance and report rows,
and `a_taken_slab_over_a_box_is_never_refused_as_a_flip`, which I take to be
E12's `slab(1.0, half)`). The four that differ:

| test | OFF | ON | what moved |
|---|---|---|---|
| `a_planted_flip_refuses_flip_crossing_and_names_what_flipped` | 66 / 92 / 157 | 25 / 49 / 73 | a planted, real flip (`segment_gap`, witness Negative, leaf Positive) is reached at larger boxes |
| `the_margin_thin_accounting_is_goldened_bit_exact` (same document; 2 drives) | 79 / 104 / 181 | 38 / 61 / 97 | the same; **the test goes red with the reading on** (its golden accounting) |
| `containment_fires_when_the_chamber_is_strictly_inside_the_box` | 30 / 126 / 155 | 24 / 118 / 141 | the same kind (`segment_gap` flips named) |
| `the_certification_width_is_no_longer_bounded_by_epsilon` (54 drives) | 108 / 1 / 55 | 106 / 1 / 53 | two drives certify whole instead of after one split: splits and leaves move, no verdict |

Same-box verdict changes: Bisect → Certified 53; Bisect → `FlipCrossing` 39 (all
naming `segment_gap` or a planted flip's document); **Certified → anything else:
0.** 142 leaves certify on that did not (as that box) off. Over all ON-certified
leaves of the corpus: **3,694 member builds, all equal** to the witness's vector.
Suite verdict: 9 tests red off (the probe tree's own), 10 on; the one more is the
golden above.

## 3. Empty intersections

None: in the tilted cut, the tour's four drives and the corpus, off or on.

## 4. The least band

Asks left undecided at the least band (5e-324) and what the form reading (as
specified, step 7) decides of them:

| population | undecided at the least band | decided | of those macroscopic |
|---|---|---|---|
| tilted cut | 0 | 0 | 0 |
| the tour's four drives | 15,307 (`period_near_mark`) | 0 | 0 |
| the corpus's drives | 12,215 | 0 | 0 |
| (M16's hand-built fixtures) | 24 `pm_census_ef_residual_side` | 24 | 0 (all ≤ 7e-17) |

A rule "the form's enclosure gives no sign at the least band" gives up nothing on
any driven document here, and only the fixtures' 24 tiny constants.

## 5. Where splits and time move without a verdict

The tour's first drive: none (same leaves; leaf time 657 → 673 s is the probe).
The corpus: the width test above (two fewer splits). The tilted cut: every drive.

## Not run, and why

- The 11,028 builds of M13: that harness was not located on this tree.
- The study documents by name (two-hole plate, annulus, D-tabs, link, bracket,
  pad): covered only as far as editor-core's tests drive them; not located one by
  one. Drives whose thread carries no test name (39 leaves) are in the totals but
  unnamed.
- The tour past its chaintol stop (it exits there on this tree).
- A rotated-brick Boolean as nodes; decision-by-decision diffs of member logs
  beyond vector equality (no member's vector differed, so there was none to diff).
