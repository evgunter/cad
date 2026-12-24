# Designer B, round 2: revised position

Read-only, nothing run. My own git searches are stopped. One `git log -S'leaves its body uncounted'` is still running; it is not mine, so I left it.

## Where I stand

I moved on names, towards A. I moved partly on storage. I hold that the rule covers the whole operation. A's report also found things mine lacked, which I accept: each cap edge reads the whole cap for its extent (`WedgeReach`), a cut clones both operands, and it builds a fresh face tree every time.

## 1. Names: pass through, for the operations that continue a body

**Position now: A's.** An operation that continues its input passes that input's names on unchanged. `From { read, of }` stays where several inputs are gathered (`∪`, `∩`, `⊔`, a cut's tools). (`likely`)

**What moved me** is something neither of us cited in round 1. The document layer already has this concept, and it already pays for the wrap by hand.

- `continuation::continues` defines it: "A node continues a body when it is that body changed in place, in its space, carrying its entities": a fillet, a chamfer, a shell, and a cut's target (REFERENCES DM6).
- Because a continuing operation wraps every kept name in `From`, three pieces of machinery exist only to take the wrap off or put it on:
  - the delete gesture rewrites names back (`carried_back`: "a name the deleted node carried in … returns to the name it carried");
  - a takeover writes one `Rebind` edit per reference "at whatever depth the selection embeds a copy's read";
  - `SegRewrite::through_carry` in `names/role.rs` does the peeling.
- So the wrap is a value stored in every selection and kept in step by edits. Under pass-through it is nothing, and those rewrites have nothing to do for a continuing operation.

**What a selection does under each**, for a selection made after cut 60 of an edge that cut 5 did not make:

| Edit | Today (wrap) | Pass-through |
|---|---|---|
| Delete cut 5 by the gesture | survives, because the gesture rewrites the name in every selection that embeds it | survives; nothing is rewritten |
| Delete cut 5 by `DeleteNode` alone | the readers are left unresolved (DM6) | the same |
| Insert a cut before cut 5 | every later name gains a layer; a repair is owed | survives |
| Swap cuts 5 and 6 | the layers change order; I found no edit that repairs it | survives |

**A's example needs a correction.** "Delete cut 5, and a fillet selected after cut 60 loses its edge" is wrong for the gesture as the code stands. The edge survives because the gesture rewrites the name. That is a weaker charge than A made, and a better argument: the meaning is already pass-through, and the storage disagrees with it.

**Is A's reading of NS3 right?** Half.
- NS3's sentence is about what one operation's name may read ("the closures of the entity and its parents"). The wrap satisfies it.
- NS3's check ("a feature added elsewhere renames nothing that survives") is broken by an inserted continuing operation, in letter.
- The texts that actually carry A's conclusion are N1 ("What only passes an entity on adds no segment") and DM4 ("A name records the read, not the depth"). In a chain the read is the depth.
- The `From` doc comment says the opposite outright ("a one-input operation's input (a shell's, a blend's)"). The ratified pages therefore conflict, and the PR should say which gives way.

**Collisions, which A should confirm in the emitters** (`unsure`; I did not read them):
- Minted names carry the minting node, so they cannot equal a passed-through name.
- The risk is one tool read used by two cuts of one continuing chain, with material restored between them. Example: cut a blind hole with `t`, fillet its floor edge, cut with `t` again. The second cut carries in `From { t, wall }` while the body still holds a piece under that name.
- I think this is right rather than wrong: both are pieces of the tool's wall. They either merge (a `Merged` set of one is that one, N3) or are told apart by a `Fragment` qualifier, as pieces of one thing are (N2). A must show that the emitters do this rather than refuse on NS4.

**Two consequences to state in the PR:**
- N5's ladder reads "the nodes the name mentions". A passed-through name mentions fewer, so the ladder must walk the continuing operations from the reference's read back to the minting node. That walk is derivable from the recipe.
- A chain of pair unions (bosses joined one by one) still wraps, so its table still needs "the operand's table under this read, plus changed rows". That is a means, and it settles my round-1 proposal: it survives only for gathers.

## 2. Shared storage: in the rule, as a marked gap; the container is a means

**My argument was partly answered.** A is right that sharing can be added later behind `Body`'s accessors and that it should wait for a measurement of copy time and retained memory. I drop "persistent arenas" as something to ask Ev. I hold one thing: the rule should not exempt storage. A memo that holds N whole bodies is quadratic in memory whatever a copy costs, and `[pure-model]` promises that caching is free because models are values.

**What "no stage in proportion to the body" allows today:**
- a copy of the arenas;
- a pass that reads keys alone: no geometry, no verdict, and no allocation per cell beyond the copy.

Each is named beside the rule as *Not yet*, with its tracker row, and each is counted on its own in the bench. Nothing that reads geometry at ε or takes a decision is allowed.

**One disagreement with A.** A says "unchanged is seen by the block being the same one". I would not rest a carry on pointer identity. The lineage says which cells changed, and a support is compared by its bit content (`[determinism]`, "a bit-key is a proof"). Sharing then saves time and memory and proves nothing.

## 3. The rule's text

**Where:** a new sub-clause of `[operations]`, as A proposed. I withdraw extending `[one-way.places]`, because the rule is about operations and not only the finish.

> **An operation answers for what it changed.** `[operations.local]` A result is its operand but for a stated change: the cells the operation made, divided or removed ([topology.records]). Everything else the result holds (its cells, the answers its finish kept, its names) is the operand's, neither computed nor decided again. So an operation's work is in proportion to what it changes and what it must read to decide that, never to the body it is applied to. An answer is kept with its *support*, exactly what was read to reach it, which may be less than a cell, and stands wherever that support is unchanged.
>
> *Today's means:* a spatial index kept on a finished body, from which a search starts at the change; one value per face, shell or body for the few answers with no smaller support (a face's extent, a shell's connectedness and role, the session box); a name passed on unchanged by an operation that continues its input (names README, N1). *Not yet:* [a table of the stages that still walk or copy the body, each with its row].

**What it replaces:**
- `[one-way.places]`, "What a finish has shown is a fact about its support, so it is carried …": shortened to a pointer, with its examples kept.
- `[topology.tiers]`, "An op answers only for what it made": kept as the instance between solids, citing the clause.
- `[failure]`, "The check runs once per public door", and the matching sentence A cites in `[topology.operators]`: reworded so that the principle (no torn body is observable) comes first and the whole-body sweep is today's means.
- If question 1 is yes: N1's list of what passes an entity on gains "an operation that continues its input", and the `From` doc and DM4's "one segment serves every operation and every seat" lose the one-input case.

## 4. What needs Ev

1. **Names.** Should an operation that continues its input pass that input's names on unchanged? It changes what ratified N1 and DM4 say a name is. Recommended: yes.
2. **The clause itself.** It is new binding text in `docs/DESIGN.md` that reaches past the finish to the door, the names and the storage. One word. Recommended: yes.
3. **The tier-1 sweep.** May the check at each public door cover the cells the door changed, with the whole-body sweep kept in tests? Ev's earlier ruling (`work/perf/d1-per-op-tier1-sweep-price.md`) chose once per door. A reports that it closed that way because narrowing "weakens what is checked". The new fact is that once per door is itself quadratic over a chain. Recommended: yes.

**Not for Ev; take and log:**
- Grouping is not built.
- The index, the container, and the two allowances in section 2.
- Carrying embedding answers through a trimmed face. A reports that the exclusion was agent text, not Ev's words. A soundness caveat goes with it. "These two faces are clear of each other off what they share" survives trimming, since a part of a face that was clear stays clear. Two of `[topology.tiers]`' readings do not, and must be read again for a trimmed face:
  - "neither face lies wholly within the band of the other";
  - the census number for cells that share an edge, which is a largest distance and can fall into the band when a face shrinks.

## Still unchecked

- The emitters, for the collision case in section 1.
- Whether any gesture repairs names on a reorder.
- Provenance of the ratified sentences: my `git log -S` searches did not finish and were stopped.
- A's convex-hull argument for extent, which I did not weigh.