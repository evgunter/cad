# Review 2 of PR 11169 at 1fbc68b90

**Verdict: NOT-MERGEABLE-AS-IS.** Two MAJORs. The first is a small cure. The second needs a cure, or a decision to accept a loss that the body does not state. Everything else I tried of claims 1 and 9 held.

Probes: `review/tied-feet-2` at 7bd940d37, in `crates/geom/src/curves/on_carrier/rows/review_tied_feet.rs`. Two of its five rows are red on purpose, one for each MAJOR. The other three print and assert nothing.

## MAJOR

**M1. Two different pieces' ends are taken for one place** (sent early). DEMONSTRATED, sure. Claims 1, 2, 9.
- `Foot::reach_over` skips the way between two feet when both are `Held::End` with the same `HeldEnd`. `HeldEnd` says Lo or Hi and not of which interval, and `Foot::least` folds feet of several intervals.
- Hairpin 4e-10, consecutive cuts with r1 and r3 beside the point, folded left as `CarriedComponent::witness` does: the box is On (Own) at 0.16667 with reach 1.0e-12, and its member y = 3e-10 is On (Own) at 0.83333. Pieces 1 and 3 alone give reach `None`.
- Hunt, 6,000 folds with cuts 1e-13 to 1e-9 from the point: 10 of 4,132 own-On boxes have a member outside the reach, all 10 kept at an end. With cuts drawn elsewhere: 0 of 4,767.
- Cause checked: with the End/End shortcut off, the first 4,000 of those folds go from 6 outside to 0. The only PR row that reddens is `an_end_found_twice_is_one_foot`, so the shortcut is wanted inside one hold only.
- No body that reaches it is known to me.

**M2. A closed clamped spline loses On at its join for good, by ways the last cure does not cover.** DEMONSTRATED, sure of the behaviour; likely on the severity, which rests on your brief's rule ("never certifies again however small the leaf"). Claim 6, and the earlier M2.
A cubic loop mirrored about its join, moved with the point by one parameter, boxes 1e-3 to 1e-13, and a box of no width at `Interval`:

| the two ends | seed | main | here |
|---|---|---|---|
| one stated point | 0, 0.3, 1 | own | own |
| one stated point | 0.5 | own | OnRestarted at every size, and at no width |
| 1e-16 apart | 0, 0.3, 0.5 | own | OnRestarted at every size, and at no width |
| 1e-13 apart | 0, 0.3, 1 | own | OnRestarted down to 1e-13; own at no width |
| 1e-13 apart | 0.5 | own | OnRestarted at every size, and at no width |

