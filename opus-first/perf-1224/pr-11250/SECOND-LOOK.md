Second review of PR 11250: frozen head 183b28f7c9, fix pass f0b77927156..183b28f7c9.

**Verdict: APPROVE-WITH-FIXES.** The MAJOR is cured at its cause. The fix pass brought in one loud regression in `split` (N1) and one gap in the old-name refusal (N2). Both are narrow, and neither is a silent wrong answer.

## 1. My first findings

| Finding | State | Evidence |
|---|---|---|
| **M1**, mark lost past a picked assembly | **Cured** | The silent case (host's first edits equal to the part's): 142 of 142 names carried over, now **0 of 142**. A pick out of a placed pick: 50 of 50 names shared by the two copies, now 0; and it has the same 50 names as one pick through both |
| 1, intersect over an assembled part | Not cured, listed as the P0 | Still 122 and 148 of each, and 59 edges that cannot be saved. Leaving it is argued rightly: main does the same, and the body now says it plainly |
| 2, a pattern that answers in part | Argued down rightly, in the doc of `select` | The body's list still misses a case: N4 |
| 3, a host's own name offered the copy's edge | **Cured** | The same recipe now blames the host's extrude ("definition differs") and offers nothing |
| 4, old bare names not told so | **Mostly cured** | All were told so at a pick of a placed `⊔`, a cut and a half; by the new row, also at a `⊔` and a union. Two gaps: N2, N3 |
| 5, `split` takes names of both sides, unsaid | **Cured** | Body, module doc, variant doc and sentence all say it |
| 6, cost of a recorded crossing, unsaid | **Cured** | The body states it. Run again, it refuses as stated |
| 7, no row cuts a copy of an assembled part | **Cured** | `a_cut_of_a_placed_part_marks_what_each_piece_holds` goes red when the product's gather hands on bare pieces |

## 2. New findings

**No MAJOR.**

**N1. MINOR, sure, DEMONSTRATED. `split` now refuses, as "a kernel defect", a cut that main takes.** `edit.rs:2214`, the `reach` closure in `own_steps`, through `refactor.rs` `carried_path`.
- For a pick, `reach` takes the last step of its path to be this document's whenever the *placement* is not inside a part. A path such as `[t, x]` starts in the host's `⊔` and enters the part at `t`, so `x` is a part's id read as the host's.
- Recipe: part Q = `⊔`[x = a placed `⊔`[u, v], box]; the host's first edits are Q's. The host has t = an instance of Q, places `⊔`[t, box], places the pick `[t, x]` out of that, and picks `u` out of the result. Split out everything below that last pick.
- Main at 1e0d0553fc: accepted, and the pick still stands. Head: "a part-side edit refused… There is no way through: this is a kernel defect".
- It needs shared ids and this shape, and it is loud. The closure is main's; what is new is that `split` relies on it.
- Without shared ids, the same closure makes the *edit door* refuse that pick, wrongly, on main and here alike. Curing `reach` cures both.
- With the host's own twin `x` in the cut as well, the split is accepted and leaves a part that does not build. That too is the same on main and here.

**N2. MINOR, sure, DEMONSTRATED. An old bare name of an edge that the part has since shortened is no longer told that its mark is missing.** `names/placed.rs:117`.
- `left_out` looks through the table's *rows*. A shortened edge has none; the table answers for it by descent (`denotes`).
- A plate with a corner cut off, placed: 4 of 4 such edges get "was never minted by this document" and no offer, at the instance and at a placement of it. All 7 that have a row are offered.
- By reading, the first head did find these: it asked `table.denotes(&amp;marked)`. So this is new in the fix pass. It is not one of the body's "two limits".

**N3. MINOR, sure, DEMONSTRATED. "At any depth" does not hold for a name that lacks an *inner* mark alone.** `names/placed.rs:122`.
- `left_out` wants an *outermost* instance that the name lacks. `OfPart(host's instance, bare)`, where the table has two marks, is offered nothing: 0 of 126 for a part three deep, and 0 of 70 for a part in a part. The refusal says that something "changed".
- An old file cannot hold such a name, but a person or a script can write one.
- `crates/editor-core/README.md:337-343` and the body say "at any depth"; `ResolveError::unmarked` says "or with one more".
- Curing the words is enough.

**N4. MINOR, sure, DEMONSTRATED. The body's account of a pattern without the mark misses an assembly or a union of copies alone.**
- At `⊔`[copy, copy], and at their union, `From/Cap` answers 0 names in silence, where `From/OfPart/Cap` answers 4.
- The body says that this happens at one "with a body of this document's", and that a pattern which can match nothing is refused.
- The doc comment on `select` has it right ("that a copy is a member of"). Copy that into the body.

