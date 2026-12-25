# Review: PR 10961 at 14bc8ce03, against f56da9d33

**Verdict: NOT-MERGEABLE-AS-IS.** Two ways to get a selection that silently resolves to another entity, the wrong answer this unit exists to prevent, and a fast-set row that is red on this head. Everything else I threw at it held or refused. The hosted gate has not run on this head: the PR is a draft, and every test, lint and Python job reads *skipped* under a green `gate ok`.

## MAJOR

**M1. Past a union or an intersect, a selection of a divided edge resolves to one half of it.** `crates/editor-core/src/names/table.rs:897` (`denotes`, its fallback `by_line`). *Demonstrated.*
- Plate, a cut `c1`, `U = union(c1, a block apart)`. Select the front top edge at `U` and fillet it. Upstream of `c1`, put a slot across that edge and a fillet of the front-left upright.
- At `c1` the name denotes nothing (the record: two stretches). At `U` it resolves to `7..12`, one of the two, and the fillet above builds on that half. The same with an intersect, and with a chamfer. With an assemble, or the slot alone, it refuses.
- Cause, checked by turning the fallback off (it then refuses): the gatherer drops the record, and the line shows one row because the blend named the other stretch `BandCut`.
- README N4 (`names/README.md:442`) says the line "cannot stand in for the record" for this very reason, and eight lines on says it does past a gatherer. The PR body gives both facts and not what follows. The suite counts the case as expected (`names_pass_through_what_continues.rs:498`, `hidden`).
- It breaks N1 ("divided … does not resolve") and claims 2 and 3. On main `resolve` is a lookup and nothing else, so it refuses (read; the slot alone run). By inspection, a stretch held in a longer edge that is named from its two faces goes the same way.

**M2. A cut of a picked piece of a nested part marks the names with the inner instance, an id of the part's document.** `crates/editor-core/src/eval/wire.rs:4707`, `bare = piece.table.bare().or(bare)`. *Demonstrated.*
- A part whose product is `⊔(an instance of an inner part, a block)`, instanced here; pick the first piece and cut it. All 26 names the cut passes on read `Copy(of)` at the inner instance's id, which is no node here, or is another one where the documents share their first edits. Without the pick all 52 are at this document's instance, as N1 says.
- The mark no longer says which copy. Two instances `a` and `b` of that part: select an edge on the cut of `a`'s piece, fillet it, re-point the cut to `b`'s piece. The selection resolves on `b` and the fillet stands. It does the same re-pointed to the host's own instance of the inner part, where the ids collide.
- On main both re-points refuse (run on the base), so this is a silent regression. Read as a whole instance, `a` to `b` now refuses, which is better than main.
- Cause checked: with the two operands swapped both re-points refuse. An inline of `a` then loses the selection (`Vanished`), which it kept before, so a repair reaches further than this line.
- The comment above the line states the other intent ("as the copy is"). No row picks a piece of a nested part.

