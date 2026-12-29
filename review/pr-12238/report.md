# Review of PR 12238, FULL, at `172dbaebf33`

The head is now `2b5a554e934`. That is a merge of main, and the PR's own code is unchanged by it.

**Verdict: changes requested, for finding 1.** The rule works where one operation makes and divides the edge. It does not reach an edge that an earlier operation made, and the refusal loses parts once a union comes after.

## Findings

**1. MAJOR, demonstrated. A seam or a flush set made by an earlier operation still moves to one part in silence.**

A plate, a post beside it, and two pockets, cut one after the other. Ops: `U1 C2 C3`.

| body | size | at |
|---|---|---|
| plate | 8 × 8 × 1 | 0, 0, 0 |
| post (1), in one union with the plate | 1 × 3.5 × 1.75 | −1, 4, 0.25, then slid to −1, 2, 0.25 |
| pocket (2) | 4 × 3 × 1 | 0, 1, 0.5 |
| second cut (3) | 1 × 1.25 × 2 | −1, 3, 0.25 |

Select the edge between the plate's side `x = 0` and the pocket's floor `z = 0.5`, y in 1..4. Slide the post. The edge is then in two, y in 1..2 and 3..4, between the same two walls. **The selection resolves to 1..2, and nothing is said.** `main` does the same.

The part 3..4 does state its ends. The part 1..2 is `Seam(side, floor)` of the first cut, and it is bare.

- *Cause:* for the second cut that edge is an operand's edge, left whole. `emit_topo.rs:2586` asks `!whole || listed.shares(&[root])` and never asks `shared`. `emit_union.rs:587` has the same form.
- *Why it breaks the rule:* the text of PR 12215 says that a seam is cited by its two walls, "so an edge with the same two walls beside it lies along it, however that edge is named".
- *Also a set:* two bars 4 × 4 × 1 end to end, a post 3 × 1 × 1.5 slid from 5, −1, −0.75 to 5, −1, 0.5 (one union), then a cut 2.5 × 1 × 2 at 6, −1, 0.25. The front edge x in 0..8 moves in silence to 0..5, while 6..8 lies along the second bar's own edge.
- *Also with a union after:* the first case with an unrelated `U4` last.
- *A direction, not tried:* where the operand's edge is itself cited as a seam or a set, ask what a seam or a set is asked. A half disc's edges cite neither, so they stay bare.
- The PR's title and body, "an edge that shares its line states its two ends", and the README's *Not yet* list (walls and `Keeps` only) say more than is built.

**2. MAJOR, demonstrated. After one union further on, the refusal no longer offers all the parts, and in two shapes it offers none where `main` offered both.**

| case | `main` | here |
|---|---|---|
| your row `a_seam_along_a_partly_merged_wall`, then a union with a block elsewhere | takes a part | refuses, offers **one** of the two |
| the seam's part y 0..1.5 of that end plate, divided by a post in the union that follows | refuses, offers both | refuses, offers **none** |
| the set's part beside a post, divided by a post in the next union | refuses, offers both | refuses, offers **none** |
| a flush set, carried into a later union (random recipe 1562) | takes a part | refuses, offers one of two |

With a cut in place of the last union, all parts are offered. A union wraps names in `From`, and three readers look at the outermost name alone:

- `piece_line` (`resolve/mod.rs:2186`) finds no `Ends` inside a `From`, so `on_line` is asked with a name that is no line. `edge_line` reads through. This fault is older, and it matters now because a seam that was bare here states its ends. It causes the two "none" rows.
- `parent` in `shared_lines.rs` strips `Fragment`s of the outermost path only.
- `sets_listing` indexes a set only where the line is `[Merged(..)]` itself.

A refusal that offers one half reads as "it is this one". All four offer rows of the new file have the operation last, so none sees this.

