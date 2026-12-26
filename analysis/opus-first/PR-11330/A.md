# Review of PR 11330 at `ec8cbea111` (base `fbecaccb7a`)

## Verdict: APPROVE-WITH-FIXES

The by-piece rule held under every run I could throw at it. No overlap was silent, none was said falsely, and no draft refused beside other pieces that drafts alone. The fixes are a cost cliff, one overlap said twice, and several branches and refusals that no row can turn red.

The hosted checks on the frozen head ran no tests: every test job reads `skipped`, and `gate ok` is green over nothing. So "what ran" rests on the PR body alone.

## Findings

### MAJOR
None.

### MINOR

**M1. A many-walled part drafted inside a housing costs many times the rest of the draft.** `crates/topo/src/draft/added.rs`, `Pair::found` / `Pair::part`. DEMONSTRATED (`a_many_walled_part_in_a_housing`, `a_part_of_very_many_walls_in_a_housing`, with a timer around `added_material`). Confidence: sure.
- An n-gon prism with all walls drafted, in a hollow box whose cavity holds it, answers Clear correctly.
- Debug build, quiet machine:

| Walls | `added_material` | Whole draft together | Draft alone |
|---|---|---|---|
| 6 | 23 ms | 57 ms | 15 ms |
| 12 | 87 ms | 144 ms | 52 ms |
| 24 | 563 ms | 698 ms | 77 ms |
| 48 | 3.2 s | 3.5 s | 240 ms |
| 64 | not timed | 4.8 s | not timed |
| 96 | not timed | 14.9 s (2,425 cells read) | not timed |

- Growth is about n^2.7. The comparison is with the rest of the same draft at head, not a base run of this scene.
- `MAX_CELLS` is 8192, so a larger part would be said undecided against a flat piece, which claim 3 excludes. I did not reach the cap.

**M2. One overlap is said twice when two pieces are drafted into each other in one request.** `added.rs`, `added_material`. DEMONSTRATED (`two_pieces_drafted_into_each_other_say_the_overlap_how_often`). Confidence: sure on the behaviour, likely on the severity.
- Block wall `x = 4` and neighbour wall `x = 5`, both leaning 0.4 toward each other: `overlaps = [(4v1 → 12v1), (12v1 → 4v1)]`.
- The region is all `A_added ∩ B_added`; neither old solid is reached, so a user sees two findings for one overlap.
- The doc says "each pair is said once", which holds per ordered pair only.
- The author's `two_solids_drafted_together_are_read_where_they_end` checks only `Said::Overlap` and cannot see this.

**M3. No row makes `draft_faces` return `RecordedTouch` or `SharedPoint` any more.** `crates/topo/src/draft.rs`, `untouched_records`; `crates/sweep/tests/draft_plane_walls.rs`. BY-INSPECTION (grep of both trees). Confidence: sure.
- At base, `a_recorded_touch_refuses_where_the_draft_changes_its_face` and `a_shared_point_refuses_where_the_draft_changes_a_face_at_it` pinned both refusals, on two-solid operands.
- Both now assert the non-refusal. The only remaining mentions construct the variants by hand in `refusal_concision_chains.rs`.
- So "within one solid refuses as before" (claim 6) is unpinned, and so is the new `split_by_solid` filter.

**M4. Five branches of the cell reading are reached by no row of the PR.** `added.rs`, `Pair::part`, `Solids::adds`, `MAX_CELLS`. DEMONSTRATED (branch tally over all 13 author rows, plus planted faults). Confidence: sure.
- `Adds::OnTheSkin` and `Adds::Unread` never occur in the author's rows; `off` is always true.
- These planted faults pass all 13 author rows:
  - cap exceeded returns silence;
  - the flat "undecided" turned to Clear;
  - `Adds::Unread` turned to Clear;
  - `OnTheSkin` always Clear;
  - "added and on the other's boundary" turned to overlap.
- The first three are exactly the "never silent" guarantee.
- My `plates_as_thin_as_the_band_inside_the_wedge` reaches `Adds::Unread`: a plate 2e-8 thick at eps 1e-9 is said Undecided. It kills the second and third faults.
- Nothing I ran reaches the cap, so that fault survives my rows too.

### NOTE

**N1. Hosted checks at the frozen head ran no tests.** `gh api …/commits/ec8cbea1/check-runs`: every test, lint, interval and slow-set job is `skipped`. Confidence: sure. I did not establish why.

**N2. The body did not run other values of ε; I did.** The 13 author rows (two seeds) and my seven probes at the time (one random seed) pass at `CAD_TOLERANCE_EPS=1e-6` and `1.37e-12`.

