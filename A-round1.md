# Report: what a run of N local operations should cost

## Recommendation

**An operation decides only what it changed. Everything else about its result is its operand's: shared, not copied, and not decided again.** A run of N operations that each touch a bounded part then costs N times one of them, times a logarithm for finding what is near, instead of N².

Four things follow. Together they are one design.

1. **Verdicts by support.** A finished body holds each check's answer beside its *support*, the exact data the answer was read from. A result keeps every answer whose support it left alone and derives the rest.
2. **Search from the change.** A search for what the operation touches starts from the tool and the cells it changed, through a spatial index the operand holds. It is not a walk over the body's cells.
3. **Shared storage.** Result and operand share every unchanged block of storage. So "unchanged" is seen by the block being the same one, and a chain's memory also stops growing as N².
4. **Names of what is kept stay as they are.** An operation that has one input it keeps (a cut's body, a fillet's, a shell's) passes that input's names on, and names only what it made or altered.

Confidence:
- **1 and 2: sure.** They extend a ratified principle, `[one-way.places]` "A body is finished once" ("carried wherever that support is unchanged").
- **4: likely.** It changes what a name says, so it is a question for Ev.
- **3: likely.** It is the only one that adds machinery. The alternative is "Flat storage" below.

**Suggested questions for Ev:** (Q1) the rule in bold, as a clause under `[operations]`. (Q2) the names. Storage and index are today's means and need no ruling.

## Premise check

- **The document can already say "these holes are one cut", and the brief's table omits that row.** `Subtract { from, tool }` takes a list or a whole family of tools (`node.rs`; `[repetition]`: `subtract(plate, holes)`). "N pins united first" is a different document. The list does not escape the cost today: `run_members` (`boolean/nary.rs`) folds the tools with a full pair boolean and full gate per step, after judging each pair whose boxes meet (sure, read). I would have measured this row first.
- **So grouping is not the missing concept.** A group still runs steps on a growing body. What is missing is an operation whose work is local, and that fixes both the chain and the list.
- **"Each operation touches a small part" hides one large thing.** Each through-hole trims both caps, and a cap at hole 100 has 99 other holes in it. A carry keyed on "this face is unchanged" redoes both caps every time and stays N². The support has to be smaller than a face. This is the crux.
- **The cost is not only checking.** A cut also:
  - clones both operands (`through_the_join`);
  - builds a box for every face and a fresh tree (`face_tree`, `reduce.rs`);
  - reads holdings for every face (`Holdings::of_records`);
  - wraps every name.

## Why the whole-body work is unnecessary, check by check

*Support* is a set of cells, plus at most a few **summaries**: one value per face, shell or body, kept in a tree so that a local change updates it in logarithmic time.

| What the gate asks | Its support | After one more hole |
|---|---|---|
| An edge lies on its carrier, a corner on its plane | that edge or corner and the surface | new cells only |
| Two faces meeting at an edge should be one | that edge and the two surfaces | new edges only |
| The angle at an edge, judged at how far its faces reach | the edge, both surfaces, and the faces' **extent** | carried if the extent is unchanged |
| A face is one region | near pairs of its loops | the new loop against its neighbours, by index |
| Two faces meet only where they share | the pair and what they share | near pairs holding new boundary |
| A shell is connected | see below | local |
| Volume sign, session box | a sum, a maximum | a tree of partial sums |

Three points decide whether this works:

- **Extent must be one value per face.** Today each edge asks how far the farthest boundary vertex of its two faces is from its own middle (`WedgeReach`), so every cap edge reads the whole cap. The farthest vertex from any point is a corner of the convex hull, so a hole strictly inside the hull changes no edge's lower bound (sure). The upper bound reads the face's cover, and I did not check that it depends on the hull alone (unsure). If the hull does change, an answer still stands over a range of reaches, so a face can hold the reach at which its first answer would lapse (likely).
- **Some answers survive trimming.** "These two faces meet only on what they share" stays true of any part of either face, provided what they share is unchanged. So the caps' answers carry through a cut. The embedding row says the opposite ("every pair with a face the door trimmed" is asked again); see ratified text. "One region" and extent do not survive trimming and are re-read.
- **Connectedness is local unless a face was removed or divided.** If every trimmed face stays one piece and no face or shared edge is lost, what was connected still is. Otherwise search outward from the pieces in step and stop when they meet or the smaller is exhausted. The worst case is the size of the smaller side.

**Worked example: hole 100.** The index returns the two caps. The cut adds one wall and two loops. Checked: the wall, its edges, the new loops against nearby loops, and the wall against nearby faces. Carried: 99 walls, 4 sides, all their edges, and the caps' answers about them.

## What stays true

- **Every result is a finished body.** Nothing is deferred. Its verdict is the one a fresh finish gives, except that a search's work cap counts only what is asked, which Ev accepted in PR 7101.
- **Refusals stay at the operation that caused them**, since every operation still finishes its own result.
- **Deterministic.** Kept cells keep their keys, sums use a fixed-shape tree (`[determinism]`), and an index only proposes candidates, sorted by key before they are read.
- **A middle edit stays cheap.** It re-runs the later operations, each now local.
- **The check on all this is a test, not a run-time mode:** finish the same body from scratch and compare verdicts and kept facts. That path has to exist anyway for sweeps and imports.

**Not made impossible:** a check that reads more than its stated support would carry a wrong answer. Hand each check a view that exposes only its support, so an undeclared read does not compile (likely feasible; not prototyped).

**Honest limit:** an operation that touches everything still costs everything, as does the first finish of a body.

## Names (Q2)

**Proposal: an operation with one kept input passes that input's names through. `From { read, of }` ("carried in through this read") is used only where several inputs are gathered.**

- Today a cut rewrites each kept entity's name as `From` around the old one, so step k writes every name again, k layers deep.
- `REFERENCES.md` DM4, "Why not a chain of pairs", already calls this a defect: "a name would record how deep its body joined, and removing one body would rename all that joined before it". It cures it for lists only. A chain of cuts or fillets still has it: delete cut 5, and a fillet selected after cut 60 loses its edge.
- It follows from the names' locality rule NS3 ("a feature added elsewhere renames nothing that survives") and N1's "what only passes an entity on adds no segment". Split, mirror and placement already do this. Cut, blend and shell do not.
- No collision: the tool's entities still carry `From { tool's read }`. `A − copy of A` stays distinct because only the tool's are wrapped.
- `∪`, `∩` and `⊔` keep the wrap, because their inputs are a set with none privileged. Their table can be held as "the operand's table under this read, except these rows", so a step writes only its own rows. Reading one name through k chained pair unions costs k. The list form avoids that.
- **Cost to weigh:** a name no longer mentions the operations it passed through, so "why did this vanish" must walk the read's chain of operations instead of the name.

## Alternatives

| Final state | Why it loses |
|---|---|
| **The evaluator merges a run into one operation, checked once** | A second way to evaluate the same document. It covers only runs proven apart, and must rebuild per-step names and refusals. Showing step k needs its body anyway. An edit re-runs the group. |
| **Check only bodies someone looks at** | A refusal would depend on what was viewed or move to a later operation, and operators would read unfinished operands. Contradicts "a body is finished once". |
| **Ask authors for a list or a profile with holes** | Good advice for holes, and it exists. Says nothing about fillets, bosses or mixed features, and the list costs the same inside. |
| **Carry per unchanged face only** | The caps change at every cut. Bounded by the brief's 1.9 times. |
| **Flat storage: local decisions, but copy the body** | *Defensible.* No new container, and copying is cheap per cell. But every step's body is kept, so memory stays N², and finding what is unchanged is a whole-body comparison. I lean to sharing. It is easy to add later behind `Body`'s accessors, so it can wait for a measurement. |
| **Leave it** | Coherent only if parts stay under about 100 features. `work/perf/plan.md` assumes hundreds of features and thousands of faces. |

## Ratified text to change

This checkout's history is shallow, so provenance is from PR 7101 where I cite it and otherwise unchecked.

- **`[operations]`: add the rule.** `[one-way.places]` keeps its sentence and points to it.
- **`[topology.operators]`, "whole-body tier-1 re-derivation once per public door".** Narrow it to the cells the door changed, with the whole-body check in tests. It runs only with debug assertions on, but `[profile.release]` turns them on. `d1-per-op-tier1-sweep-price` closed on once per door because narrowing "weakens what is checked". The new argument is that once per door is itself N² over a chain. The gate's own structural pass (`validate_closed`, in every build) needs the same change.
- **`a-finish-carries-the-embedding-facts-of-unchanged-face-pairs`, "trimmed pieces are not carried".** Ev's words were "finish can trust other finished bodies' caches". The trimmed-face exclusion was agent text in the body Ev answered. Ev also asked there whether any chain grows faster than what the user wrote, thinking not, and was told that a face trimmed at every step does. The plate is that case.
- **`names/README.md` N1 and `REFERENCES.md` DM4**, if Q2 is yes.

## Order of work, if accepted

1. Verdicts by support, starting with extent as a face value.
2. The index kept on the body, and the join started from it.
3. Names and holdings as "what changed".
4. Shared storage.

**Accept on counts, not seconds:** decisions taken per cut (the predicate counters) should be flat from N = 25 to 200, for the chain, the tool list and a row of fillets.

## Not measured (I would have)

- `Subtract` with 25 / 50 / 100 listed tools.
- The chain with debug assertions off.
- Copy time and retained memory against body size, which decides step 4.
- How much of the contact reads (138M to 513M) and `bool_connect` (135M to 461M) is candidate-finding rather than reading true neighbours. I did not trace either. Both grow about as the face count does, which fits a whole-body walk (likely).

## Off the question (nothing filed)

- **Shell and blend wrap their survivors in `From`; split and mirror pass them through.** One rule, two treatments. Belongs to REFS if Q2 is no.
- **DM4's heading says "subtract a pair"** while its text gives subtract a tool list.
- **`a-unions-fold-of-a-family-grows-faster-than-its-members` cites stale lines** (`wire_combine` at 3359, now about 5220).
- **`index` keys:** when the large body is a union's later member it is grafted whole at that step. The larger operand should keep its keys. This matters only for the pair chain `new ∪ accumulated`.