**3. MINOR, demonstrated. No row covers the rule for a set in a cut.** With `emit_topo.rs:2547` (`listed.shares(&set)`) switched off, the seven new rows, the pattern rows and the four corrected pins all pass (21 rows). So do the 134 `emit_*` rows that finished within 45 s each; 31 did not. `a_set_of_flush_edges` is a union.

**4. MINOR, by inspection. A saved selection can go red with no edit.** A selection saved on `main` as a bare seam or set that shares its line refuses when the document is opened with this. Over 69,790 edges of 598 dense recipes, 135 names differ from `main`'s, all by gaining ends. The body lists edits only. It should say this too.

**5. MINOR, by inspection. The pattern rule is put to nobody.** The README's N1 gains "a pattern of a seam, or of a set, finds each stretch", and `work/refs/a-pattern-of-a-loft-edge-misses-its-pieces-where-it-turns.md` marks part of its open question as settled. I found no mention of patterns in the bodies of 11176 or 12215. The rule looks right to me, and dropping it would lose seams that a script finds today. It binds later work, so name it to Ev in one line, or point to where it was agreed.

**6. NOTE, by inspection. The seven new rows are left out of the fast set** (`.config/nextest.toml`), so the pull request's own gate does not run them. The one pattern row does run there. `a_seam_along_a_partly_merged_wall` (1.7 s) and `a_set_of_flush_edges` (1.0 s) would keep one row of each half in it.

## The claims

| claim | result |
|---|---|
| an edge that shares its line always states its ends | **false for an edge from an earlier operation** (1); no exception found within one operation |
| one that has it alone never does | holds where it is named. Three edges in the dense recipes keep their ends after a *later* cut takes the neighbour away, which seems right |
| no name of a face or vertex changes | holds: 375,967 compared by geometry, none differs |
| a selection that moved in silence now refuses, and offers all parts | the refusal: 12 of 12 such answers in the dense recipes, but not (1). The offers: 11 of 12, and see (2) |
| the order of the members does not matter | holds: 4,196 outputs named with the members reversed; one edge in one recipe differs (seed 1196), the same on `main` |
| the seven rows are really in parts | I had no script for your seven. In mine, 73 answers of that kind (41 edges): every one lies on a line that is in parts after the edit, by geometry |

**The cost**, dense recipes, 841,921 answers on each side: 27 right answers refuse with the line in one edge (25 of those names state their ends), 73 with the line in parts, 14 refusals become right.

**Where you did not look:** round walls and rims, a ring through a plate (cut and joined), a rod in a plate's top, a cone, half discs, turned blocks, fillets, unions of three to five, a split last, saving and loading. Nothing new found in any of them. A ring's two seams with a plate were already told apart by their ends. Not covered: a U-shaped pipe as such, families of copies, and an instance of a part.

I also asked of the finished bodies whether a bare seam shares both of its walls with another seam. `main` has 103 such edges over 827 recipes. Here there are 4, in recipes of the kind in (1).

## Faults planted

| switched off | rows red |
|---|---|
| `Listed::shares` | 4 |
| the seam rule in a cut / in a union | 2 / 1 |
| the set rule in a cut | **0** |
| `rows_sharing`, all / sets / seams / one of the two side orders | 4 / 1 / 3 / 1 |
| the pattern rule | 2 |
| the line in `respelled` (`emit_union.rs`) | 0 of these 21, and 0 of 70 `emit_union*` and seam rows that finished |

## Not run

The whole fast set at this head (I ran the 21 rows above, all green) and the slow naming rows. The random recipes edit by slides alone, no turn or size. Hosted on the new head: the gate is green, and the test jobs I could see were skipped, as on any draft.

## Style

None of this blocks.

