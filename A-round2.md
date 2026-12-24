# Revised position, designer A

## Position

**An operation costs what it changes. It decides only that; everything else about its result is its operand's, carried and not worked out again.** Finding what is near may add a logarithm. A run of N small operations then costs N small operations, and an edit at step k costs the later ones, each small. Grouping is not built.

Support is what a check actually read: an edge, a loop, a pair of loops, or a one-number summary such as a face's extent. It is finer than a face, because every hole changes both caps.

**What changed since round 1:**
- **Taken from B: the middle edit is not cheap today.** Editing hole k re-runs all later cuts on whole bodies. The brief's 0.39 s is an append.
- **Taken from B: a shell keeps its role if the operation left part of it untouched.** That is simpler than re-reading a sum.
- **Corrected: my example of a lost fillet was too broad.** The delete gesture rewrites names that a deleted node carried (`continuation.rs`, `carried_back`), for selections on that node and through copies. It does not reach a selection further down a chain of direct reads (likely, read not run).
- **Corrected: my names proposal left the wrap on altered pieces.** They would still have been renamed. Fixed in section 1.

## 1. Names: pass through (likely). This is the question for Ev

**The rule: a name says what made an entity and what changed it. An operation that kept it did neither, so it is not in the name.** `From { read, of }` stays where interchangeable inputs are gathered (`∪`, `∩`, `⊔`, a cut's tools), because there the read tells two inputs apart. A cut's body, a fillet's input and a shell's input are one privileged seat, with nothing to tell apart.

- **NS3 supports this:** "a feature added elsewhere renames nothing that survives". Today, inserting a cut between steps 5 and 6 changes the read in step 6's `From`, and so every name from there on, including the seams of holes nobody touched.
- **DM4 already gives the reason, for lists only:** a chain "wraps every operand's names once per link", so a name records depth, and "removing one body would rename all that joined before it".
- **Split, mirror and placement already do it** (`verbatim_edge`).

**What an author's selection does, for a selection read after step 60:**

| Edit to an earlier step | Wrapped (today and B) | Passed through |
|---|---|---|
| Delete cut 5 | Carried names change. The delete gesture repairs only some. | Stands, unless cut 5 made or altered the entity |
| Insert a cut | Carried names change. I found no gesture that repairs it. | Same |
| Reorder two steps | The planned reorder action must rewrite selections by four rules (`an-editor-action-moves-a-node-after-another`) | Stands, except pieces of a face both steps divide |

B's stored form (the operand's table plus changed rows) costs as little, but these edits still break the names. It is the right form for `∪`, `∩` and `⊔`.

**The spelling:**
- An entity kept whole, trimmed but not divided, keeps its name N.
- A divided one is named at this operation as "piece of N" with today's qualifier, and **no read**.
- An edge piece cites the edge's *line*, its name with all piece qualifiers removed, as today. So which cut came first does not show in it.
- A seam cites N on the kept side and `From { tool's read }` on the tool's side.

**Could two entities share a name? I found no case** (likely, from reading the emitters).

| Case | Why the names stay distinct |
|---|---|
| Any passed name against any name made here | Names made here carry this node's id. No upstream table can, since a definition cycle is refused, family members included. |
| Two passed names | Distinct in the input's table (NS4) |
| Tool equal to the body, or a copy of it | The tool's names are wrapped under its read, the body's are not. `A − A` is empty. |
| One tool listed twice | One key, and the two glue, as today |
| Divided face cut again | The untouched piece keeps the name step 1 gave it. The new pieces carry step 2's node and cite the piece they came from. |
| Divided edge cut again | The new pieces have different end vertices. Equal ends are today's tie. |
| Kept faces merged | `Merged` at this node, flattened as N3 requires |
| Shell | The outer wall passes. Its cavity twin is `Inner(N)` at this node. |
| Fillet | Bands and corners are roles at this node. Survivors pass. |
| Cut of an assembly | Pieces are already told apart by the `⊔`'s own `From` |

The emitters' own duplicate check stays as the guard.

