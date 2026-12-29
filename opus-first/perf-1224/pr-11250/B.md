Review of PR 11250: an instance marks the names of its own copy. Frozen head 8c8a8cea55 against merge base cf201157aa.

**Verdict: NOT-MERGEABLE-AS-IS**, for one regression (MAJOR 1). It is silent, it is new in this PR, and its cure is a few lines. With that cured and a row for it, I would say APPROVE-WITH-FIXES. The design is right, and on every other path I tried it does what it says.

The strongest evidence for the PR is my own oracle. It uses random recipes and compares geometry and copy, reading names only to look them up. **Main carries 2,718 selections over in silence to another copy, piece or body in 30 seeds. The head carries 0 in 60 seeds** (about 185,000 resolutions checked). Those 60 seeds did not generate the shape in MAJOR 1.

## Findings

**MAJOR 1: a picked piece that is itself an assembly loses the instance's mark at the next cut. New in this PR. Demonstrated.**
- **Where:** `crates/editor-core/src/eval/wire.rs:4999` (`pick_of`). The picked table gets the holders' marks (`reached.names()`). The carry handed on is the piece's own, so its `Pieces::marks` lack them. A cut distributes over `carry.pieces` and spells from there.
- **Recipe:** part Q assembles two copies of part P, and P is itself an assembly. The host instances Q, picks one of the two (a path of one step), and cuts it, directly or through a `Place`.
- **Result:** 116 of 125 names have no mark of the host's instance. They are headed at a node of Q's.
  - The host has not minted that id: 16 of the cut's 24 faces refuse in the unedited document. On main all 24 resolve.
  - The host has minted it (its first edits are the part's): re-pointing the cut to the same piece of the *other* copy **carries 16 faces over in silence** (z 0.5 becomes 0.7). On main those 16 refuse.
- **Same fault through a split:** split out `{instance of an assembled part, its Place}` below a cut. The split succeeds and strands 16 of 24 paints (32 of 48 one level deeper). On main that split refused.
- **Same fault where a part's product is a placed pick of an assembled piece:** 124 of 125 names wrong past the host's cut.
- `product.rs:1691` (`gather_pick`) hands on `&amp;piece.carry` in the same way (by inspection).
- **Cure tried:** append the marks of `Reached::holders`, innermost first, to `carry.pieces.marks` in `pick_of`. All of the cases above come right, and 321 of the PR's own rows stay green.

**MAJOR 2: an intersect over a copy of an assembled part carries over to another copy in silence. On main too, so it does not block. Demonstrated.**
- `Intersect { copy A, tool }` re-pointed to copy B: 4 faces resolve to B's, whole or picked, whatever ids the host has.
- The names are `From { part's read, of: bare part name }`, with no mark at all.
- The PR body says "Two copies of one part have no name in common". That is false here.
- The row `work/refs/a-boolean-over-a-copy-of-an-assembled-part-spells-the-parts-read.md` mentions intersects, but not that they are silent. README N1 has no *Not yet* for it. Both should say so, and P2 looks low.

**MINOR 3: a legal recipe panics the evaluator. On main too. Demonstrated.**
- Three successive cuts through a whole copy of Q reach `product.rs:2288`, `unreachable!("... carried a name twice")`.
- At two cuts, 8 names are ties. Same cause as the row above: walls keyed by the innermost bare read, which both inner copies share.
- Claim 2 ("where two would, it refuses and says so") does not hold here. No row that I found covers the panic.

**MINOR 4: the inline fix is partial, and the body says more. Demonstrated.** The body says an inline refused "wherever a placement copies a piece picked out of it", as fixed. What is left:
- (a) A **named** source over a pick still refuses with "this is a kernel defect". `refactor.rs:5604` filters named ones out.
- (b) The instance moved by a `Place`, and a piece picked out of that, refuses as a kernel defect too, for every reader.
- (c) A pick two parts deep: the inline **succeeds**, and the document then refuses "names no piece at step 2 of its path". `host_path` (`refactor.rs:5344`) maps *every* step through the part's `read_map`. A deeper step is in an inner part's ids, which can equal one of the part's. This is the id confusion the PR removes from names, still there in pick paths.
- (a) and (b) are the same on main, and so is (c) for a cut. For a family, main refused the inline, and the head now hands back a broken document.

**MINOR 5: the "does not say that it is on X's copy" refusal covers one shape. Demonstrated.** `resolve/mod.rs:364` puts back one mark, at a body that comes straight up from the instance. I stripped the marks from every name in the tables of four kinds of part, read seven ways.
- None resolves to anything, which is the important half.
- A plain part at the instance or a placement: all 50 names get the right sentence and the offer.
- A part in a part: 50 of 76 names (152 of 152 two deep) say the node "was never minted by this document", with no offer. Where the ids are alike, the host's own node is blamed.
- Past a `⊔` or a union, and on a split's pieces: a cascade, or "changed" at the host's node.
- The PR body and README state this without a limit.

**MINOR 6: two mutants survive the 321 rows I ran them against** (the PR's file and 14 related files, not the whole suite). Demonstrated.
- `eval/mod.rs:2261`: `Pieces::spelled` leaving the marks off where `by` is `None`, which is a part whose product is a cut `⊔`. My oracle catches it: 1,168 silent carry-overs in 10 seeds.
- `resolve/mod.rs:3276`: `embedded` walking on into the part's ids. No row would notice a diagnosis that reads them.

**NOTE 7:** at the edit door, a mate written on an unmarked face says "refers to a node that is not live". It does not say what is missing (Python, demonstrated).

**NOTE 8:** `Union` over a copy, then a split of the copy, refuses `NameStraddlesCut` in every recipe I tried. I did not compare this with main.

## The claims

| # | Outcome | Evidence |
|---|---|---|
| 1 | **Fails** at MAJOR 1 and 2, holds elsewhere | A checker reading the wire form of 23,199 names against the documents found 0 wrong, up to three parts deep |
| 2 | **Fails** (MINOR 3, ties and a panic) | The two recipes in the item build; their row is green, and red under my mutant |
| 3 | **Fails** at MAJOR 1 and 2, holds elsewhere | 60 seeds: insert, delete, swap, re-point to another copy, to a piece, to the host's own body, and the part's next version, through placement, mirror, split, union, family and fillet. Draft not in my oracle |
| 4 | Holds for names, except under MAJOR 1 and 2. Fails for pick paths (MINOR 4c) | Mutant "walk does not stop": 65 rows red |
| 5 | Mostly holds | Split and put back: 1,407 of 1,407 paints kept. A split alone: 64 lost, all MAJOR 1. Kept-instance mates recorded: 4 rows red under my mutant |
| 6 | Partly | MINOR 5. I saw no re-pointing without an explicit step |
| 7 | Holds | 12 patterns at 6 kinds of read on 4 kinds of part: no false refusal, no missing one. The message is clear in Python |
| 8 | Holds that none resolves; the reason is often wrong (MINOR 5) | The [versioning] reading is right (DESIGN.md, "Versioning starts with the first released file"): unknown vocabulary refuses, no migration is owed |
| 9 | Not falsified | No digest re-derived. The `product.rs` half fix is right for both halves; the revert mutant turns its row red |
| 10 | Holds, bar the stale texts under Style | |
| 11 | 16 of 18 mutants die in the rows | Survivors in MINOR 6. Killed: dropped, doubled, on own names, a piece read without its mark, wrong `by_holder`, left inside `Member`, walk not stopping, refusals off, crossing not recorded, inline seat off, and others |
| 12 | **Cost not measured** | Names grow by one mark a level; a copy's table keeps its row count |

**Correction to the brief:** a tool's walls carry no copy in their name, by N1. So a name made only of a tool's walls and a split's plane does carry over between copies on the same carrier. My oracle first counted those as faults, and I took that out.

## Ratings
- **Idiom and structure: 4.** One writer (`entered_part`), one segment and one stop in `SegRewrite::marked` replace five types. The marks live in two places, the table and `Pieces::marks`, and MAJOR 1 is the two disagreeing.
- **Test quality: 4.** Rows are named for behaviour, with premises asserted, and 16 of 18 mutants die. No row picks a piece that is itself an assembly.
- **Honesty of docs and comments: 3.** The body is unusually open about reds and what was not run. Three sentences claim too much (MAJOR 2, MINOR 4 and 5).

## Deviations not reported by the PR
- "Done when nothing on that list is so any more": the pick and `⊔` item is closed for one shape only (MAJOR 1).
- The named-source case is filtered out in code and not mentioned (MINOR 4a).

## Style
Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 only for `refactor.rs` and `eval/`. The first two matter most.
- **Q7, likely.** `eval/mod.rs` `Pieces::marks`, `Reached`, `pick_of` and `gather_pick`: that a carry taken out of its holder must also take the holder's marks is held by a doc comment ("A piece's own pieces say theirs, against the piece"). A type that hands out table and carry together would have made MAJOR 1 impossible. Look at every reader of `piece.carry`.
- **Q1, sure.** `refactor.rs:5344` (`host_path`) and `part_path` in `split` both map a path step with `unwrap_or(*var)`. "Not in my map, so another document's" is the inference this PR deletes for names.
- **Q1, sure.** `names/successor.rs`: `recarried` is now `recarried_by` with the same arguments, a leftover of the dropped parameter.
- **Q4, sure.** `tests/edit_instance_crossing_names.rs:79` still says an instance's copy carries its part's names verbatim and that they are no names of this document. That is now false, and it is the stated reason those rows avoid such an `outer`.
- **Q4, likely.** `tests/fixture/resolver.rs`, the doc of `in_part`, still says "names verbatim". `edit.rs`, the doc of `body_went`, reasons from "a copy carries its source's names". I would look for the class under "verbatim".
- **Q5, unsure.** `CarriedAs::OfPart` is documented "Copied by the node that marks it", written for the old general `Copy`. It is now the one arm that means "stop, another document's ids".
- **Q2, unsure.** `SiteSpeaker` keeps a `Site` that nothing reads, with a comment pointing at a row. It is scheduled, so I only note it.
- **Q7, unsure.** `.expect("a pattern that can match here")` is pasted about 50 times across demos and tests. One helper would do.
- **Q2, sure, trivial.** `refactor.rs`, "A selection's name, remapped. A name's `Member` indices…" is an unwrapped line left from the edit.

## What I ran
- Fast sets of editor-core, viewer and pncad: 5,646 of 5,646. Clippy with `-D warnings`, all features and targets, on the three: clean.
- Slow and fast editor-core rows on names, selections, resolution, instances, assemblies, mates, splits and unions: 2,302 of 2,315. **I ran the 13 reds on the merge base, and all 13 are red there too.**
- Python suite: 1,175, 2 skipped. A user script over the guide's bench scene.
- **Not run:** the demo tour, the viewer by hand, the least-ε and interval sets, instruction and heap counts.
- Mutants ran by an environment switch in one build. My worktrees are removed. Nothing was pushed or posted.
- **A slip:** one over-broad `pkill` of mine was refused by the permission layer and did nothing. After that I stopped only processes of my own, by id.
- **Wall time:** about 5 hours over two sittings (26 and 29 December), much of it waiting for the build slot.

## Probe worth keeping
The whole file is `rev_oracle.rs`: `oracle`, `picked_assembly`, `split_under`, `inline_picks`, `inline_named`, `dup3`, `old_names`, `asking`. It mounts `blocks`, `corpus` and `fixture`. For MAJOR 1:
```rust
// P = ⊔(own plate, a placed copy of a plain part); Q = ⊔(P, P moved up 9), producing it.
let (doc, a) = fixture::insert(doc, fixture::mated_instance(q));
let (doc, b) = fixture::insert(doc, fixture::mated_instance(q));
let (doc, b) = in_world(doc, b, &amp;Frame::translation([0.4, 0.3, 0.2]), tol);
let pick = |of| Operand::pick(Operand::Node(of), vec![first_p_in_q]); // one step: an assembly
let (doc, c) = fixture::insert(doc, Node::Subtract { from: BodyRead::plain(pick(a)), tool });
// 1. every name of the copy in c's table is under OfPart at `a`;
// 2. every face of c's table resolves at c;
// 3. re-point `from` to pick(b): no face marked for `a` resolves. Run it also with the
//    host's first edits equal to Q's (plate, then an instance of P): that is the silent case.
```
