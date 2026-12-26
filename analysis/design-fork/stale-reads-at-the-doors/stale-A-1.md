# Stale reads: an edit that leaves a reader of what it changed unreadable

## Recommendation

**A read that no longer fits what it reads is *unresolved*, exactly as a read of something deleted is.** It is a legal state of the document. The document works it out from itself and never records it.

- **Edit door:** refuses only a read *that edit writes*. An edit that unsettles someone else's read lands and reports each such reader, typed.
- **Save and load:** both admit it.
- **Evaluation:** refuses at the reader, and whatever descends from the reader is poisoned.
- **Repair:** another edit of the reader, or of what it reads. Nothing is ever re-pointed.

**The criterion**, which covers present and future readers. For each thing a read requires, ask: *can a later edit of something other than the reader change this fact?*

| The fact | Examples | At load | When written | When something else changed |
|---|---|---|---|---|
| **Fixed when minted**, or a loop in the graph | the id is in the mint log; the variable's kind; dimensions agree; no cycle | refuse: the file is corrupt | refuse | cannot arise (an edit that closes a loop writes one of its edges) |
| **Changeable** | it is still there; it is a family, and of what rank; a pick's piece is still a member; it is still an index; two reads share a space; a side reads its own copy | admit | refuse | land, report, refuse at evaluation |

Confidence: **sure** on the state and on save and load. **Likely** on going all the way, so that every existing "refuse if some other reader breaks" check becomes a report.

Two consequences need their own decision:
- **D2:** a member's key must say *which index* each count is for.
- **D3:** the rule "a mate side's index is a written count" should go.

## Premise check

1. **This is mostly a ratified rule the code does not follow, not an open choice of two answers.**
   - `[recipe.doors]` (PR 7075; Ev 2026-11-18, "sounds good!"): "An edit is refused only for what it writes … the edit door and the load door admit the same documents … no edit is refused for a fault it did not write."
   - `[placement.spaces]` (PR 5494; Ev 2026-10-22, "it looks good!!") already states the pattern for one case: refused at the node written; an edit that brings it about elsewhere "leaves the document valid and loadable: the reads are unresolved and typed". The PR body told Ev that such a document "still *loads*, with the reads marked unresolved, as a dangling read does".
   - `[repetition]` says it of containment ("refused when written, and on load is unresolved and typed") and of an index out of range. VR7 and DM6 say it of deletion.
   - What is missing is the general sentence. Without it, each new check picked its own answer.

2. **Case 3 is misdescribed: it is case 1.** I re-ran the random-edit test at today's main and evaluated every document that would not save. 37 deletions did not save (the row says 44), and **every one was a deleted *index***:
   - 23 `IndexRank`, `found: 1, rank: 0` or `found: 2, rank: 1`;
   - 8 `IndexSeat { AfterNoIndex }`;
   - 6 `SlotVarKind`, at a union's or an assemble's member. I read these as a family that is a family no longer, and did not trace each one.

   Deleting an ordinary variable already saves, as VR7 says.

3. **Evaluation already copes.** None of the 37 panicked. Also run:
   - a rank change under `assemble([xs[1]])`, and under a mate side: `MemberOutOfRange` (the wrong words for a rank);
   - a pick whose copy was deleted: `UnresolvedRead`;
   - a pick whose piece was taken out: `NoSuchPiece`;
   - none of these saved.

   So the load door is the outlier for all of these.

4. **Case 2 differs: evaluation accepts it.** A mate side at `pattern[k mod 2]` evaluated with no node error. See D3.

5. **The class is wider than five.** Also on the tracker:
   - `doctail/re-pointing-a-mated-placements-source-…-no-save-takes`
   - `doctail/redefining-an-index-another-comes-after-…-no-save-takes`
   - `a-list-holding-a-deleted-body-refuses-edits-of-its-other-members` (the mirror image: an edit refused over a read it did not touch)

## Why the code drifted

"Does this read still fit?" has no single home. `Doc::unresolved_read` answers only "is it gone". The rest is spread over `pick_fault`, `member_rank_fault`, `selection_body_fault`, `yield_faults`, `family_read_faults`, `space_faults`, `admit_mate` and others. Each caller chose its own consequence, so today there are three:

