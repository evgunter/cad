# Designer report: what a run of N small operations should cost (PERF, chain of cuts)

Written from reading only; nothing was built or run. Each claim carries `sure` / `likely` / `unsure`.

## Recommendation

**The rule: an operation costs in proportion to what it changes and what it must read to decide that change. No stage of it is proportional to the body it is applied to: not the door, its finish, its names or its storage.** A run of N small operations then costs N small operations, with at most a logarithmic factor for finding neighbours. An edit at step k costs the N−k later operations, each small. (`likely` on the rule; `sure` it is the only option that leaves one way to do each thing.)

To cost that, the kernel has to treat an operation's result as its operand plus a stated change. Four things differ:

1. **A finished body shares storage with the body it was made from.** Today `Body` is a set of flat arenas that derives `Clone`, and each node's value holds a whole one. Cloning is linear in the body, and a chain of N nodes holds N whole bodies.
2. **A finish's facts are keyed by their support, and the support is finer than a face.** The plate's cap face is changed by every hole. A fact kept per face is therefore never carried on the very faces that dominate the cost. The support has to be the edge, the loop or the pair of loops a check actually read.
3. **A finished body carries a spatial index, and a many-loop face an index of its loops.** Without them, "which old cells could this new cell meet" is a scan of the body, and "is this point in the cap" is a scan of its loops.
4. **Every pass of an operation runs over the cells the lineage says changed.** This covers the output stage (merge, join), the record carry, the gate and the naming. The lineage is the statement every operation already makes of what it did with each cell (held whole, divided or removed; `[topology.records]`).

Nothing in the document changes. The evaluator changes only in what a node's value is: a body that shares storage, and a name table that is its operand's table plus the changed rows.

Grouping operations that are apart into one step, the row's second suggestion, should not be built. With local operations it gains nothing, and it is a second way to compute what the chain already defines.

## Premise check