**M3. Two segments share a content-key tag, and the row that says so is red.** `crates/editor-core/src/eval/mod.rs:10849` and `:10882`: `S::PastStrut => 65`, `S::Copy => 65`. *Demonstrated:* `eval::tag_vocabulary_tests::seg_content_tags_are_injective` panics, "Copy and PastStrut share content-key tag 65".
- Each was right alone; the merge of main joined them. The comment above the table says what is at stake: two names that hash alike make a content key serve one node's cached geometry for another's. The payloads differ (a strut's id, a name), so I know of no pair that collides.
- It is in the default set, and the body says that nothing is red but its list. A gate run would have stopped it.

## MINOR

**m1. What carries the record of a shortened edge is untested.** README N4: "a copy, a mirror, a draft, a split and a family carry it". I planted a drop at each of the ten places that carry it: split, copy, family member, assemble, a gatherer's member view, lone member, cut of a `⊔`, conventional-vertex rename, projection, the marking table. The whole new suite stays green under every one. The code is right: my row (T7 below) reads the edge past a placement, a mirror, a draft, a split and a pick, and goes red for the split, copy and projection drops.

**m2. Nor does any row need the line fallback.** Turned off, the new suite is green. So no row reads a shortened edge past a gatherer, where M1 is.

**m3. "Each has a row that was red" does not hold for `ReadIn::within`** (`doc.rs`, `None if level.piece && instance()`). With that arm gone, the new suite, `a_copys_entity…`, `takeover_door`, the word rows, `remap_reorders` and `m4_pr7` pass. The words' half and `keyed_by` do go red.

**m4. Inline of a name that cites a marked name, and inline of a part whose product is itself a copy, have no row that sees the mark** (`refactor.rs:2849`, `:5724`). Both changes survive the new suite, `a_copys_entity…`, `takeover_door` and every row matching `inline` or `asm_`. Head is right on both (T8 run).

**m5. The control "an assembly takes the new version" has no row.** The work item lists it as run on the branch and failing before; nothing in the new suite calls `UpdateReference`. It holds: with a hole put in early in the part, both my fillets stand on the new version, one selected at the instance and one past a cut (T9 run).

## NOTE

- **The split that both made** refuses for me with `Naming(Unnamed { Face })`, on head and on base alike, and not the `Naming(Duplicate)` that the body and the work item state. My recipe: the part is the lower half at x = 6, the host's split re-pointed at x = 3. Loud, and not new.
- **Reds not in the body's list**: `m10_di_dual_corpus::at_rest_census_verdicts_match_f64_at_interval` (`loft_prism`, pinned to disagree, now agrees) and three `m10_bulge_interval` nominal rows. Both are filed in `work/green`. I did not run them on the base, so I do not say whose they are.
- **The work item closes with its second "done when" unmet**: naming costs in proportion to "what the cut changed". It is linear in the body. The body says what is left and files it, and does not say that this was the bar.
- The body's example of the tour names (`node 1627 (the cut)`, `read 18`, `node 17`) is stale: in the file the cut is 1629, the read 20, the blank 19.
- 17 of the suite's 22 rows are outside the default set, so an ordinary PR's gate runs five.
- An old document's refusal blames "node …'s definition differs". Nothing in the recipe differs; the format does.

## How each claim fared

| # | | evidence |
|---|---|---|
| 1 | held | 190 random recipes and 335 edits: no name on two entities, no duplicate. `xs[0]` against `xs[1]`, one tool twice, coplanar tools |
| 2 | **false** | M1, M2. Else held. My oracle replays each recipe on a grid of unit cells and labels each facet by the cut and tool that made it, reading no name. 56,120 selections resolved right and 17,314 to nothing; it flagged 4, each the same face or edge, whose coplanar makers traded order. Planted with a wrong seat it flags 6. It did not find M1 or M2, which came from hand-made recipes |
| 3 | **false** past a gatherer (M1) | right through a placement, mirror, draft, split and pick (T7) |
| 4 | **false** for a pick of a nested part (M2) | else once, right at inline, plain and nested |
| 5 | held | by its row and a mutant (`feeds` through a cut: red); no probe of my own |
| 6 | held as far as run | blame moved off the operation: 5 rows red. Leaving the passing operations out of the path: no row red |
| 7 | held | 23 of 35 corpus name digests are unmoved, every union-only document among them |
| 8 | held for the tour die | my own strip of the old file's 33 + 21 wrappers gives the new one, but for minted digests. The digest rows I ran are green; the kite moat is red, as the body says |
| 9 | held | main's tour die, loaded here: the first fillet refuses and names the edge |
| 10 | held | Python suite 1,151 run, OK, 2 skipped; `.pyi` and GUIDE read |
| 11 | **not met** | m1 to m4, and M3 is a row that is red without a mutant |
| 12 | **not checked** | see below |

**Mutants.** 49 planted. 21 go red: tool's seat continued, mark dropped, split's names marked, ties passed as one, line for record, longer edge taken (two ways), stale record (two ways), a blend's remnant missing, paint, the bare record lost at a pick, split, draft or placement, split's re-mark, blame, cascade, words, the pieces' key, `keyed_by`. Survivors that matter: m1 to m4, and an entry missing for a joined edge or an edge set, for a shell's seam pieces, the kept edge of a join, a tie's candidate rows, `brings_up` past a split, `passed_on` past a cut, the diagnosis path, and the bare record on a wrapped piece. One is equivalent. Three more (`successor.rs` twice, `emit_union.rs`'s re-key) may be held by the crate's unit tests, which I did not run under a mutant.

## Ratings

- **Idiom and structure: 3.** The seat, the record and `VerbatimEdge::Continued` are clean ideas. The interim `Bare`/`PlacedPart` runs through six files, and M2 is its price.
- **Test quality: 3.** `every_name_passed_on_in_the_corpus_is_its_makers` is a real oracle, and the twelve pairs are good. But the record's carriage is unguarded, and the row that saw M1's shape counts it as fine.
- **Honesty of docs and comments: 4.** Gaps, reds and what was not run are stated. Against it: N4 contradicts itself at M1, and m3.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Not Q8. The first three matter most.