**N3. Any body with a curved edge on a changed cap gets "undecided" noise.** DEMONSTRATED (`a_bored_block_beside_pieces_in_and_through_its_bore`). Confidence: sure on behaviour, likely that it is the gate from #11151 and not this unit.
- A bored block whose wall leans into a flat box says the overlap, plus 4 `CensusUndecidable` rows between the cap and the box's faces.
- A box seated on that cap is undecided before and after, exactly as the `⊔` of the results says it (9 or 12 unread against the `⊔`'s 10 or 16).
- The body discloses this for a round pin only; it holds for any flat seat on a cap with a round hole.

**N4. Draft cost grows with untouched geometry, equally at base.** 48 far boxes: 280 ms at base, 235 ms at head. One 96-sided far prism: 206 ms either way, against 8 ms alone. Not this unit's.

**N5. `box_after_only` is an equivalent mutant everywhere I ran it.** `added_material` hulls the changed faces before and after; taking the after-faces alone passed every row. BY-INSPECTION plus run. Confidence: likely. The `before` half may be unneeded.

**N6. `docs/DRAFT-DESIGN.md` says nothing about a body of several solids.** The by-piece behaviour lives only in `draft.rs`'s header and DESIGN `[topology.tiers]`. Confidence: sure.

## Claims

1. **Held.** About 640 random drafts (14 seeds at default ε, 2 at other ε) over boxes and L-prisms, scenes turned and moved up to 900 out, pull and neutral plane inclined up to about 17°, 1–3 rotated bricks each, some 1e-5 thin. Zero refusals together that alone lacks, zero volume or record-count differences from `draft(p) ⊔ q`. Named scenes also held: a cavity wall drafted toward a piece inside, a corner of three drafted walls (pull along the diagonal), a housing, a bored part. Not drawn at random: pockets, bosses, hollow or round neighbours under an inclined pull.
2. **Held.** No silent overlap under a sampled oracle plus the `⊔` of the results. Three times my oracle called an overlap false; each replay showed the draft's witness was real, one a corner poking 4e-5 through a new wall. Round upright pins at depths from 0.005 to 0.6: 60 of 60 said, 36 of 36 clear ones clear.
3. **Held on flat pieces away from the band; falsified on "none twice" (M2).** The cap could falsify the rest (M1); I did not reach it.
4. **Held.** A piece through the wall: leaning out says 1, leaning in says 0. A piece whole inside the block near the wall, with the wall leaning in so it pokes out: nothing said, right by the rule, since no material was added. Where an old overlap grows, the user sees the `⊔`'s finding and the draft's; that reading is from the author's "within it" row, not a run of mine.
5. **Held.** 16 seat scenes at f64 and Interval record exactly the cell pairs of `draft(p) ⊔ q`: on the cap, over its rim, the rim receding to nothing or to a line, the cap growing under a piece, on the wall at and astride the pivot, an edge on the wall leaving a point touch, on the untouched wall, on a re-trimmed side wall. An unrelated far record changes no answer and adds exactly one record.
6. **Not tested, and not testable by the suite (M3).** The self-interference rows that remain I did not run.
7. **Held by inspection, with one behaviour change.** `FlatFace::no_deeper` is the old code moved; `Hollow::depth` equals `Bound::at` for both round bounds. The change: a half-edge that does not resolve used to return `BlendError::BodyNotIntact` and now reads "says nothing". I did not run the blend rows. A second search for "a point in both" now exists beside the blend's (style S1).
8. **Held.** Seat rows agree at f64 and Interval; author's rows and mine pass at three ε.
9. **Held for many pieces and for one solid; falsified for a many-walled part in a housing (M1).** The same binary on base and head sources: alone 8.0 against 8.3 ms, 48 far boxes 280 against 235 ms, 16 near boxes 106 against 106 ms. The new code is about 0.55 ms of the 8 ms single-solid draft.
10. **Partly held.** The author's four mutants are caught, and so are mine for: the old faces dropped, the new faces dropped, the other solid read before the request, every record carried, cross-solid self-interference restored. Not caught by the PR: M4's five. The removed rows are covered in `draft_beside.rs`, except the two refusals of M3.
11. **Held.** `docs/DESIGN.md` lost only the *Not yet* that is done; the README row and the DRAFT-DESIGN row match the code. See N6 for what is missing.

## Scope and ergonomics

- `Drafted::made` is easy to read: `overlaps`, `undecided`, `unread`. The wall named in a finding was the right one in every scene I tried, including a piece past a wall's end.
- `AddedPair` gives two faces and no place. A caller cannot ask where the overlap is, so I could not check a 4e-5 sliver without patching the kernel to print its witness. A user told "these overlap" about a hair-deep corner will have the same trouble.
- Slivers far below what a user can see are said as plain overlaps, with the same recourse text as a deep one. That is right by the rule, but nothing conveys depth.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 only for `added.rs`, `flat_region.rs`, `beside.rs` and the touched parts of `draft.rs`.

- **S1 (matters most). Two searches for a point in both solids.** `crates/topo/src/draft/added.rs:428` (`places_of`), `:524` (`ALONG`), `:532` (`toward`) against `crates/sweep/src/blend/reach/beside.rs:222` (`ALONG`, other values) and `point_within`. The flat reading got one home; the curved search did not, and the two lists of fractions already differ. Likely one of several: `middle` (`added.rs:540`, `beside.rs:150`) and `place` (`added.rs:45`) against `box_corner` (`reach.rs:650`) are the same functions twice. Confidence: sure they are parallel, likely it matters.
- **S2 (matters). "Never silent" rests on untested branches.** `added.rs` `Pair::part`, the `match added` arms and the last `found(at, false)`; `MAX_CELLS` at `:43`. See M4. Class: every "says undecided" fallback in a new reader; I would look at the blend's reach the same way. Confidence: sure.
- **S3 (matters). A row renamed into its opposite leaves the old behaviour unpinned.** `crates/sweep/tests/draft_plane_walls.rs`, `a_touch_that_stands_still_is_still_recorded` and `a_point_that_two_solids_share_parts`. See M3. Confidence: sure.
- **S4. An assertion that is half tautology.** `crates/sweep/tests/draft_beside.rs`, end of the random row: `assert_eq!(unread.is_empty(), kind != 3 || unread.is_empty())` is always true for a ball. Confidence: sure.
- **S5. `a_point_that_two_solids_share_parts` asserts only a volume.** Its name says the corners part; nothing checks that they did or what the body records. Confidence: likely.
- **S6. `unreachable!("a cell is parted by a flat face")` holds by an argument three functions away.** `added.rs`, the `sheet` closure in `part`. It relies on every changed face reading as `Read::Flat`, which `Plan::of` ensures and `FlatFace::of` could break by returning `None`. A type would hold it. Confidence: unsure it can fire.
- **S7. Fail-loud softened in the move.** `beside.rs` `no_deeper`: an unresolved half-edge was `BodyNotIntact` and is now `false`. The doc comment was narrowed to match, which reads as fitting the text to the code. Confidence: likely.
- **S8. `HALVINGS = 6` and `ALONG` are measured dials with nothing that takes them again.** `added.rs:505`, `:524`. Marked `work-bound: cap`, but the "0.1 found, 0.01 undecided" figure in the new work row is their only register. Confidence: likely.
- **S9. `wall_at` ends in two fallbacks that name an arbitrary wall.** `added.rs`, `.or_else(|| walls().find_map(own)).unwrap_or(self.changed[0])`. I never saw it name the wrong one; no row would notice. Confidence: unsure.
- **S10. `Pair::found` is about 110 lines and `part` about 150**, each mixing selection, parting and search. The curved search could stand apart from the exact flat parting. Confidence: taste.
- **S11. `carried_records` builds `MadeCells::of` and `Made::of` builds it again** (`draft.rs`, `made.rs`). Two readings of the same lineage per draft; about 0.35 ms on a single block. Confidence: sure it is twice, unsure it matters.
- **S12. The module header is longer than its argument is checked.** `added.rs:1-23` argues exactness from "every changed face is flat, and they bound the added material"; only `Plan::of`'s `unreachable!` enforces the first half. Confidence: unsure.

## Ratings

- **Idiom and structure: 4.** The flat reading has one home and the made-cell reading is reused; the curved search is a second copy and two functions are long.
- **Test quality: 3.** The closed-form random row and the mutants are good, but five planted faults in the "never silent" paths pass every row and two refusals lost their only rows.
- **Honesty of docs and comments: 4.** "Not covered" is accurate and filed; missing are the doubled finding, the flat-seat-on-a-bored-cap case and any by-piece text in DRAFT-DESIGN.

## Branch, and what I did not get to

Branch `bypiece/review-11330-xxxx`, commit `(commit)`. The probes are `crates/sweep/tests/draft_beside_review.rs`; `review-11330/` holds the small test root, the cost probe, the planted-fault patch and a README.

Not done:
- The probe file was built only through a small root, never inside `tests/all.rs`, and never through clippy. Its rows are not in the slow set; the random one takes about a minute in debug.
- No editor-core run: the document-level findings, and whether a stale `⊔` finding survives a draft that removes the old overlap.
- No blend rows for claim 7; no run of `draft_plane_walls.rs` for claim 6.
- No scene that reaches `MAX_CELLS`; no base timing of the housing scene.
- No random pockets, bosses, hollow or round neighbours under an inclined pull; no Interval lane in my random row; balls only through the author's rows.
- The clone could not use `--reference` (the shared checkout is shallow), so it is a plain depth-50 clone.
- Isolation: I read no other reviewer's branch, log or notes.