- **The statement holds, and the tracker row's fork is not the real one.** The row's two answers, "carry what did not change" and "group what cannot conflict", are not peers. Grouping exists only because a door costs the whole body. The absent concept is the operation as a change to a finished body. (`likely`)
- **The principle is already ratified.** `[one-way.places]` says: "What a finish has shown is a fact about its support, so it is carried wherever that support is unchanged and derived wherever it is not." `[topology.tiers]` says "An op answers only for what it made" (stated between solids). So the question for Ev is not whether to carry. It is whether the rule reaches past the gate to the door, the names and the storage, and how fine a support is. I could not confirm how that sentence was ratified: the `git log -S` search did not finish in two minutes on this box and I stopped it. The orchestrator's log treats it as ratified.
- **"An edit in the middle stays cheap" is not true today.** The row's 0.39 s is for appending one hole. The memo is keyed per node by the content of its inputs (`eval/mod.rs`, "the node's input-content hash"), so editing hole k re-runs cuts k+1 to N, each on the whole body. That is about half the chain's full cost for an edit at the middle. (`likely`: I read the key's description and did not trace it.)
- **The n-ary door is itself a chain.** `nary.rs` judges member pairs, then folds `((m0 ∘ m1) ∘ m2) …`, and each step is a pair boolean that finishes its accumulation. This is why "unite the pins, then one cut" costs 34.5 s. `subtract(plate, holes)`, the form `[repetition]` already gives the author, is therefore no faster than the chain today. (`sure`)
- **The third row of the table prices one gate.** A profile of 100 loops extruded takes 0.7 s, construction and finish of the 100-hole body included. One finish of the whole body is affordable; N of them are not. (`sure`, from the brief's numbers)
- **Memory has the same shape.** N node values of size up to N make the memo of a chain quadratic. The brief does not mention it and I did not measure it. `work/perf/an-assemblys-peak-memory-grows-with-the-square-of-its-instances.md` is the same thing in assemblies. (`likely`)

## The final states

### A. Local operations (recommended)

- **What it makes true.** A chain, an n-ary fold and an edit are all sums of small steps. The fold stays the one definition of an n-ary operator, so order, names and "which step a refusal names" (`[operations.operators]`) hold by construction. Every intermediate is a finished body; nothing is deferred. The memo holds N bodies in space proportional to the changes. `[pure-model]`'s "undo, caching and diffing are free, because models are values" becomes true of storage as well.
- **What stays global, stated honestly.** A few facts have no local support:
  - one connected component per shell (tier 2);
  - a shell's role, the reading of which side of it holds material;
  - the session box, the box the run's verdicts are decided in.
  Each is combinatorial or one number. A shell that keeps a point whose neighbourhood the operation did not touch keeps its role. Only a shell the operation made is read afresh. Component counts need a walk only where the change could disconnect a shell. I would allow such a walk (keys only, no geometry at ε) as today's means and count it separately in the bench.
- **The subtle case: the cap.** Cutting hole 100 changes the cap face from 100 loops to 101. Today everything kept per face is derived again for it, including "one region per face", which compares its cycles. Under A the cap's facts are per loop and per pair of loops. The new circle is found clear of the other 99 through the face's loop index. Its facts are the only new ones. The 99 old loops' facts carry because their support, their own edges and pcurve rows, is bit-identical (`[determinism]`, "a bit-key is a proof").
- **Names.** A survivor of a boolean is named `FromA(its name in the operand)`, so every name changes at every step, and emitting the table is proportional to the names. The names are the document's meaning and should not change. The table becomes "the operand's table under `FromA`, plus the rows for changed cells", flattened when read. (`unsure`: I read `names/role.rs` and the two naming rows, not the emitters. Whether any reader needs the flat table at every node needs checking.)
- **What it leaves possible that should not be.** A fact carried on a support stated too narrowly is a wrong verdict. The carry is therefore one comparison in one place, and each check declares what it read. The orchestrator's log already plans that.
- **Reversal.** The storage and the fact keys are internal, so a later change of means is free. The rule itself is not something one would reverse.
- **Feasibility, apart from the ranking.** This is the largest of the three: arenas, `Tier3Facts`, the output stage and the name tables. It stages naturally: the gate's carry first, then the output stage, the names, and storage last.

### B. Group operations that are apart (evaluator or n-ary door)

The evaluator, or the n-ary door, proves a run of operations apart, performs them as one step and finishes once.

- **What it costs.** The body once per group, plus the small steps. This is good for the witness.
- **Why it loses.**
  - It is a second way to compute what the chain defines (`[one-way]`). The two must agree on storage, names and refusals, and `[operations.operators]` already calls an order that refuses where another builds a kernel defect.
  - Apartness is a second place that decides meetings, beside the coincidence door (`[one-way.places]`).
  - Each intermediate a person looks at is a separate evaluation of a prefix.
  - "The same refusal at the same operation" needs an argument that every finding belongs to one step. That holds only if facts are local, which is A's premise.
  - It helps only runs that are apart: not a row of fillets sharing a face, not bosses that overlap, not a single cut on a large imported body.
- **Reversal.** Easy to remove. Its names and refusals are the risk while it stands.

### C. Leave the doors whole; one finish per written operator

`subtract(plate, holes)` becomes one operation with one finish. A chain stays quadratic, and the answer to the author is "write the family".

- **For it.** It is anchored in what the author wrote, and `[repetition]` already has the form.
- **Why it loses.** Interactive work makes chains. The façade's feature list is sugar for the left-nested tree. The n-ary door needs a second algorithm beside its fold. A single small cut on a large body still costs the body. Under A the family form is fast with no further work.

### Leave as is, with the two repairs under way

Coherent, and about 1.9 times better. It stays quadratic in time and memory. The row's "100 cuts in proportion to 10" is not met.

## Ratified text I would change

- **`[one-way.places]`, "A body is finished once".** Extend it from the finish to the operation: a door's own work, its names and its storage follow the same rule. State that a support is what the check read, which can be finer than a cell. Current means: a fact per edge and per loop pair, a spatial index on the finished body, shared arenas.
- **`[failure]`, "Every public mutation path preserves tier 1 … The check runs once per public door".** As implemented this is a sweep of the whole body per door. The principle is that no torn body is observable. I would mark the sweep as today's means, so that a check over the cells a door's operators touched satisfies it. A ruling on this was already asked once (`work/perf/d1-per-op-tier1-sweep-price.md`, closed); read its answer before asking again.
- **`[topology.tiers]`, "An op answers only for what it made".** It is stated only between solids of one operand. The same sentence should hold within a solid.

## Questions I would put to Ev

1. Does "carried wherever its support is unchanged" bind the whole operation (door, names, storage), so that no stage may be proportional to the operand? Recommended: yes.
2. Is a pass over keys alone (no geometry, no verdict) allowed to stay linear in the body, as today's means for the few global facts? Recommended: yes, counted separately in the bench row.
3. Is grouping not to be built? Recommended: not built.

## What I would have measured

- One cut at 24, 49 and 99 holes, split by stage: door, output stage, gate, record carry, naming, and the evaluator's own work around the kernel call. Any stage whose instruction count grows with N is a violation of the rule and a unit of work.
- Peak memory of a 100-cut evaluation with its memo.
- An edit to hole 50 of 100 against a prior evaluation, to confirm the premise correction.
- How much of one cut at 99 holes is spent on the two cap faces.

## What I assumed or could not check

- That the lineage (`Descendants`, `BooleanNaming`) names every changed cell completely enough to drive all passes. (`likely`)
- That no reader depends on arena iteration order in a way shared storage would disturb. Shared chunked arenas can keep order exactly. (`likely`)
- I did not read how a face holds its loops, nor the embedding question's branch (`embedgate/gate`), which the log says already has a carry comparison.
- I did not read NAMING-DESIGN; `docs/NAMING-DESIGN.md` does not exist at that path.

## Off the question

- `docs/DESIGN.md` `[identity]` cites "NAMING-DESIGN" with no path, and no file of that name is in `docs/`. The companion table should say where it lives.
- `work/perf/a-chain-of-cuts-re-checks-the-whole-body-at-every-cut.md` says "Editing is fine" on the evidence of an append only. It needs the mid-chain measurement or a narrower sentence.
- The doc comment on `run_members` in `crates/verbs/src/run.rs` says "union or intersect", while `nary.rs` also folds a subtract. One of the two is stale.
- The row `a-unions-fold-of-a-family-grows-faster-than-its-members` names an unmeasured candidate: `NameTable::project` is called once per member over the whole family table. That is quadratic in the evaluator whatever the kernel does, and a unit of its own under the rule.