- **Land and report:** `DeleteNode`, a re-target.
- **Refuse, over readers the edit did not write.** In `edit.rs`'s `door`: the yield rules, two binders, a reversed mate side, a family at a one-body seat, blocks, observed reads, `check_left_out`. Also `check_source_readers`, which runs the *whole load validator* on a source redefinition, so an unrelated fault anywhere can refuse it. Most compare before with after. PR 7075 rejected that form by name ("Refusing only a fault the edit introduced: it keeps a privileged point and two rules").
- **Land in silence, then fail at save:** the five cases. `DeleteVar` adds no strand row at all for its readers.

One act gets two answers. Nesting `k` within `j` is *refused* if a list says `…xs less xs[1]`, and *lands with an empty report* if it says `xs[1]` (run).

## Final state

- **One question, one home:** `Doc::unresolved(reader) -> Option<Unresolved>`. `Unresolved` is one closed enum (gone, rank, not a family / is a family, no such piece, not an index, two spaces, not its own copy, …), and the match over what a seat requires is exhaustive.
- **Three callers, no copies:**
  - the door refuses it on the reads the edit writes;
  - the report is the readers unresolved after and not before;
  - evaluation refuses with the same value.
- **Load never asks it.** The load walks shrink to the "fixed" row, and the rest of `SnapshotError` goes.
- **"Writes" means the reads an edit changes.** A read carried over unchanged in a `SetMembers`, or another seat of the same node, is not written. Otherwise a node with two broken reads could not be repaired one at a time. This closes the list row above.
- **One maintenance arm** for a stranded read replaces `StrandedRead`, `StrandedSpace`, `StrandedAxis`, `StrandedStrut` and `ProductOutsideWorld`. It names the reader, the seat, why, and what it read *as spoken before the edit*. That last part also gives a deleted variable back its name (`ux/a-deleted-variable-is-said-by-its-number`). Stranded *names* (DM7) stay separate: a name is not an edge, and only evaluation resolves it.
- **An invariant to test:** *every document that edits can reach saves, loads to its own bits, and evaluates without a panic.* The random-edit test already counts refused saves but does not assert on them; make it assert. A save refusal then means a kernel bug.

**What a person meets.** Nest `k` within `j` in a grid whose copy 2 has a fillet.
- *Today:* it lands. Evaluation fails with "out of range". Save then refuses, and nothing said why at the time.
- *Proposed:* it lands and the status line says "Fillet 'rim' reads member 2 of 'bolts', which now takes two indices". The fillet's row is red, and the work saves. Undo, or give the fillet its second index.

**In Python,** `Applied.maintenance` carries the same rows. A gesture may still do more in one action, by explicit edits (DM6): offer the re-key, or refuse in its own words, as the viewer does today with `SpaceStillRead`.

**Not covered, and still refused:** a cycle, an unnamed variable given a second reader (VR2), and an empty `SetYields`. Each is a fault in what the edit itself writes.

## D2 — A member's key names its indices

A read stores its key by position (`xs[2]` is "the first index is 2"). Names already store it by index id (`Member { (k, 2), of }`).

- **Why the rule needs this:** "unresolved" is worked out from the document, so a read must hold enough to show it has gone stale. A positional key does not. Once `k` is nested within `j`, `…xs less xs[1]` still reads well, but now leaves out *row j = 1* instead of member `k = 1`. That is a silent re-point. `check_left_out` refuses the edit today for exactly this reason. Likewise, if two indices swap nesting over several edits, `xs[2, 1]` would come back as a different member.
- **Proposed:** store `xs[k = 2]`, pairs of index id and count. People still write and see `xs[2]`; the door fills in the ids.
- **It makes true:** a key is unresolved exactly when its indices are not the family's, or for a row not its outermost ones. No edit can change which member a key means. `check_left_out` is no longer needed.
- **Without D2:** the rule stands, with one exception, an edit refused because only the edit can see the change.
- Likely. It amends DM3 and the storage of `BodyRead.at` and `Spell.less`. By the same argument, an audit should look for any other read addressed by position.

## D3 — Drop "a mate side's index is a written count"

