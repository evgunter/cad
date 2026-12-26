# Review of PR 11310

**PR 11310, frozen head 177037d2d6 (still the head when I finished)**

**Verdict: NOT-MERGEABLE-AS-IS. 2 MAJOR, 2 MINOR, 5 NOTE.**
The change is strictly better than main, but two holes of the same defect remain. In one of them a box finishes with nothing open, its decisions equal its f64 middle's, and it holds members that refuse. By E6 that is a wrong certificate. Both fixes look small; I prototyped them (below).

I pushed two rows to `attempts/review-a-wall-that-may-come-back` (1bca2b36dcf, one commit, only the test file). Both are red on the head for the right reason and green under the prototype.

## MAJOR

**M1. A box from the band's zero into its gap is called harmless, and it certifies.** `census.rs`, `parts_members`, the `edge_reach().inside()` arm; used by `behind` at `WallBackOn`. DEMONSTRATED.
- The doc says "a box wholly in the band has none that the search reads through". That is false where a **Zero lets the search go on**. `WallBackOn` answers `Ok(true)` on Zero, so members within ε carry on and are shown through, while members in the gap stop.
- Pose: a bore in two halves, the far half's sag 21 ε larger, and a plug whose side is a chord of half width v running 6000 ε past. The residual at the second meeting is about 21 ε·v.
- Members at ε 1e-9: v = 0.0476, 0.04761 and 0.047615 refuse (`TouchInterference`). v = 0.047619 and up finish.
- Box v in [0.04761, 0.04763] at `Sym<Interval>`:
  - It finishes with 0 open.
  - All 2,841 verdicts equal the f64 middle's (name, sign and role), and so do the named candidate marks.
  - The dropped reading is `WallBackOn` [-2.56e-9, 0.56e-9].
- [0.0476, 0.04764] does the same. At 1e-6 the row's bisected box does too.
- At 1.37e-12 my box widths open on `WallBack` instead, so the row passes there without testing this.
- `FaceNormalRead::OnChart` has the same shape (Zero gives a normal). BY-INSPECTION.
- main has it, since it drops every such reading.

**M2. A run left undecided is dropped where another run of the same face answers.** `line_runs.rs`, `if interior && !all { return Ok(runs) }`; called with `all = false` by `runs` in `wall_comes_back`. DEMONSTRATED.
- The refusal never reaches `unread`, so nothing is noted. `SpanGap` is then asked of the wrong run only.
- Pose: the bore has a pocket over z 0.1–0.4 where the side comes back. The plug's side runs far into the pocket at z 0.2–0.3, and `past` ε past the bore's wall at z 0.5–0.8.
- Members: 40 finishes, 45 refuses.
- Boxes [36, 46], [35.4, 44.2] and [5, 45] finish with 0 open. In one draw 4 of 24 finished boxes held a refusing member, in another 1 of 8. [36, 46] is the same at all three ε.
- I found none that certifies. A box narrower than the refusing range came within one verdict: a slight-lean version over [140, 143] differed only in a `TangentLineRun`, which also differs at zero width. That is the same luck as the body's.
- main has it.

**Prototype that turns both rows green and keeps the PR's row green at the three ε:**
1. For `WallBackOn`, keep every reading that is neither a point's nor a terminal sliver.
2. In `runs`, call `note` directly in the `unread` closure, and have `line_runs_through_faces` hand its open boundary refusals to `unread` before the early `Ok`.

Do not simply widen `parts_members` for every reading. With (2) in place that turns the PR's own floor red, because for a placement Zero is "on the boundary", hence not inside, so zero-to-gap really is harmless there. The rule belongs to the question asked, not to the reading.

## MINOR

**m1. The row guards one of the search's five notes.** DEMONSTRATED by planted faults.

| Fault | Row |
|---|---|
| reading dropped | red |
| every reading kept | red |
| `runs` refusals not noted | red |
| `SpanGap` not noted | green |
| `WallBackOn` not noted | green |
| normal's escalation not noted | green |
| `WallBack` depth not noted | green |
| the `loose` arm removed | green |
| only the upper edge asked | green |
| `over_a_box` removed | green |
| last reading kept, not first | green |

- `SpanGap` is live. With a pocket's lip against the wall's end, members at 8 finish and at 12 refuse. Box [0, 20] is open on the head. With the `SpanGap` note dropped, as on main, it finishes with 0 open and the same verdict count as its middle (4501, no difference found).
- So main's defect most likely did produce wrong certificates. The body's "none would have certified" holds only for its seven boxes.
- `over_a_box` removed leaves an escalation at f64 (past 38 to 43: 1, against 0 on the head). The row reads only `.0` of its f64 members, so "at f64 nothing changes" is unguarded.

**m2. A poisoned margin over a box is dropped.** BY-INSPECTION. `MarginDiag::over_a_box` is false for `Invalid`, so `parts_members` calls poison harmless. `edge_reach` says poison reaches both edges, and `MarginKind::Invalid`'s doc says a clamp may cure on a split. I never reached it by drawing.

## NOTE

