# B, round 1

I ran two probes on main at `c10d6c7bd0`. They settle points 1 and 2. Logs: `/tmp/claude-0/s/085540414445/scratchpad/designer-6/probe3.log` (mate side) and `/tmp/claude-0/s/085540414445/scratchpad/designer-6/probe4.log` (keys). Worktree and target are removed.

## The five points

**1. Keys by index id: part of the rule. Held, now sure. C's premise is out of date.**
- C says rank staleness is decidable "only because row reads do not exist". They exist in lists: `Spell::All` takes a shorter key as a row, and `key_covers` is a prefix test.
- **A silent re-point is reachable today (run).**
  - `u` is a source reading a row over `m`, and `union([…u less u[1]])` holds copies 0 and 2.
  - Delete the row's node, then redefine `u` as a 3 × 2 grid over `(i, j)`. It lands with an empty report, saves and builds.
  - The union now holds (0,0), (0,1), (2,0) and (2,1). The key that left out *member* 1 leaves out *row* 1.
- The same redefinition without the delete is refused by `check_left_out`. That check compares ranks before and after, and skips when the family was unresolved in between. So a before/after check cannot hold this, whatever the door does. Only the stored key can.
- Swapping two indices' nesting is blocked today only by the two-binders refusal ("reads the indices i and j, which are of two binders", run). Decision 1 removes that refusal.
- So decision 1 is unsound for lists without this. For a one-body read, a wrong *rank* is still noticed without it, but a swap at equal rank is not.
- Cost: redefining `u` to a family over another index makes `u[2]` unresolved and reported, where a position would have followed.

**2. A mate side's computed index: I moved to A, on a run.**
- I pitched the pattern 5 along z so that the two members differ. Side index written 1: the top stands at z = 6. Defined as `3 mod 2`: z = 6. Defined as `4 mod 2`: z = 1. No fault in any, and the last two do not save. So evaluation seats it on the right member.
- **Who needs the member without evaluating?** I read every caller of `written_count`, `written_member`, `head_of` and `spelled_whole` in `src`:
  - *Split* does. Its crossing gather skips the mate silently, and its record must spell the member as a name. It should refuse, naming the mate.
  - The at-rest check's `counted` answers `None` for "a member an expression picks", and the coincidence door's `left_alone` shows nothing. Neither answers wrongly: each only fails to quiet a finding.
- DM3's reason for the rule is therefore false of evaluation. The case for dropping it is `[simple.uniform]`: every other seat takes a computed index, and `[repetition]` itself writes `c[(k + 1) mod N]`.
- Split's silence also contradicts ASSEMBLY's AQ8, which skips a mate because it "never solved". This one did.
- *Unchecked:* with index `k mod 2`, the top becomes a family. It evaluates with no fault, but `SolvedPoses::placement` answers the identity for it. I did not look at its members' poses. The build should pin them, and that accessor needs a look.

**3. "Writes": A is right, and it needs one more clause.** I had left "writes" undefined. Exactly:
- *An edit writes a read when the read stored at that seat differs from what was there.* A read restated unchanged in a `SetMembers`, matched by what it reads and not by its place, is not written. Redefining a variable writes that definition's reads, and never its readers.
- *A fact relating two reads of one node* (one space, one binder, two mate sides of one kind) *is written by an edit that changes either, and is judged once, when the action ends.* Otherwise a node with both reads in space S could never be moved to T one read at a time. `Recording::finish` already does this for spaces.
- A written read that is unresolved is refused, even if the read it replaced was unresolved too.

**4. The word: "unresolved" for the state, "strands" for what an edit does to a read.**
- Moved in part by C: the definition needs `[recipe.doors]`' clause "no values of the document make valid".
- An index out of range is the same state to a reader and to evaluation. The difference is who can know it:
  - *Unresolved at every value:* the document shows it, so the writing door refuses it and any other edit reports it.
  - *Unresolved at these values:* only evaluation can say, so no door asks and no edit reports it (DM7: "a value edit reports nothing").
- I would not give the second its own word, as C does. `[repetition]` already calls it "unresolved and typed", and the reader and the repair are the same.

**5. Three questions for Ev, in one PR,** each answerable in a word (below). A rests the third on dropping a DM3 sentence. I have not traced that sentence to Ev, but it is in a ratified page and the change is a design choice.

**Was my own argument answered?** Yes on the rule, with no objection from either. A's run also corrects my reading of case 3: only *index* deletions fail to save. C's alternative D (fix an index's nesting when it is minted) is coherent, but it does nothing for the other cases, so it still loses.

## Full recommendation

**Q1. When an edit leaves another variable's reader with nothing it can read, does the edit land, with the reader left unresolved?** *(sure; retiring today's refusals along with it: likely)*
- The edit reports each reader it strands. Save and load accept them, and evaluation refuses at the reader with the same reason. Nothing is re-pointed or marked: the state is worked out from the document, so it heals if the definition returns.
- An edit is refused only over what it writes, as in point 3.
- **Test for any check:** can an edit that does not write this thing make it false? If no, it is an invariant, and load refuses it (ids minted, kinds fixed, names unique, no cycle, one reader for an unnamed variable). If yes, it is a read's resolution, and load does not ask.
- **Means:** one function from a stored read to what it reads or why not; one enumeration of all reads; evaluation takes only the resolved form. `check_source_readers`, `check_left_out`, and `door()`'s other refusals over readers the edit did not write become report rows.
- **Pinned by** the random-edit test asserting that every document edits can reach saves, reloads to its own bits, and evaluates without a panic.
- **Follows from** `[recipe.doors]` (Ev, PR 7075) and `[one-way]`. **Main rival,** refusing the edit: `xs[0, 2]` cannot be written before the nesting, nor the nesting done before `xs[2]` goes.

**Q2. Does a member's key say which index each number is for?** *(sure that decision 1 needs it; likely on the exact form)*
- Stored `[(k, 2)]`, written and shown `xs[2]`, as names already do. A key resolves when its indices are the family's, or, where a row is allowed, an outermost run of them.
- **If no:** `check_left_out` and the two-binders refusal stay as named exceptions, and the hole in point 1 still needs its own fix.

**Q3. May a mate's side read a member picked by a formula, as every other seat may?** *(likely)*
- `SideIndex` goes from both doors. Split refuses, naming the mate, where it must record one.
- **If no:** a side whose index becomes a formula is unresolved under Q1, and evaluation must *start* refusing it.

**No question for Ev:**
- `inline` and `flatten` carry a named pick's name to the pick they write.
- Evaluation's sentence for a wrong rank is wrong today ("outside its indices' range").

**For the tracker:**
- Correct the deleted-variable row to *index* deletions, and merge it with the rank row.
- File the silent re-point in point 1 with its four steps. It is a wrong body with no report, so I would rank it above the save refusals.
- File split's silent skip of a mate that solved.
- `assemble([…u less u[1]])` through a source refuses `WrongOperand`, while a union of the same list builds. `work/doctail/a-family-spliced-through-a-source-is-written-and-refused-at-evaluation.md` looks like the same defect, by its title.

**Text:** as in my first report, plus DM3's side-index bullet and AQ8's reason, and a definition of "writes" in `[recipe.doors]`.
