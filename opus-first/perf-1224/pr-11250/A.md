Review of PR 11250: frozen head 8c8a8cea55 against merge base cf201157aa.

**Verdict: NOT-MERGEABLE-AS-IS.** There is one silent regression, M1. The cause is one place and a small fix cures it. With that fix and a row for it, I would call this APPROVE-WITH-FIXES: the design holds everywhere else I looked.

## MAJOR

**M1. A piece that is itself an assembly, picked out of a copy, loses the outer instance's mark at the next operation.** `eval/wire.rs:4999` (`pick_of`). Demonstrated.
- `pick_of` marks the picked piece's own table (`Reached::names`). It hands on `piece.carry.pieces` with only the marks of the instances inside the piece.
- Whatever then reads those pieces (a cut, or a pick out of a placement of the pick) spells them without this document's instance, at a node id of the part's.
- Recipe: P2 = `⊔` of parts; P3 = `⊔`[instance of P2, box]; the host holds two instances of P3, picks P2's piece out of the first, and cuts it.

| What I did to it | Merge base | Head |
|---|---|---|
| Hand the cut the other copy's piece; host's first edits equal to P3's | 0 of 142 names carry over | **142 of 142 carry over in silence** |
| The same, no shared ids | 0 carry over | 16 carry over; 60 edges past the cut cannot be selected at all (`DeclareNamesMissingNode`) |
| Place the pick, then pick a piece out of that, for each copy | not run | 50 of 50 names equal between the two copies |

- This falsifies claims 1, 3 and 4. The random oracle found it on its own too (24 selections resolving to the other copy).
- Fix I ran: after `copied(..)`, `Arc::make_mut(pieces).marks.extend(&lt;holders' marks, innermost first&gt;)`. All of the above goes to 0, and 294 of 294 of the names, instance, split and take-over rows I ran stay green.
- `Piece.table`, `Pieces.marks` and `Reached.holders` each hold a part of one fact, which is how it got lost.

## MINOR

1. **An intersect of a copy of an assembled part has no instance mark on any name.** Demonstrated. Moving it from one copy to another carries all 122 (148 deep) names over in silence, and 59 of its edges, once selected, give a document that `persist::save` refuses. The merge base does the same. `work/refs/a-boolean-over-a-copy-…` has it in half a sentence. The PR body speaks only of what a boolean "makes", and says the instance marks "every name of its copy". The save failure (8 edges at a cut too) is in none of the texts I read. P2 looks low for it.
2. **A pattern without the mark can answer with part of the truth, in silence.** `names/select.rs:1137`. Demonstrated. `From/Cap` at a `⊔` or union of [copy, own box] gave 4 names on the merge base and gives 2 now: the copy's caps are gone, without a word. `Lateral` at a split half of a copy went from 1 to 0. `unmarked` runs only when nothing matches and every name is marked. The body names "past a cut, or at a family or a union" as empty, not a split half, and never a partial answer.
3. **The wrong reason, and another entity offered.** `resolve/mod.rs:364`. Demonstrated. The host's own extrude rim is selected through a placement, which is then re-pointed to a copy of a part that minted the same id. The refusal says "the name does not say that it is on X's copy" and offers X's rim. The name was the host's; the edit's own notice says so correctly. 990 such refusals in the random run. Nothing is bound without a step.
4. **An old bare name is not always told so.** Demonstrated. At a pick out of a placed `⊔` it says "was never minted by this document", or "definition differs", with no offer. At a `⊔`, a union and a split's pieces it gives a cascade or "definition differs". The body says that a selection on a placed part refuses with the new sentence and an offer.
5. **`split` now accepts names that derive from both sides of the cut, and the PR does not say so.** `refactor.rs`, `crosses`/`kept_key`. Demonstrated: names that the merge base refuses ("derives from both sides…") now cross, and rightly (610 of 610 resolve to what was picked). Stale: `refactor.rs:150-152`, `:1298`, and the refusal's own words.
6. **A recorded crossing has a cost that is not stated.** Demonstrated. After a split that records a kept instance's face, splitting the new instance out alone refuses (`PartNameReachesRemainder`). The merge base accepts it.
7. **No row cuts a whole copy of an assembled part and looks at its marks.** My mutant that drops the holder's mark in `Pieces::spelled` passes 311 of 311 rows across my two subsets. A row for M1 should cover this too.

## NOTE

- An inline of a copy of an assembled part under a cut loses what the cut made: 23 of 763 selections, all over assembled copies. It is loud at the next evaluation; the inline itself returns `Ok`. The open work/refs item covers it.
- An edge tie at a union (`MemberEdgeTied`) turned up at two seeds. It is on the merge base too.
- The hosted "gate ok" on this commit is no run: every job was skipped, since the PR is a draft.
- DESIGN has no `[versioning]` clause tag. The rule is the "Versioning starts with the first released file" bullet, near line 2604.

## The claims