- **n1.** `FaceUnread::reading` gives `None` for `Trim`, `RayExhausted`, `RegionRayExhausted`, `Curved(Loop(..))` and `MeetKind::Unread`. These are not the same for every member by construction, since a ray that grazes over a box may settle at a member. None fired in the draws I traced. `PointInSolidError::Escalated` is mapped to `ContainError::Escalated`, so it is covered. BY-INSPECTION.
- **n2.** Only the first held station's refusals come back from `line_runs_through_faces`. A terminal first station can hide a parting later one. BY-INSPECTION; the prototype's (2) covers it.
- **n3.** Keeping one reading is enough for the driver: it splits on the first undecided node's variables, and one non-terminal escalation does that. "Last kept" also passes the row.
- **n4.** A Sym box of zero width does not record what f64 records in the two-run and slight-lean poses when the member is in band (one `TangentLineRun` fewer). E6 calls that a kernel rule. It is older than this PR and probably wants a tracker row.
- **n5.** The early returns above the closure (cone, other wall kinds) go by surface kind, the same for every member. `OffSurface` and `Ok(None)` are decided or by kind. I found no reading decided over a box whose member decides otherwise.

## Boxes against members, whole gate, ε 1e-9

| Family | Boxes | Open | Refused | Finished clean | Same verdicts as f64 middle | Clean but holds a refusing member |
|---|---|---|---|---|---|---|
| length (the PR's) | 24 | 6 | 5 | 13 | 9 | 0 |
| lean's tip | 40 | 10 | 15 | 15 | 13 | 0 |
| bore radius | 40 | 40 | 0 | 0 | – | 0 |
| seam across the foot | 50 | 47 | 3 | 0 | – | 0 |
| wall's end against a lip | 12 | 4 | 3 | 5 | 4 | 0 |
| two runs (M2), wide draw | 12 | 0 | 4 | 8 | 2 | **1** |
| two runs (M2), at the turn | 24 | 0 | 0 | 24 | 0 | **4** |
| bore in unequal halves (M1) | 5 chosen | 1 | 0 | 4 | 3 | **3** ([0.04761, 0.04763], [0.0476, 0.04764], [0.04758, 0.04761]) |

- The first two M1 boxes certify; the third's middle itself refuses.
- The round wall's box did not extrude at `Sym<Interval>`, so that family is not drawn. The length family at plain `Interval` did not extrude either.

## The body's claims

| Claim | Finding |
|---|---|
| f64 finishes to 42 ε, refuses from 44 ε | Consistent: 43 finishes, 45 refuses |
| At f64 nothing changes | Holds, by the code and by draws; not guarded by the row |
| "A box wholly in the band leaves nothing, since no member shows the wall through" | **False** (M1) |
| Keeps the first reading that parts the members | **Incomplete** (M1, M2) |
| None would have certified, by luck | True only of its seven boxes; see M1 and m1 |
| `census.rs` has no other such search | Holds. I read `crossing_run`, `stand_clear`, `corners_clear` and the `unlogged` and `steer_at` sites |
| The other callers prune, name a refusal, or hand on | Holds for the roughly 35 I went over in `topo` and `geom-brep`. One to look at: `chart_region.rs:2363` answers `Ok(None)` from an undecided `CylinderWrapForward`. That is right unless a box spans near zero to a whole turn (unsure). I did not judge the callee `line_runs_through_faces`'s own drop as part of that list; it is M2 |
| Row passes; two faults turn it red | Confirmed; the row passes at all three ε |
| Fast sets, clippy, docs, corpus counter | Not re-run |

## Style (questions exercised: Q1 to Q5, Q7)

- **Most important, Q1, sure.** `k_stats::Wanting` (`k_stats.rs`, about 4100–4200) already is "what a search went without". It keeps the first undecided reading off the record, knows whether a narrower box may settle one (`may_settle`), and has `rests()` to put it back. `wall_comes_back` hand-builds that from a `Cell`, `parts_members` and a `relog` of a literal `Recorded`, with a different and weaker rule. `may_settle` keeps M1's reading and poison. It is private per reading today, and used wholesale it is a little too wide (see the prototype).
- **Q2, sure.** `parts_members`' doc argues a claim about its caller ("none that the search reads through") that nothing enforces and that is false. A general-sounding predicate holds one search's premise.
- **Q2/Q5, sure.** The doc of `wall_comes_back` says anything undecided "stays on the record over a box". Only the first parting one does. The `expect` reason says it differently again.
- **Q7, likely.** `note` has to be remembered at five places, and each omission is silent; M2 is the sixth. One frame around the search (as `Wanting::reading` does) would not need remembering.
- **Q3, likely.** The row's floor, `finished >= 2` of 4, does not name which boxes finish.
- **Q5, likely.** The moved doc of `FaceUnread::reading` says "`None` for any other" without saying that some of the others are undecided too.
- **Q4, sure.** The closed tracker file repeats the false sentence under "Cured", and cites `census.rs:6048` for a function now at about 6540.

## What I ran and did not

- **Ran**: my own `[[test]]` of the one sweep file plus a drawing harness, with traces and switchable faults in my worktree. All 24 original rows of that file passed under a wider first version of the prototype; the PR's box row went red on its floor there. Under the final prototype I ran only the three box rows, at the three ε: all green.
- **Not run**: the `topo` or `sweep` sets, `editor-core`, `viewer`, clippy and docs (including on my rows; they are rustfmt-clean), the corpus, and the driver itself. I compared `verdicts` and the named marks directly instead of calling `drive`.
- I read the diff and body in full, but not every line of `ci-and-merging.md`. The PR had no comments.
- The worktree and the target directory are removed. Nothing was posted on GitHub, and the PR's branch was not touched.