**N5. NOTE, sure, DEMONSTRATED. A split strands a kept pick whose path starts at what goes.** With `⊔`[x, y] kept and x split out, the split returns `Ok`, and the pick then "names no piece at step 1". An inline does the same. Main does both. `work/refs/an-inline-of-an-instance-that-a-pick-names-as-a-piece-…` has the inline alone; add the split.

**What I tried to break in the delta, and could not:**
- **`left_out` sending someone to a wrong face.** It needs one id that the host never minted, and I found no document where that id is not the part's. With several candidates it offers none.
- **`Reached`.** No short or doubled mark in 14 ways of reading an assembled copy under 8 operations, alone and then cut (196 of 208 tables right; the other 12 all pass an intersect). I also placed parts whose *product* is a pick, a placed pick, or a `⊔` holding one: every chain was right, four marks deep.
- **Names of both sides in `split`.** 344 selections after a split, and after split then inline, were all what was picked. That includes 87 where the cut took the placement under a pick. None was lost.
- **Random edits, with picks through placements and the host's own `⊔`:** no selection landed on the other copy.

## 3. The new rows

I ran eight mutants of my own against `names_pass_through_what_continues.rs`, `asm4_split_inline.rs` and `a_copys_entity_…rs`, 105 tests.
- **Red, as they should be (6):** the product's gather handing on bare pieces; `split` taking the whole path; `split` crossing one level only; `split` leaving the qualifiers unwalked; the inline's path mapped by id alone; the split's path mapped by id alone.
- **Green (2), so no row holds these:** `left_out` offering the first of several candidates, not none (`placed.rs`, `found.marked = None`); and `left_out` without its `has.is_subset(&amp;marks)` check. Either write a row, or drop what cannot happen.

**Two rows promise more than they assert** (sure, BY-INSPECTION):
- `a_split_below_a_picked_assembly_keeps_the_paint_past_it` (`:2934`) says that every name "still denotes what it did". It asserts that each one resolves, and paints all faces in one colour, so two faces swapped would pass.
- `a_pick_two_parts_deep_is_carried_as_it_is_spelled` (`:3209`) asserts only that the reader stands. A pick of another piece that builds would pass.

My oracle, which goes by geometry, found neither kind of fault in similar recipes.

## 4. The three sentences

1. **"The mark is written in one place"**: true of the function, not of the route. An instance's own table gets it in `entered_part`. A piece's is put on by `Reached`, and also by `Pieces::spelled` and `marked`, for a boolean's units (`distribute.rs:155-162`) and the product's census (`product.rs:1481-1484`), which read `piece.table` and `piece.carry` directly. So "never the piece itself" holds for a *pick*, not for every reader. All three were right in what I ran.
2. **"Two copies of one part have no name in common, except past an intersect…"**: held in everything I ran. What a cut itself makes keeps its name when the cut is handed the other copy. That is the cut's own name, and right.
3. **"past a cut, at a family, at a union or an assembly with a body of this document's, and at a split's half"**: incomplete, see N4.

## Style (new)

- **Two answers to one question remain** (Q1, likely). `names/select.rs:1182` and `names/placed.rs` `left_out` each decide "is only the mark missing?". They now differ on inner marks: the pattern takes them off one at a time, the name does not.
- **Five types called `Reached`** (Q1, unsure): `edit.rs:2210`, `eval/mod.rs:2315`, `eval/parts.rs:1503`, `mate/reach.rs:317`, `repetition.rs:28`. The first two are both about a pick's path.
- **Lines left unwrapped by the edits** (sure): `crates/editor-core/README.md:343`, `names/successor.rs:99`, and the test file at `:2999`.

## Not checked

- Clippy, the fast and slow sets, the Python suite, the tour, and the least-ε and interval sets. I left those to the author's runs, as you asked.
- The two re-recorded digests, and the cost after the merge.
- The mate on an unmarked face, and the panic at three cuts. Both are on the body's list.
- Take-over, a part's update, and the viewer.
- One of my oracle's respelling runs, where the host's first edits are the two-part assembly's, gave no totals I could use. The runs with the three-deep part's edits did.

Nothing was pushed or commented. Wall time about 2 h 50, much of it building. The new probes are in `/root/.local/share/cad-work/rev11250/probe/rows.rs`: `a_path_that_enters_a_part_past_its_first_step` (N1), `an_old_name_of_an_edge_that_the_part_shortened` (N2), `what_is_left_out_is_found_wherever_it_denotes` (N3), `a_pattern_at_a_sum_of_copies_alone` (N4) and `a_kept_path_through_a_read_that_goes` (N5). The mutants are in `mut2.py`, one directory up.