1. **Q4, sure.** `doc.rs`, `passed_on`: the doc lists placement, split, mirror and draft "to the first node that mints its own names". The walk now goes on through a cut, blend and shell, which mint names. The class is prose about what passes names on that was not swept.
2. **Q4, sure.** `eval/wire.rs:4959`: "each seat's entities named by its read". `from`'s are not any more. `:4883` says a subtract's kept body is keyed by its read, and `names/emit_union.rs:11` that every operand of every step enters wrapped; a cut's `from` enters under `FOLD_KEPT`.
3. **Q1, sure.** `doc.rs`: `passed_on` and `passing_reads` are two walks down one path, "by read". One steps by `read_operation`, the other by `through_sources`. Two walks that must agree are how a mark gets read one way and written another.
4. **Q1, likely.** "Is this node a `Continued` edge" is written out in `resolve/mod.rs:1582`, `doc.rs:1682` and `doc.rs:3706`, and matched again in `passed_on` and `brings_up`.
5. **Q1, likely.** `emit_blend.rs` and `emit_shell.rs` hold the same tail: `kept_edges`, body row, retired sets, `u.passed()`, `keep_left`. This PR edits both copies in step.
6. **Q2, likely.** `emit_union`, `name_member`, `name_copy`, `finish` and `reindex` must each remember `carry_left` and `holding`. Nothing but care makes a table builder carry them, and M1 and m1 are that.
7. **Q7, unsure.** `denotes` answers from three sources in turn, and its caller cannot tell which spoke. The line's answer is weaker than the record's.
8. **Q2, unsure.** Comments that tell the change's story ("Re-pinned: a cut and a blend pass on …") in `seat4`, `seat7` and `m4_pr4_ci` will be read long after it.
9. **Q6, sure.** The callgrind figures have no row or ceiling, so the square growth could come back unseen.

## What I ran, and what I could not

- **Ran at head:** clippy `--all-features --all-targets -D warnings` on `editor-core`, `viewer` and `pncad`, clean but for my own probe; the Python suite; the new suite and the slow rows on copies, resolution, take-over, member reads, words, inline, assemblies and splits (green but for the reds in the notes).
- **Fast sets, in part.** One 25-minute hold got through 572 of the 6,766 rows of the three crates, all 535 of `editor-core`'s unit tests among them: M3 is the only red. That build held the one-line swap of M2, which I had in the tree by mistake. I then ran that build's other test binaries alone: `pncad` 104 of 104; `viewer` 888 rows passed and none failed when I stopped it at 25 minutes, of about 1,690.
- **Rows around names**, by module (digests, selections, seats, emitters, the split and union pinches, assemblies): 532 pass, and one fails, the kite moat that the body lists.
- **Not run:** the numbers. `editor-core` at release did not compile here inside the 25 minutes of one hold, three times over (once an LLVM stack overflow at the default stack), so claim 12 is open. Also not run: the demo tour, and ε other than the default.
- **A trap for whoever repeats this:** with one target directory, cargo took the base's `editor-core` for the head's until I touched the sources. My head figures are from after that, or from binaries copied before.

## Rows worth keeping (built on the suite's `Run`; full code in `/home/user/lanes/names-lane/probe/mine.rs`)

```rust
// M1. Wanted: None at `u`, and the fillet above refuses.
let c1 = run.cut(&[run.tool(9.0, 2.0, 0.2)]);
let u = run.insert(Node::Union { members: Bodies::spelled(vec![read(c1), read(far)]) });
let front = one_on(&eval(&run.doc), u, EntityKind::Edge, TOP_FRONT);
run.cut_of(run.plate, &[slot /* x 5..7, across the edge */]);
let last = run.fillet(&upright);
run.repoint(c1, last);
assert_eq!(denotes(&run, &eval(&run.doc), u, &front), None);

// M2. `mid` = ⊔(instance of inner, block); a, b its instances. Wanted: None.
let of = |i| BodyRead::plain(Operand::pick(Operand::Node(i), vec![piece]));
let cut = run.insert(Node::Subtract { from: of(a), tool });
let edge = one_on(&ev, cut, EntityKind::Edge, TOP_FRONT);
// re-point `cut`'s From to b's piece, then: denotes(cut, &edge) == None

// T7. Red when a table builder forgets the record.
for op in [placement, mirror, draft, split, pick] {
    // plate, a cut, a fillet of FRONT_LEFT, `op`, a cut: the front edge's own name
    // still denotes what the fillet left of it.
}
```
