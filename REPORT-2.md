# PR 11786, letter H, second reading at 10eb0f43da8

**Verdict: MERGEABLE.** M1, M2, m1, m2 and N2 are closed. No wrong solid found. One test asked (T1, minor), four notes.

Baselines: "main" is the merge base 465e6dda5, "old" is b77101a6ede. ε is 1e-9 unless said. Probes on a release build, the M2 tests at opt 1 as in CI, the fast sets and mutants at opt 0.

| | | Evidence |
|---|---|---|
| M1 | closed | My nine bands, with and without the pocket: 18 of 18 read, 3.14159265 and 3.10669865, cylinder walls, as main; all also read at 1e-6 and 1.37e-12 |
| M2 | closed | `a_screw_round_trips` and `a_wall_is_stated…` whole at 1.37e-12: 7 of 7 pass in 958 s, the longest 483 s against the 1800 s limit (box shared with other work). Two of the seven return at once by design: the 20-turn rod and 8-turn spring; and of the four rods beside whole turns one is asked |
| m1 | closed | One-carrier and 8-a-span budgets each turn a walk test red |
| m2 | closed | 10 of 12 mutants of the new decisions are red. Green: `taken`'s `j > i + 1` for closed edges, and the halving in `lifted_runs`. No test reaches either guard, and I did not look for an input that does |
| N2 | closed | Ball zones and cones, net both ways round, wound 1 to 2 turns, two start angles, 48 files: answer for answer as main (24 cones and 5 balls right, 19 balls refused by both on the rim circle) |

Also: fast sets of geom, geom-core, geom-brep, step-import 7968 of 7968. The 152 corpus files answer as main but for one refusal's wording (FRAMEWORK_DESKTOP_BLANK_TILE.stp), 11 s against 59 s.

## 1. The shortest run
392 written solids: pies of 0.3, π−1e-3, π, π+1e-3, π+0.1, 4.5, 6 and 2π−1e-3, and closed rods; rims as circles and splines, `same_sense` both ways, edge reversed, spline running on past either vertex, spline wound 1.25 and 2 times; walls a true cylinder and nets of 1, 1.25 and 2 turns.
272 read at the closed-form volume with a good mesh, 120 refuse, **none wrong**, the same at all three ε. The refusals are all splines that run on past a vertex or round twice, and main refuses the same pies, some in other words. The reason none can be wrong: `taken` answers only the period question. The edge's own trim is still the whole domain, held to its vertices, so a wrong run could only change which surface kind is kept.

## 2. A loop that winds in edges none of which is past a turn
**Do not ask it as a whole; do add a test (T1).** The left-hand 2-turn rod, its two flanks cut into k patches each and crest and root left as one 2-turn patch, k = 2, 3, 4, 8: crest and root become cylinder faces two turns long, and the volume is 4.59194e-8 to 4.59195e-8 for a closed 4.591921756e-8, inside its pad, mesh good, also at 1e-6. Main reads k = 4 with the same cells; **old refused k = 2 and 4**, so this is M1 in a second form, and asking the whole loop would bring it back (reasoned from old's refusal, not built). No test of the unit has it.
- T1: `fl2.step` (written by `review-probes/screw-step/second/flank2.py` from the unit's own 2-turn export) or the same built in the test: 8 faces, two of them cylinders, volume. 25 s in release with its volume, so the slow set.
- The other cut (cut4.step: each spline edge in 4 on splines of their own, the patches whole) **refuses** here and on main, on the cylinder-with-spline section, as the PR body says. Old did read it, at 4.59194e-8: so asking the loop as a whole reads this one and loses the k-patch rods, which main reads. The rule per edge is the right side of that.
- Cutting the k = 4 rod by a half-space box refuses in the same words here and on main (`VolumeUncomputable`).

## 4. The least ε
Nothing read wrong: the 392 and the 18 answer as at 1e-9, and an all-patches-cut 2-turn rod reads right. What is left out is said in the test's comment and in the `work/quad/` row, **not where a user would meet it**: a long screw at 1.37e-12 gives a long import and no message. Slow, not wrong, and the row is the right place for the mend, so not blocking.

## Notes
- N5: the two tests left out at the least ε pass in 0.006 s and read as asked in the nightly's log. A printed line would tell them apart.
- N6: the PR body says that a file whose thread edges are cut into pieces of a turn or less "is refused". That is too wide: with the flank patches cut along with them it reads (section 2). Say so there.
- N7: `long_ones`'s comment has one line far past the width.
- N8: at opt 0 the one-turn rod takes 1043 s at the least ε (with load), so run these as CI does.

Not done: a completed boolean on the uncut rod (stopped at 570 s), T1's file at 1.37e-12, clippy, docs and the hosted runs.
