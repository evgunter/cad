# C, round 1: edits that leave another's read unreadable

Read A-1 and B-1. Points 1 and 2 are settled from the code by reading; I ran nothing.

## 1. A member's key by index id — moved: it is part of this, not a note

**I was wrong that rows do not exist yet.** I relied on the tracker row `an-indexed-read-of-rank-two-has-no-family`. The code says otherwise:

- `operand.rs` `Spell::All { family, less }`: the family may be "by a key shorter than its members' a row of it", and each left-out key is "a member's… or a row's, fewer".
- `node.rs` `Node::input_fault`: `let row = |rank| less.is_some() && read.at.len() < rank` passes a shorter key at a list seat. `LeftOutRank` refuses only a key that is longer or empty ("Fewer is a row's").

So is a silent re-point reachable today? **No, but only because `check_left_out` refuses the edit on every arm.** Once that check is retired, which all three of us propose, it is reachable in two ways:

- `[a, …xs less xs[1]]` over `k`, then `k` nested within `j`: the stored key `[1]` is well-formed and now leaves out row `j = 1`.
- a splice of a row, `…xs[0]`, when a new index is put outside: it now reads another row.

Nothing in the document shows the change, so no derived "unresolved" can catch it. The rule is therefore **not sound without id-keyed keys**. That was B's argument and it answered mine.

Two things narrow the damage, and I checked both:
- A plain member read is safe either way. `Spell::One(xs[1])` is a different variant from a splice, and it goes to `IndexRank`, never to a row.
- With ids, a reorder at equal rank keeps `xs[k=2, j=1]` on the same member. A positional key would have swapped it.

Resolution under ids: a key resolves when its index set is the family's chain, or at a seat that takes rows, an outermost prefix of it. Anything else is unresolved.

If Ev declines, `check_left_out` stays as the one named exception.

## 2. A mate side whose index becomes an expression — moved toward A, conditionally

**Who needs the member without evaluating?** Not the placement. Its side is read through the pose and selection wiring, where index values are key words (`eval/wire/pose.rs`). The static readers of `written_count` / `written_member` / `head_of` are:

- split's interface gather (`refactor.rs`, `head_of` and `spelled_whole`);
- the coincidence door (`coincide.rs`, through `spelled_in_member`);
- the at-rest check (`checks/at_rest.rs` `counted`, which already answers `None` "for a member an expression picks");
- `continuation.rs` (index equality);
- Python `doc.rs` (`written_member`).

Each already has a `None` path. So the written-count rule is five consumers' limit stated as a rule about documents.

By my own definition it also does not qualify: a read is unresolved when *no values* make it resolve, and `pattern[k mod 2]` resolves at every value. Keeping it would oblige evaluation to start refusing something it can compute.

So I now agree with A: drop it, and each static consumer refuses or declines typed (split's silent skip becomes a refusal). **The condition is A's own gap.** A build pin must show the mate seats on the evaluated member. I expect it does, since it is the same projection as `fillet(xs[(k+1) mod N])` in PR 6555, but that is from reading. If it does not hold, the rule stays as an unresolved reason and evaluation refuses it.

## 3. What an edit "writes" — agree with A; here is the exact form

A read is identified by (reader, seat, the read as stored: variable, key, path).

- **Written:** it is in the new document and not in the old one.
- **Carried:** an unchanged entry of a list that `SetMembers` restates, another seat of the same node, or a read that a `DefineVar` keeps.

Both outcomes come from the one function and a set difference:

- **Refused:** a written read that is unresolved in the new document, whatever caused it, including something else the same edit does.
- **Reported:** a carried read that is unresolved in the new document and was not in the old.
- **Neither:** a carried read that was already unresolved. This is what lets a node with two broken reads be repaired one at a time.

This is not the form PR 7075 rejected ("refusing only a fault the edit introduced"). The door compares *which reads were written*, never which faults are new, and a fault newly caused in a carried read is reported, not refused.

## 4. One word — moved to "unresolved"

`[repetition]` already uses "unresolved and typed" both for containment on load and for an index out of range, and VR7 uses it for deletion. Two words for one consequence would invite two code paths.

An index out of range is the **same state with a different kind of reason**:
- a reason that holds at every value is derivable from the document, so the edit reports it and the lint can list it;
- a reason that holds at this binding is evaluation's alone. A value edit reports nothing, as DM7 and `[recipe.doors]` already say.

The reason type should make that split visible. "Strand" can stay as the verb for the event and in DM7 for names.

## 5. Questions for Ev — two now, one later

1. *When an edit leaves another's read with nothing to read, does the edit land and report it, the document save and load, and evaluation refuse at the reader — for every kind of read, including the redefinitions that today are refused over other readers?* Yes: build it. No: keep refuse-on-every-arm and fix only the load walks.
2. *Should a member's key store which index each count is for (shown and typed as `xs[2]`), so that no edit can change which member a key means?* Yes: `check_left_out` goes. No: it stays as the one exception to question 1.
3. Dropping the written-count rule at a mate side is asked **only after the build pin**. A question resting on an unchecked fact is not ready. Until then the load stops refusing `SideIndex`, the write door keeps it, and nothing new is promised.

## Was my argument answered?

- My note-only stance on keys: answered by B, on code I had not read.
- My premise that cases 3 and 4 are walks missing the deleted-variable rule: A's probe corrects it. All 37 unsaveable deletions were of an *index*, so case 3 is case 1 (rank 1→0, `AfterNoIndex`), and the row's title is wrong.
- My alternative of fixing an index's seat at mint: nobody took it up, and with id-keyed keys it buys nothing. Withdrawn.

## Full current recommendation

- **The state.** A read that no values of the document resolve is *unresolved*. It is legal, derived from the document and never stored.
- **One function.** `resolve(read) → Resolved | Unresolved(why)`, over one enumeration of every read. Evaluation and every static consumer take only `Resolved`: written and resolved are two types, as on PR 10075.
- **Edit door.** Refuses a written read that is unresolved, and reports a carried read that the edit left unresolved (point 3). One maintenance arm carries the reader, the seat, the reason and what it read as spoken before the edit.
- **Save and load.** Ask of a read only what no edit of another thing can change: minted ids, stored kind, no cycle. The rank, side-index, pick-path, dead-`After` and source-rank refusals leave `SnapshotError`.
- **Evaluation.** Refuses at the reader with the same reason. Rank gets its own sentence, not `MemberOutOfRange`.
- **Retired.** `check_left_out`, `check_source_readers`' reader re-check with its whole-validator call, and the other refusals in `door()` over readers the edit did not write.
- **Keys.** A member's key, a left-out key and a row key store (index id, count) pairs. This must land with or before the retirement of `check_left_out`.
- **Mate side.** The written-count rule goes once pinned, and the static consumers refuse typed.
- **Pinned by.** A standing random-edit test: every landed edit leaves a document that saves, loads to itself and evaluates without a panic.
- **Separately, with no ruling needed.** `inline` and `flatten` carry a named pick's name, and the deletion row is retitled to "an index".

Confidence: the rule **sure**. Retiring the every-arm refusals **likely**. Keys **likely**; the hazard is in the code, though the reorder case is unrun. The mate side **likely**, pending the pin.