1. **False**: M1, MINOR 1. Otherwise right for 8 operations over plain, nested, assembled, deep and picked copies.
2. **Held.** No `Duplicate` or `Unnamed` in the random recipes; both recipes of the item build. M1 gives one name to two copies' entities across an edit, not within one table.
3. **False for M1 and the intersect.** Elsewhere every re-pointing of one copy to the other refused: move, mirror, cut, split, union, `⊔` and family, over plain, nested, assembled and picked reads. The merge base carried over in silence at four of those eight, so the oracle can see it.
4. **Held for the walks**; broken by M1's spelling and by MINOR 3.
5. **Held for split, and split then inline**: 0 resolved to anything else, and none was lost. Inline: 740 same, 23 lost (NOTE). I did not test take-over, a part's update or delete beyond existing rows. The refused inline of a picked piece is fixed.
6. **Partly**: MINOR 3 and 4. No silent re-pointing.
7. **Partly**: it refuses rightly at the instance, a placement, a mirror and a pick. MINOR 2 is the hole. Python and the viewer: by inspection only.
8. **Held, but for the wording (MINOR 4).** Old files open and nothing resolved to something else. The old word `Copy` does not load, as DESIGN says.
9. **`product.rs` is right for 7 product shapes**: upper, lower, both, one half moved, mirrored lower, family, and a half of a half. I did not re-derive the two digests or compare bodies.
10. **Held**, apart from the stale texts listed here.
11. **Partly.** Red as they should be: vertices left bare (12 rows), a piece without its mark (6), inner marks doubled, marks in the wrong order, the lower-half fix undone, inline leaving an inner mark (4). Surviving: MINOR 7, and `split`'s `base` taking the whole path (311 rows green; my own check of that one timed out, so it may be equivalent). 17 further mutants written and not run, among them the walk that does not stop.
12. **Held.** One evaluation of 8 copies up to three deep, by callgrind on a debug build: +0.10% instructions. Row counts are equal. Heap, and a part with many faces, not measured.

## Ratings

- **Idiom and structure: 4.** The mark is written once and a whole layer of inference goes. The marks of nested pieces are held in three places, and that is M1.
- **Test quality: 3.** Good rows for the item's list, each saying what breaks it, and most mutants die. The cut of an assembled copy is missing, and M1 lives there.
- **Honesty of docs and comments: 3.** Candid in most things. MINOR 1, 2, 4, 5 and 6 are each something the body leaves out or overstates.

## Style

Exercised: Q1, Q2, Q3, Q4, Q6, Q7. Q5 and Q8 in part. The first two matter most.
- **"Are these names an instance's?" is asked in two ways** (Q1, sure). `names/select.rs:1137` reads the table; `resolve/mod.rs:364` walks the recipe and wants an instance at its end. They disagree at a pick out of a `⊔`, which is MINOR 4.
- **`PlacedPart` is public and neither of its methods is** (Q7, sure). `names/placed.rs:24-60`. So `OfPart` is composed by hand in `demos/tour/src/assembly.rs:238`, `crates/pncad/tests/all.rs:3330` and `tests/fixture/mod.rs:4660`, and any Rust user has to do the same.
- **Comments left from the old scheme** (Q4, sure). `emit_union.rs:181` "The cut put a placed part's mark on already": the instance did. `emit_union.rs:285` "As in [`member_view`]" points at a comment this PR deleted. `attribute.rs:109` "Copied by the node that marks it" now sits on `OfPart`. `emit.rs`, `name_copy`: "an instance's copy keeps every name of its source". Look for more around `made_from`.
- **`.expect("a pattern that can match here")`, 53 lines** (Q7, likely). `select` returning `Result` costs every caller that has no instance.
- **`SiteSpeaker` keeps a place that nothing reads** (Q6, sure), scheduled in work/refs. Fine, but some 350 call sites now state something with no meaning.
- **`through_part` / `entered(.., by_holder: bool)`** (Q7, unsure). `eval/carry.rs:183`. The flag is the whole rule, and it reads as an option.

## What I ran

- **Clippy**, `-D warnings`, `--all-features`, on the three crates: clean. I used `--lib --bins --examples --test all`, not `--all-targets`, since my probe was a target there.
- **Fast sets of the three:** 6,770 of 6,790. Of the 20 red, 16 are red on the merge base too, run there with the same set (14 one kernel assertion, `topo/src/surgery.rs:387`; 2 want a graphics device). The other 4 are `gpu::tests` with no adapter here.
- **Slow rows:** stopped at 536 of 2,216, none red. Apart from that, 25 suites on names, instances, assemblies, mates, splits, unions and take-over ran whole, slow rows included: 412 of 412.
- **My oracle** tells each face, edge and vertex by the coordinates of its planes, against a model of the recipe. Random chains of 1 to 4 operations over 8 kinds of read, then 1 or 2 edits. Some 400 random recipes completed before time limits, 5 edited forms each, plus exhaustive copy-against-copy tables.
- **Not run:** the Python suite, the tour, the least-ε and interval sets.
- **Wall time:** about 40 minutes on 26 December and 3 h 30 on the 29th, much of it waiting for the build slot. Nothing pushed, no comment made.

**Probe worth keeping**, in the probe directory: `oracle.rs` (`a_reader_handed_the_other_copy`, with `CLASH3=1` for M1; `marks_under_every_operation`; `selections_follow_what_was_picked`) and `rows.rs` (`a_pick_out_of_a_placed_pick`, `a_split_and_an_inline_respell_to_what_was_picked`). The fix as run is `FIX` in `mut.py`, one directory up. The core of the M1 row:

```rust
// t: an instance of P3; deep: P3's read of its instance of P2; near: P2's read of a piece
let piece = |t| Operand::pick(Operand::Node(t), vec![deep]);
let cut = insert(Node::Subtract { from: BodyRead::plain(piece(t0)), tool });
// every name in cut's table that has a mark has t0's outermost; then
set(cut, OperandSlot::From, piece(t1)); // each name selected before has to refuse
```