**What Ev should weigh:**
- **Paint would follow a face through a cut.** `appearance.rs` records the opposite as ruled: paint on an operand does not reach the result, because the name differs. I think following is what the author meant, and it is not a silent rebinding, since the name never changed. It does reverse that consequence.
- **The failure diagnosis loses the kept-through operations from the name.** It must walk the read's chain instead. The walks through `verbatim_edge` (coincidence door, mate member, takeover) gain a case.

## 2. Shared storage: the principle covers it, the container is a means

I move towards B. In round 1 I treated storage as an optional last step. But a chain that holds N whole bodies costs N² in memory, so the rule has to reach what a result holds as well as time. Which container does it, and when, waits for a measurement.

**What today's means may still do in proportion to the body, marked *Not yet* beside the rule:** one copy of the storage per operation, and passes that read only keys.

**Never allowed:** reading a coordinate, taking a verdict, building a box or making a name for a cell the operation did not change or come near.

That line can be tested, by counting decisions, boxes and names per cut. I would not write "linear key passes are fine" into the rule, as B's question 2 suggests. Forty such passes are how the cost comes back.

**Measure before building the container:** copy time and retained memory at 100, 1,000 and 10,000 faces.

## 3. The rule's text

**New clause under `[operations]`:**

> **An operation costs what it changes.** `[operations.local]` What an operation does, and what its result holds beyond its operands, grows with the cells it makes, alters or removes and those near them, never with the size of the body it is applied to. So a run of small operations costs their sum, and one changed in the middle costs the ones after it. A first finish, and an operation that alters the whole body, cost the whole body. *Today's means:* facts kept by support ([one-way.places]), a spatial index held by the finished body, and names passed on by what kept them. *Not yet:* (links), among them one copy of the body's storage per operation.

**`[one-way.places]`, "A body is finished once".** Keep the paragraph. After "derived wherever it is not", add:

> A support is what the check read, which may be less than a face: an edge, two loops, or one number that sums up a face. A fact true of every part of a region is carried to a part of it.

**`[topology.operators]` and `[failure]`**, where tier 1 is re-derived over the whole body once per door:

> Every public mutation path preserves tier 1, checked at the door's end over what the door changed. The suites also check the whole body there.

**`names/README.md`.** N1's third scope bullet becomes "What only passes an entity on, or keeps it, adds no segment", with cut, fillet, chamfer and shell added to its list. DM4's "One segment serves every operation and every seat" becomes "every gathered seat".

**No question needed: the embedding row's "trimmed pieces of operand faces are not carried".** Two faces that meet only where they share still do after one is trimmed, provided what they share is unchanged. This follows from Ev's "finish can trust other finished bodies' caches" (PR 7101). The exclusion was agent text in that PR's body. The row should change.

## 4. What truly needs Ev

1. **Does the rule bind the whole operation**, its search, names and storage, and not only its finish? Recommended: yes. The finish part is already ratified; the rest is new text that binds future work.
2. **Does a cut, a fillet or a shell pass on the names of what it keeps?** Recommended: yes. This changes what a name says, and paint follows a face as a result.
3. **May the tier-1 check at a door's end cover only what the door changed?** Recommended: yes. Ev ruled "once per public door", whole body, in PR 2305, choosing it over a narrower check. The new fact is that once per door is itself N² along a chain. It is a debug assertion, but `[profile.release]` keeps those on.

**Not questions:** grouping (state it as not built, with the reason), the index, the container, the trimmed pairs, and the order of work.

## Confidence and gaps

- **Sure:** the rule for verdicts and search; that the tool list `subtract(plate, holes)` is folded with a full gate per step.
- **Likely:** names pass through without collisions; storage inside the principle; one connected shell and one extent per face can be kept locally.
- **Unsure:** whether the upper bound on a face's reach depends only on its convex hull.
- **Would have run:** the tool-list row at 25 / 50 / 100; an edit to hole 50 of 100; delete, insert and reorder on a 10-cut chain with a fillet selected at its end; decisions per cut from N = 25 to 200.