(Main's column is the moved boxes; I did not run the no-width box there.) The f64 member is On (Own) in every line, so box and member part on the record.
- Seed 0.5 is the farthest point by symmetry. By reading, that search does not settle, so `own` is `None` and `nearer` spreads it to whatever is kept, even an end with gap zero.
- Ends 1e-16 apart: no proof of closure, so the tie costs the whole loop's length. By reading, the far end's own search can also be left open.
- `a_closed_splines_join_is_on_over_a_wide_box` seeds at 0.0 with ends stated equal, so it sees neither.
- Mitigation, by reading: `Span::read` asks the end chords first, so a point at a span's own end does not get here through it. I know of no body that does.

## MINOR

**m1. The unsettled-search rule costs wide boxes on curves with no near branches, and the body does not say so.** DEMONSTRATED, sure. Twelve random open clamped cubics (nets drawn in a cube), the point at the start and carried with the curve, seed 0.5. On at its own foot:

| box | main | here |
|---|---|---|
| 1e-2, 1e-6 | 12/12 | 4/12 |
| 1e-9 | 12/12 | 6/12 |
| 1e-10 and under | 12/12 | 12/12 |

The seed's search is refused (`Unadmitted`, undecided) in each lost case. Seed 0.1, and gentle arches from either seed, lose nothing. The body's loss table is drawn from near-branch families alone.

**m2. Every use of `Own::by` is unpinned.** DEMONSTRATED, sure. Six mutants of mine leave all 76 `on_carrier` and `one_foot` rows green:
- `dropped` read with no `by`;
- the fold's `by` taken from the kept foot alone;
- `not_passed_by` with no `by`;
- `settle`'s `open` asked without `along`;
- `settle`'s `(true, true)` arm returning `from` with its `own` kept;
- `settle`'s `least` as `at.gap` alone.

I ran five of them (all but the `(true, true)` arm) over the hunt too, and none changed a count. The body discloses only that a merge passing the reach on was not seen red. Seen red: `settle`'s reach over the seed dropped, `unknown` with no reach, the period's long way, and the end's foot dropped under `ReadBy::Some`.

**m3. The closing tracker row describes a cure that is not in the code.** BY-INSPECTION, sure. "What was done" in `a-tie-between-two-feet-hands-on-...md` names `Foot::covering`, which does not exist, and says "No certificate was lost over the suites, since no tie of two places further apart than the zero was read on". It does not mention `Own`, the third foot, or the closure proof.

## NOTE

- **n1.** `ReadBy::Some` never drops the other foot, even where `self` is kept and every member keeps it whether it reads the end or not. Allowing the drop there keeps all 76 rows green and gives back 87 own-On boxes of 4,000. The M1 count goes from 6 to 8, every one again kept at an end. DEMONSTRATED; likely sound.
- **n2.** The shorter way round a clamped loop crosses its seam, but a clamped parameter is not reduced to a turn. A box can be On at 0 with a tiny reach and a member at 1. A reader that meters `t - t0` linearly against the reach (`edge_join::past` does) would decide opposite signs. `one_carrier` documents clamped splines as `Unread` and `within_span` returns early on splines, so I found no live reader. BY-INSPECTION, likely.
- **n3.** Two readers take On's `t` and drop its reach: `Span::place_on`, which argues why, and `return_steps` in `curve_pair/walk.rs`, which does not. BY-INSPECTION, sure.

## The claims

1. False by M1. The other ways I tried held.
2. False by M1. `length_hi` holds by reading: overlapping ends clamp at zero, and `Reach::of` takes the upper end.
3. Holds by reading: `INFINITY` becomes NaN, `larger` keeps it, and `min` is only in `either`. `nearest()` is for lines and circles only.
4. Holds by reading.
5. Holds by reading. Dual, `Sym` and the `k_stats.rs` test scalar forward `WITNESS`.
6. False: M2, and m1.
7. No restarted box missed a restarted member: 0 of 2,264. This compared restarted members only.
8. See m2.
9. False by M1; otherwise held in the hunt.

**Earlier findings.** M1 (the fold): cured, but for the End/End case. M2 (the join): cured for a loop with stated equal ends whose searches settle; not otherwise. n1 (ends some members read): cured, and tighter than it need be. m2 (mutants): the listed ones I repeated go red.

## Style

Exercised: Q1, Q2, Q3, Q5, Q6, Q7. Q4 only for the readers of the reach. The first two matter most.
- **Q2/Q7**, `reach_over`, `Held::End`: "the held interval's one end found twice" is an invariant the type does not carry, since `HeldEnd` has no interval. This is M1's root. Any other comparison of `HeldEnd` across feet would share it. sure
- **Q6**, `Own::by`: a fourth field, threaded through five places, that no row or hunt of mine can tell from its absence. Either it wants a witness, or there is a smaller form. likely
- **Q1/Q2**, `Own::by` beside `Own::reach`: equal at birth (`lone`), then folded by different rules, with the difference only in prose. unsure
- **Q2**, `own: None` beside `Held`: `reach()` has to rebuild "nothing is known" as an infinite reach for three `Held` arms and `None` for the fourth. An enum for known, unknown and uncertified would say it once. likely
- **Q7**, `nearer`: `kept.own.zip(left.own)` unwraps again what `first` and `second` hold, because the pick loses which is which. likely
- **Q7**, `settle`: `farther` and `open` ask nearly one question twice and are matched as two booleans, one arm of which means "unknown". likely
- **Q5**, ledger F32: "the kept one's reach holds its place else" is false for M1. "Two branches as near as that are one place to every reading that a reach is asked of" leaves out the readers in n3. sure
- **Q3**: the fold rows draw their cuts at the ends of whole branches, so no cut stands beside the point. The closed-loop row fixes the one seed that works. sure

## Rubric

- Idiom and structure: 3. `Own` through the fold is the right idea; the End shortcut and the `None` encoding undercut it.
- Test quality: 3. Good box-against-member rows, but the draws miss both MAJORs and `by` is unpinned.
- Honesty of docs and comments: 3. Limits are mostly stated plainly; the tracker row is stale and m1's cost is missing.

## Deviations from the body

- Silent: M1, M2, m1 and m3.
- "A foot is dropped only where every member keeps the other" does not hold for two pieces' like ends.
- "No box is on here that main had not on": I compared counts and not box by box, so I neither confirm nor refute it.

## Ran and read

- Ran: the 67 `on_carrier` rows at default ε, green; the fold hunt and the open-cubic draws on head and main; the loop poses on both; 13 mutants. The hunt on main, first 4,000 folds: 407 of 3,709 outside with cuts drawn, 1,569 of 3,798 with cuts by the point.
- Read only: `one_foot`'s search, `carrier_speed::length_hi`, `Reach`, the readers in geom-brep and topo, F32, F55, the PR body (it has no comments), and the three `work/` rows.
- Not done: any suite outside geom, ε other than the default, spirics and rational curves in my own draws, `docs/ERROR-DESIGN.md` beyond its headings, and rows F81, F85 and F92 beyond their diff.
