# A, round 1

**All five points are agreed.** My new evidence is on point 1: a silent re-point is reachable on main today with a *plain member read*, not only in a list.

## The five points

**1. Keys by index id: the rule itself needs them, not only lists. Held, now sure. I am with B, and my run goes further than either report.**
- **Run on main at `c10d6c7bd0`** (`/tmp/claude-0/s/085540414445/scratchpad/designer-5c.log`, lines `DZ swap both=false`). The binder is `{k in 0..3, j in 0..3}`. The family `xs` slides by `2·k`, and `assemble([xs[2, 1]])` reads one member. Two edits:

| Edit | Body read | Save | Report |
|---|---|---|---|
| before | x from 4 to 5 (`k = 2`) | saves | |
| make `j` a binder of its own | none, `MemberOutOfRange` | refused (`IndexRank`) | empty |
| nest `k` within `j` | **x from 2 to 3** (`k = 1`) | **saves** | empty |

- The document ends well-formed, with another body where the first was, and nothing said so.
- **Against C's "a plain member read is safe either way":** it is not. The rank goes 2 → 1 → 2, so nothing looks wrong at the end.
- **Against B's "swapping is blocked today only by the two-binders refusal":** that holds only where the family reads *both* indices (my `both=true` run was refused). Here `xs` reads `k` alone.
- B's run shows the same for a union's left-out key. So neither of today's checks holds the property. Only the stored key can.
- "Unresolved" is worked out from the document, so a read must itself show that it went stale. That is a premise of the rule, and it applies to every key.

**2. A mate side picked by a formula: drop the written-count rule. Held, and my gap is closed by B's run.**
- My own position run could not settle it. My pattern ran along x while the mate fixes z, so every index gave the same position. I stopped the corrected run, as you asked.
- B's run does settle it: with the members 5 apart along z, `3 mod 2` seats the top at z = 6 and `4 mod 2` at z = 1.
- That meets C's condition. B's and C's lists of who reads the member without evaluating are fuller than mine, and I accept them. Only split must refuse; the checks merely decline to quiet a finding.
- **Still open:** with `k mod 2` the top becomes a family, and nobody has checked its members' poses. The build must pin that.

**3. What an edit "writes": agreed. My wording was too loose, and I take B's and C's forms together.**
- *Written:* the read stored at that seat is not one the seat held before. *Carried:* everything else, including a list entry restated unchanged in another place.
- A written read that is unresolved is refused, whatever it replaced. A carried read that the edit leaves unresolved is reported. One already unresolved is neither.
- B's clause on facts relating two reads of one node (one space, one binder) is needed: an edit that changes either writes the fact, and it is judged when the action ends.
- **One addition:** compare an index by the count it writes, not by its variable's id. Restating a list may mint a fresh unnamed variable for a literal `2`, and then an unchanged `xs[2]` would count as written. `same_index` in `node.rs` already compares this way. I have not run this case.

**4. The word: "unresolved", with "strands" as the verb.**
- I do not see a difference left between B and C. C's round 1 also calls an index out of range "the same state with a different kind of reason".
- I agree with both. The reader, the refusal and the repair are the same, and `[repetition]` already uses the word for it.
- The reason's type says who can know it: *at every value* (doors refuse or report it) or *at these values* (evaluation alone).

**5. Three questions for Ev, in one PR.** With B, against C's "two now, one later". C held the third back because its fact was unchecked, and it is now checked. It changes a sentence in DM3, so it is Ev's to decide. Q1 and Q2 do not depend on it.

## Was my argument answered?

- The rule, one function, derived report: no objection from either.
- **My first report said that without D2 "the rule stands, with one exception". I withdraw that.** Both runs show that the exception does not hold the property.
- My reading that only *index* deletions fail to save was accepted by both.

## Full recommendation

**Q1. When an edit leaves another reader with nothing it can read, does the edit land, with that reader left unresolved?** *(sure; retiring today's refusals over other readers: likely)*
- The edit reports each such reader. Save and load accept it. Evaluation refuses at the reader, for the same reason. Nothing is re-pointed, and no mark is stored.
- An edit is refused only over what it writes (point 3).
- **The test for any check:** can an edit of something else make this fact false? If not, load may refuse it. If so, load does not ask.
- **Means:** one function from a stored read to what it reads, or why not; one enumeration of reads; evaluation and every other consumer take only the resolved form. `check_left_out`, `check_source_readers` and `door()`'s other refusals over unwritten reads become report rows.
- **If no:** keep the refusals and fix only the load checks.

**Q2. May an edit ever change which member a key means?** *(sure it must not; likely on the form)*
- Proposed: never. The key stores which index each count is for (`k = 2`), and is still written and shown as `xs[2]`. A key resolves when its indices are the family's, or an outermost run of them where a row is allowed.
- I would ask it in these words, as the rule; the stored form is today's means.
- **If no:** the two silent re-points above still need a fix of their own. Keeping today's checks as exceptions is not enough.
- It must land with or before the retirement of `check_left_out` and the two-binders refusal.

**Q3. May a mate's side read a member picked by a formula, as other seats may?** *(likely)*
- `SideIndex` goes from both doors. Split refuses, naming the mate, where it must record the member and cannot.
- **If no:** such a side is unresolved under Q1, and evaluation must start refusing it.

**The pin:** a random-edit test asserting that every landed edit leaves a document that saves, reloads to its own bits and evaluates without a panic. It would *not* catch a silent re-point, because that document is sound. Q2 needs its own test: after any edit, a carried key reads the same member or is unresolved.

**No question for Ev:** `inline` and `flatten` carry a named pick's name; a wrong rank gets its own sentence at evaluation.

## For the tracker

- **File the silent re-points as one row, with both recipes** (mine and B's). Each gives a wrong body with no report, so I agree with B that it ranks above the save refusals.
- Retitle the deleted-variable row to *index* deletions, and merge it with the rank row.
- File split's silent skip of a mate that solved. ASSEMBLY's AQ8 reason, "never solved", is false for it.

## Housekeeping

- My waiter (8201 and 8202, checked as mine first) is stopped, and the worktree and target are removed.
- One of my builds failed when the disk filled at about 08:05 UTC. My target held 3.9 GB, beside three other lanes' targets totalling about 36 GB. Another lane may have hit the same error then. 18 GB is free now.