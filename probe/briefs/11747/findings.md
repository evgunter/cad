# Review of PR 11747 at 0268c758734 (base fe830636ebd)

**Verdict: NOT-MERGEABLE-AS-IS.** There is one MAJOR, demonstrated and with its cause confirmed. Otherwise the unit stands up well. Over 128,232 operations compared at base and head, no wrong volume and no wrong substituted name turned up, and 954 refused operations now build.

Probes are commits 5319bd17054 and **9a84b7de57d** on the detached head of `/home/user/rv-11747`. Nothing is pushed. They hold `crates/sweep/examples/rv11747.rs`, `crates/editor-core/examples/rv11747_box.rs`, `probe/review-11747/` (generators, documents, shrinker, mutants' patch) and one red row in the PR's own sweep test file.

## MAJOR

**M1. An operation that the base builds is refused: two solids of one body, even at one corner, less the slab they stand on.** DEMONSTRATED, sure. Falsifies claim 1, and claim 4 too.

- **Least document:**
  - One body holds two blocks side by side: `[0,1]×[0,0.6]×[0,0.5]` and `[0.5,1]×[-0.6,0]×[0,0.5]`.
  - The slab is `[-2,2]²×[-0.5,0]`.
  - The base builds blocks ∖ slab at 0.45. The head refuses `SlitFaceGlued { operand: B, gap: TipUnread }`.
- **It hangs on orders.** Of 16 poses (which end is even, which axis, which block is written first), the base builds 16 and the head refuses 8. For `x (0.5,1)/(0,1)`, swapping which block is written first turns it from building to refusing.
- **How often:**

| set | operations | built at base, refused at head |
|---|---|---|
| two boxes, wedges or "houses" on a slab, all spans on a quarter grid, at rest and tilted far off | 3,600 (600 of them body ∖ slab) | 120, all body ∖ slab |
| drawn solids along one line (`line`) | 9,000 | 4 |
| the same, posed (`linepose`) | 9,000 | 17 |

- **The words it refuses with:** mostly `TipUnread`, but also "lies in several corners" and "divides nothing".
- **The operand class is in scope.** It is "one body of two solids, at rest", as in the bolt of the closed P0 row and of the PR's own test. Lumps joined by a union share the corner's point record, and none of those were lost. That is why the author's sets miss it.
- **Cause:** `cut` treats two touches as one by their point *key* (`touch_points`).
  - Two solids' corners at one place have two keys, so two lone vertices are minted there.
  - `part` then breaks one kept edge at the other's far end, which ties the two outlines together. The coincident starts stay unknown to each other: `standing_with` goes by names only.
  - By my reading, `lay` then draws a chord on top of the first one. I did not trace that last step.
- **Confirmed by experiment** (mutant 1 in the patch: touches at exactly one position are one). It cures all 120, all 4 and all 17, builds 52 further operations of the two drawn line sets, and loses nothing on 1,500 `fan` documents.
- **Exact equality is not enough.** Eight in-band poses, with starts 0.3 or 1 ε apart, are also lost at the head, and that experiment does not cure them.
- **Some of these were uncut faces at the base.** The containment fallback recorded the face as uncut and built. Now the cut gets further and meets `TipUnread`, which is no `Limit`, so the whole operation refuses though no body depends on the cut.
- **Red row:** `two_blocks_even_at_one_end_less_the_slab_that_they_stand_on`. It is type-checked. I ran its documents through my example binary, not as a test.

## MINOR

**m1. `ends` of a broken stretch now overstates what the lost face borders.** BY-INSPECTION, likely.
- `finish::discarded` gives a part of a broken edge the whole kept edge's ends.
- `editor-core/src/names/borders.rs` pushes the edge between those ends into `Discard::whole`, documented as "The seams it borders end to end … Every point of one is in its closure". That no longer holds.
- `walls` then joins discards through `seams` and `whole`/`meets`. Two fragments on far parts of one kept edge can count as one obstacle, at corners and wherever lines are not read.
- The comment in `finish.rs` knows it ("two rows with one pair of ends"), but the reader's document was not changed, and no row covers it. I did not build a wrong name from it.

**m2. The rows hold volumes only.** DEMONSTRATED, sure.
- No row checks a name or a discard stretch, though both changed.
- Two mutants pass every one of the rows' `f64` documents and turn drawn operations into refusals:
  - the `unbroken` filter in `finish.rs` removed: `fansecond 256`, `a ∩ b`;
  - two coincident stops in `part` not merged: `line 63` and `line 85`.
- So the author's "each turns at least one red" does not extend to these two lines.

**m3. Seven more conditions have no document.** DEMONSTRATED as survivors, sure; that they are dead is unsure. Each gives output identical to the head over about 27,000 operations and the rows:
- `kept(&o.fe) != kept(&run.fe)` in `part`;
- `!run.across`, and `!o.across`, in `part`;
- all of `standing_with` beyond `copies.of(v)`;
- the `sides` of `Lies::AtCorners` (the "broken on the other side alone" case);
- the `is_line()` filter in `lay`;
- the recomputed `owed.middle` of a part.

The author took out three such conditions for this reason. `standing_with` matters most: it exists for M1's situation and does not reach it.

## Claims

1. **Falsified by M1**, for bodies of several solids only.
   - Fifteen sets: bolts of four shapes with one to three ledges; fans of 3 to 6 corners on slabs with notches and holes; the same tilted and 130 m off; 1 to 100 ε out of line; a second operation on the result; grid boxes; D bolts and disc sectors; arcs in the slab's top beside straight edges; bodies of several solids.
   - 21 operations of the 128,232 went from built to refused. None changed volume or outline.
2. **Stood.**
   - No sum is off: A∩B + A∖B = A, both orders, and the unions.
   - On straight documents, substituted pairs match a sampled overlap of the flush faces. The one new mismatch is in the near-in-line set, and I did not trace it.
   - Of 450 newly built results with another order to compare, 384 have the same outlines. 66 have the same volume and face count. I diffed two: the established order keeps an extra vertex on a straight edge. That is commoner than the body's "two of 163".
   - The at-rest census reads some new bodies `CensusUndecidable`, a class the base has too. None was found bad.
3. **Stood**, apart from m1. Second operations on results lose nothing (`fansecond`, 7,692 operations).
4. **Falsified on the order of solids (M1).** Stood on the join's order:
   - 701 documents in 12 drawn segment orders each never gave another body. Four operations refuse under some orders (`LoopTurn`, in band), and all four are built at the base in its own order. The base run also refuses four; the three I could see are among them.
   - The *number* of fragments per face follows the join's order, on the base as well.
5. **Stood.** 3,888 operations with ends or lines 0.3 to 50 ε off gave no new refusal by `RunOn` or `RunEnd`. The eight lost there are M1's.
6. **Stood.** 17 documents, over ±1e-6 and ±1e-3, with 1 and 16 leaves.
   - The base's output differs only where the base itself refuses, so no certificate is lost.
   - No certificate is contradicted by any of seven members, compared by outcome and by counts of faces, edges and vertices.
   - A bolt's end, a ledge's end and a ledge's height sliding all certify whole in one leaf. A flush wedge passing another's end does not certify, rightly: its in-band members refuse.
7. **Stood** where I looked. Each uncut face is recorded, and bodies built so have the right volume. Uncut results in the two line sets fall from 60 to 10. `DividesNothing` was seen 5 times, two of them among M1's 21.
8. **Mixed: see m2 and m3.** Killed by the rows: `part` without `held`; stops out of order; `Tied` read on the wrong side; `lies` without copies; `back_to` always no and always yes; `whole` not walking back.

## NOTE

- The body's "Built otherwise: 0" is true of outlines and holdings, but some built operations now carry more substituted fragments or other discard rows (174 of 53,466 in six of my sets). The body mentions this only for the ring lane's families. Sure.
- `fallback_fates` carries over `substituted` and `chords` and silently drops `broken`. It looks harmless, since a fallback starts with one piece and so breaks nothing, but nothing says so. Likely.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q7. Q6 lightly, Q8 on `fate.rs` and `borders.rs`. **The ones that matter most are marked \*.**

- **\*Q1. "The same place" is decided four ways in `fate.rs`** (sure): point keys (`touch_points`, `leave`), shared vertex names (`meet`, `ended`, `standing_with`), a decided distance (`part`'s `Sign::Zero`), and `contain`'s placement (`lies`). M1 is where two of them disagree. The class is worth a sweep.
- **Q1. "On this edge" has two readings** (likely). `lies` takes `contain`'s `OnEdge`, while `Run::stands` takes line distance and both ends. A point in band of one need not be in band of the other.
- **Q1. `Run::leaving_inside` and `straight_corner` do the same thing** (sure): parameter on the line, `halves_reach`, `Leaving::halves`. The second `cover-reader` comment even says "as [`straight_corner`]'s reaches".
- **\*Q7. `cut` is 496 lines, 418 before** (sure). It runs at least seven passes whose order matters (collect touches, read and break, mint, settle runs, part, lay and draw, check, corners), held by comments such as "Every touch is placed before any lone vertex is minted". The `Operand::A`/`B` match for body and divisions is written out in nearly every pass.
- **Q7. `touch_points` and `touches` are parallel lists of 4-tuples** joined by linear search, and `placed` carries a `Result` whose `Err` is the ordinary case (sure).
- **Q7. `Laid::over` means nothing where `rest` is `None`** (likely). `free.map(|[p0, p1]| (p0, p1))` only turns an array into a tuple.
- **Q2. `lay` rests on "No two edges of the kept operand cross"** to draw one chord for the remainder (unsure whether it matters). Nothing checks it, and `rehome` leans on the same premise.
- **Q5. `Limit::DividesNothing` speaks as a kernel invariant on the section path** and of outlines and chords to a user (sure). A row exists for the class.
- **Q5. `decision_words` for `RunOn`**: "whether two edges of one solid that lie in a dropped face touch" (sure). The edges are of two solids, "dropped face" is internal, and `back_to` asks it of a vertex against an edge.
- **Q4. `borders.rs`'s doc of `whole`** is stale after this change (likely; m1).
- **Q3.** See m2.

## Run and read

- **Ran:** one sweep example and one editor-core example, each built at base and head; an instrumented head with 19 switchable mutants; `cargo check` of sweep's tests with my row; `work.py lint`, clean.
- **Read only:** the diff, `fate.rs` up to its tests, `discarded`, `fallback_fates`, `borders.rs` in part, and the changed work rows.
- **Not done:**
  - No suite was run, and not the PR's rows as tests: their `f64` documents went through my example, the `Interval` row did not.
  - No `Interval` build of my own outside the drives.
  - I did not re-add the three removed conditions, so that part of claim 8 is open.
  - I did not re-measure the author's tables.
  - Of `DESIGN.md`, `ERROR-DESIGN.md` and the topo README, I did not read the named clauses in full.
- When I last looked, one hosted `probe` run on this head (default ε) had not concluded.

# Decisions of the orchestrator

- **M1: taken, and it blocks.** The cure is Q1's star: *two touches are at one place* is one question with one reader in `fate.rs`, asked by all who ask it today (`touch_points`, `leave`, `meet`, `ended`, `standing_with`, `part`).
  - The principle: a name that the two share is known by structure and nothing is measured; two points without a shared name are asked their distance, decided at the band as `part` asks it. Equal numbers are not the test: the eight in-band poses have to build as well.
  - Which record stands for the place may not hang on which solid was written first.
  - Three points in a row, each in band of the next and the ends clear of each other, have no one answer: say what the cut does with them (a typed refusal is right, a choice by order is not), with a row.
  - Over a box the distance is a reading like any other: decided, or open and handed on. A row at `Interval`.
  - Send me the FORM in a few lines before you build it.
- **The fall to `TipUnread` where no body depends on the cut:** no new fallback in this PR. A `Limit` that hides a refusal would have hidden M1 too. If an operation that the base builds still refuses after the cure, bring me that document.
- **m1: taken.** What a discard hands on is true as `borders.rs` reads it: a part of a broken edge hands on its own stretch, and never the whole edge's ends as `whole`. A row where two fragments on far parts of one kept edge are two obstacles.
- **m2: taken.** Rows that hold names and discard stretches, red under both surviving mutants.
- **m3: each of the seven gets a document or goes.** `standing_with` goes if M1's cure does its work. A condition that guards a type's own premise (`is_line()` before line arithmetic) stays, with that reason in half a line.
- **Claim 2's one new mismatch** (a substituted pair against the sampled overlap, near-in-line set) **is traced before the merge**: a name that is wrong would be a MAJOR of its own. The body takes the reviewer's 66 of 450 in place of "two of 163".
- **`fallback_fates` drops `broken`:** destructure, so that a dropped field is a sentence and not a silence.
- **Q1: `Run::leaving_inside` and `straight_corner`** become one function. **`lies` against `Run::stands`**: say at both which question each answers, or make them one.
- **Q7: `touch_points` and `touches`** become one list of a named struct, and with it `placed`'s `Result`. **`cut`'s length:** its passes as functions whose arguments force their order, in a commit of its own that moves and changes nothing, after the cure. If that turns out to be more than moving, file it (P1, architecture) and leave it.
- **Q5: the words of `RunOn`** and `borders.rs`'s doc: taken. `DividesNothing` has its row.
- **The families:** a body of several solids at rest, by corner, by edge and in band, goes into your drawn sets, both orders.

After the fix pass the same reviewer runs its sets and mutants again on the new head (built at base and refused at head has to be 0, or each one explained), and I read the delta. No second review beside that.