- **Q1, near-parallel roles (sure).** "Shares a line" is worked out twice: off the body when names are made, and off the names' text when a selection is refused. (2) is the two disagreeing.
- **Q7, how I would have done it (likely).** Have the namer put the groups that share a line into the table, beside `stretches`, and let the refusal read them. Then no name has to be taken apart, a wrapper only has to carry a key, and `rows_sharing`, `sources` and `parent` go.
- **Q4, premises that are now stale (sure).**
  - The `work/refs` row still says that `RoleSeg::is_piece` "is the one place that says what a pattern may leave out". It is `left_out_after` now.
  - `ByParents::seam_heads` is documented as keyed by a row's collapsed spelling. It now also holds lines.
  - `is_piece`'s doc says "but after a seam". A set is meant too.
- **Q2, comments doing code's work (likely).** `beside_the_same_walls` takes `holds` as an `Option` and skips a face without one. In both callers every face has one, and in the cut `held_faces[&g]` is read so a few lines on. A missing one would leave an edge bare in silence, so it should fail loud.
- **Q3, can the test fail (sure).** `emit_pair_cut_and_merged` now takes a merged edge bare *or* with ends. It no longer pins which, so it cannot see (3).
- **Q5 and Q6 (sure).** The body is open about its cost and about what is only counted. The offers after a further operation are not mentioned.
- **Q8 (unsure).** One line of `rows_sharing`'s doc runs past the file's width: "the body of an index. A table's edges are named after …".

Probes: `crates/editor-core/tests/review_12238.rs`, with the two scripts in `review/pr-12238/`. `RV_SCRIPT=<file> cargo test -p editor-core --test all rv_script -- --nocapture` prints each edge and where its name goes.

---

# Delta at `50361a3bb2a`

(`e401c693806` since then edits one tracker row.) **APPROVE.** Both majors are mended.
Read on a merge with main at `a299242cae`, PRs 12267, 12287 and 12306.

| finding | now |
|---|---|
| 1, silent moves of an earlier operation's seam or set | the four cases of `silent.txt` all refuse, in both orders of the members, and offer every part |
| 2, offers lost after a union | the cases of `offers.txt` offer every part, after a union as after a cut |
| 3, the set rule's row | there; the author is still to run the planted fault |
| 4, 5 | said in the body |
| 6 | the reason given (a fast row may take 0.25 s) is enough |

**600 dense recipes, 6 slides each**: 841,920 answers. 2,765
edges that came to lie in parts refuse. All but 26 of these offer every part; the ten
recipes with a part left out that I looked at (the first half of the run) hold, as the
missing part, *another solid's* own edge or a wall of a new cut, which no name says is
the same line. Turning the members round changes one recipe (1196), as on main. Saved and
loaded, 75 of 75 read the same.

## Findings

1. **MINOR, demonstrated (sure). One silent move is left, where an earlier operation
   divided a wall.** `divided-upstream.txt`: a plate 6 × 4 × 2, an L-shaped notch in its
   top (`L 4 2` at 2.5, 0, 1), then a strip `y` in 0..1 cut off over x 2..6. Slide the
   notch to x = 4.5. The edge `y = 1` of the top, x 3.5..6, is then in two, 2..4.5 and
   5.5..6, between the same two planes, and the selection goes to 5.5..6 without a word.
   *Cause, by reading:* `beside_the_same_walls` asks for a face of the *last* operation's
   operands in common. The notch had cut the top in two, so the two parts have two faces of
   the operand, though one face of the plate. It is the face half of the rule, which is not
   built (`a-piece-of-a-face-that-is-divided-upstream-keeps-its-name-on-one-part`). The
   README says without a reserve that the rule "is built for edges", and N3's *Not yet* on a
   seam is taken out. Please keep a *Not yet* there: a seam along a wall that an earlier
   operation divided. One recipe of 600 did it.
2. **NOTE, demonstrated (sure).** An offer can stand in the list twice, and a set's refusal
   lists the bare names of its edges too, which are on no edge there (`flush set alone`).
   The second is main's `merge_offers`; the first comes of `offers.extend(merge_offers(..))`
   after the new list, with no check for one that is in it.

## Not run

The new file's rows and the slow naming rows (the author runs them). The six pins, by
reading only.