DM3's reason is that "the mate's walk reads the member off the document and never off an evaluated value".
- Evaluation does not need this, as the run above shows.
- `head_of`, the walk that does, is called in `src` only by split's gather in `refactor.rs`. There it returns `None` and the crossing is skipped *silently*, which breaks `[loud-failure]`.
- So one verb's limit is stated as a rule about documents.

**Proposed:** remove `SideIndex` from both doors, and have `split` refuse, typed, when it needs the member of a computed index.

Likely. I checked that it evaluates without error, not that the mate seats on the right member; the build must pin that. If it does not hold, keep the rule as a "changeable" fact: refused when written, unresolved after, and evaluation must *start* refusing it.

## Alternatives

- **Refuse at the edit door whenever any reader would break.** The strongest rival: nothing is ever stale, and the author hears at once. It loses because:
  - it refuses edits for faults they did not write (against `[recipe.doors]`), and to be uniform it would forbid deleting a variable that is read (against VR7);
  - it can deadlock: the reader cannot be given two indices while the family has one, nor the family a second while the reader has one. Only a composite edit written for each case gets through;
  - its cost grows with every kind of reader, which is how `check_source_readers` came to run the whole validator.

  The author still hears at once under the recommendation, through the report.
- **Decide case by case** (today, or fix the five). Two doors and three consequences, and the next reader drifts again.
- **Save without validating, load leniently.** This hides real corruption until the file is reopened. The fault is in which facts the shared check asks about, not in sharing it.
- **Repair the readers automatically** (add an index, delete the reader). DM6 and D10 refuse this: no edit infers a re-point.
- **Store an "unresolved" mark on the reader.** A second copy of a derivable fact, stale as soon as the referent comes back.

**Middle position, defensible:** adopt the rule for save and load and for the silent cases, but leave the existing "refuse on every arm" checks. It fixes the reported harm. It loses because the door still gives two answers to one question. It is easy to move on from later.

**Reversibility:** high for the rule, since turning a report back into a refusal is local. D2 changes the file format; nothing is released.

## Text to change

- `[recipe.doors]`: add the principle (a changeable fact makes a read unresolved, a fixed one makes a file corrupt), with today's facts marked as current means. This generalises Ev-approved text and does not reverse it.
- `[placement.spaces]`, `[repetition]` (containment, reading a family) and VR7: point to it instead of restating it. `[repetition]`'s "refused by kind" then means *when written*.
- VR9, "loading checks what the edit doors keep": narrow to the fixed facts.
- DM3: D2 and D3. DM7: "stranded name" becomes names and reads.
- I found no ratified text behind the refuse-on-every-arm checks; they look like code only. The clone is shallow, so *likely*, not sure.

## For Ev

1. The rule in the first paragraph, including that redefinitions which today refuse over other readers now land and report. Yes or no.
2. Keys that name their indices (D2). Yes or no.
3. Dropping the written-count rule at a mate side (D3). Yes or no.

## For the orchestrator

- **Correct the row** `deleting-a-named-variable-…`: only *index* deletions fail. It then merges with the rank row and the "another comes after" row.
- **Case 4's `inline`/`flatten` is a separate defect.** Those verbs should carry a named pick to the pick they write in its place, whatever is decided here. Same for `an-inline-of-an-instance-that-a-pick-names-as-a-piece-…`.
- **The mated-placement row has a deeper cause:** a mate's `on` side stores which body it reads, though it can only be the placement's own copy. Deriving it would make that fault unrepresentable. Worth its own row.
- **Not filed, REFS:** split skips a crossing silently on an expression index (`refactor.rs`, beside `head_of`).
- **Not checked:**
  - that evaluation refuses, typed, every state the every-arm checks now keep out. `TwoBinders` and `YieldsNothing` exist. An observed read at a construction's slot, a yield that reads none of its binder's indices, and a block read outside its braces need confirming, and the build should start there;
  - `inline`/`flatten`, and re-pointing a mated placement, which I only read.
- The probe worktree and target are removed, and nothing was pushed. The log is `/tmp/claude-0/s/085540414445/scratchpad/designer-5.log`, with the second run in `/tmp/claude-0/s/085540414445/scratchpad/designer-5b.log` (lines starting `DZ`).