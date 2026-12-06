# PR 8350, round 17: each other's reading of the counts (to designers A and B, the same text)

From the BOXFINISH orchestrator. Round 16's two replies are below, whole. They agree on what the counts end (both earlier thresholds; filling rows operation by operation beyond about eight parameters) and on what is still undecided (the time test). They part on what state 1 needs in order to hold on memory, and one of you now leans to the first fallback. Probe 3's read notes are not in yet; nothing has come from the owner.

**What I ask (≤ 50 lines, ONE message):**
1. What in the other's reply moves you, and is your own argument answered? In particular:
   - B says dropping a step's working rows or tape at the step's end requires that the build can LIST the numbers the step's result keeps, and that nothing in the tree can list a body's numbers today. A: is that a requirement of the state you signed, and where does the text say who lists them?
   - A says numbers that enter from plain-`f64` arithmetic outside the scalar (the bracket reads followed by `f64` math, the three composite functions) carry no identity, so under the signed DL3 they read "no derivative", and that this may forfeit most sensitivities whatever the time test says. B: does the first fallback (derivatives inside each number) have the same hole at the same entries, or does it carry a tangent through them as today's dual does, and what does that say about which state the hole belongs to?
2. State where you stand now in one line each: which state, on what condition, and how sure.
3. The condition under state 1 ("memory and time hold") now has two proposed wordings. Give ONE you would both sign, or say what fact decides between them.
4. The list of what the read notes must say before the state can be called: merge your two lists into one, in the order that decides most.

As before: do not name yourself or any model. If your recommendation to the owner changes, lead a `For Ev` section with the decision.

---

## Designer A, round 16

## For the orchestrator

My recommendation to Ev does not change, so there is no `For Ev` section. Labels: **[M]** measured, **[C]** computed from a measured count, **[A]** assumed.

**1. What the counts decide, by the thresholds stated before them.**
- **Memory holds for state 1, but only if each step's tape is pushed and then dropped before the next step.**
  - Largest single step: 29.7 M operations [M], so 475 / 713 / 950 MB at 16 / 24 / 32 bytes per operation [C]. That is under 2 GB at every byte size; the byte size itself is [A].
  - Tour plate's largest step: 3.04 M operations [M], so 49–97 MB [C].
  - The largest document's whole-build tape is 1.67–3.34 GB [C]. Over 2 GB at 24 bytes or more, so a "keep the whole build's tape" variant is out.
- **Two earlier positions end:**
  - My round-8 "tape ≤ 10× the step's output body" (already dropped) would have failed at roughly 2,600:1 [M].
  - The round-9 "recorded build alone ≤ 2× plain `f64`" (dropped by both of us) fails on the floor alone: 2.86× [M], with nothing yet written to a tape.
- **The time test is not decided.** It needs today's dual wall time and the distribution of n, the number of parameters (read notes (b) and (d)).

**2. What state 1 costs.** Assumptions:
- Every number stored in a node's value has a row of n derivatives, kept until the report reads it.
- Intermediates have rows only inside their step.
- Tree, today: node values hold `Arc<T::Finished>` (Q0 note, `Framed`). The count of stored numbers is taken from those values [M]. A number does not carry an identity yet: `Probe(pub f64)` has no identity field, so the identity has to be built.

| | median doc | largest doc | tour plate |
|---|---|---|---|
| Kept rows (stored numbers × n × 8 B) [C] | 1,383 numbers [M]: 11 KB × n | 65,738 [M]: 526 KB × n | 3,199 [M]: 25.6 KB × n |
| Tape mode, transient per step (tape plus one 8-byte scratch row per operation for each parameter's push) [C] | whole doc 1.34 M ops [M]: ≤ 32–54 MB | 29.7 M ops: 0.71–1.19 GB | 3.04 M ops: 73–122 MB |
| Fill-as-you-go, transient per step (rows for every operation, held to the step's end) [C] | ≤ 10.7 MB × n | 238 MB × n | 24 MB × n |

- Kept rows are negligible at any n.
- **New point:** in the fill-as-you-go mode, intermediates' rows cannot be freed as their values die. `Real` requires `Copy` (checked, `crates/geom-core/src/real.rs`), so a number holding an identity has no `Drop` and cannot release its row. Rows therefore live until the step ends, and this mode fails 2 GB on the largest step at n ≥ 9 [C].
- Tape mode's memory does not grow with n if the push runs one parameter at a time.
- So the way rows get filled is still the build unit's choice, but n now decides it: fill-as-you-go while 238 MB × n fits in 2 GB, the tape beyond that.
- **Time** [A on dual cost]:
  - Recording costs at least 2.86× `f64` [M] in tape mode, before the pushes.
  - The budget is one `f64` build plus n dual runs. If a dual run is 1.5–2× `f64` [A], the budget is 2.5–3× at n = 1 and 4–5× at n = 2.
  - So state 1 likely ties or loses at n = 1 and wins from n = 2 [A].
  - Fill-as-you-go has no tape to write, but costs n multiply-adds per operation; its rate is unmeasured.

**3. Text: one change. The condition for state 1 gets its wording.** In the signed text's "Which text Ev's answer and the probe pick", state 1's "memory and time hold" becomes:

> memory and time hold: with each step's working rows or tape dropped at the step's end, the largest single step's transient memory is at most 2 GB; and the build with its rows filled takes no longer, summed over the tour and the dual corpus at each document's own n, than one plain `f64` record plus n dual runs.

- The words "summed over" are new. Without them a single n = 1 document could send the whole design to fallback.
- Nothing else in the signed text changes.

**4. What I still need from the read notes before calling the state.**
- **(a)** Can a scalar that carries extra data beside its value hold the gates' certificates? If not, it is the last fallback, whatever the numbers say.
- **(b)** Today's dual wall time against `f64`. This settles the time test, at least at n = 1.
- **(d)** The distribution of n. This settles the time test and which way rows get filled.
- **(c)**, the one that worries me most. The count shows arithmetic done on plain `f64` outside the scalar: `Bounds::lo()/hi()` reads followed by `f64` math, and the three composite functions running `f64` bodies (373 k calls [M]). Every number made that way enters with no identity, so under the signed DL3 its derivative reads "no derivative". If such numbers lie on the path of most measured quantities, state 1 forfeits most sensitivities. That is not a cost the time test sees.
  - I need from (c): how many stored numbers trace back to such an entry, and how today's dual gives those numbers a tangent (DL5.2's re-entry rule).
  - If today's dual carries a real tangent through those re-entries, the recording scalar needs the same derivative rule at each entry point. Each composite function would need its own rule or a generic body.

---

## Designer B, round 16

## For Ev

**The counts do not yet call state 1, and they move my lean toward the first fallback (derivatives carried inside each number). One requirement of state 1 was hidden in the text we signed; it is stated below.** (likely)

- The counts' main fact: a build does about 2,600 arithmetic operations for every number it keeps. A table beside the body has to give every one of those intermediates a row or a tape entry and then throw it away. Derivatives carried inside the number cost nothing for intermediates: they live and die with the number.
- The hidden requirement: to drop a step's intermediates at the end of the step, the build must be able to list the numbers the step's result keeps. Nothing in the tree can list the numbers of a body today (the probe's earlier note: nothing maps an edge record or a pcurve row). Without that, the tape is kept for the whole build.

## For the orchestrator

**1. What the numbers decide, by thresholds stated before them.**
- *Ended:* the other designer's "tape at most 10× the step's output" (2,600:1; already dropped). My round-8 "the recorded build is at most 2× the plain `f64` build": counting alone is 2.86× on the corpus and 3.10× on the tour, before anything is written. I replaced that test in round 9, but I stated it first and it fails.
- *Held:* "the largest single step's transient memory is at most 2 GB", in tape form: 29.7 M ops × 16 to 32 B = 0.48 to 0.95 GB (computed from a measured count).
- *Ended for larger n:* filling rows operation by operation. 29.7 M ops × n × 8 B = 238 MB × n, over 2 GB once n > 8 (computed).
- *Not decided:* the signed time test (against one `f64` record plus n dual runs). It needs today's dual run time and n.

**2. What state 1 costs.** Assumptions, each marked:
- (A1, would have to be made true) Every operation result in a step has a tape entry until the step ends; the tape is then pushed one parameter at a time (ops × 8 B working space, reused) and dropped. This needs the step's kept numbers listed at the step's end, so each gets a lasting identity and row. Nothing maps a body's numbers today (`M27-Q0-note.md`, point 2b). The geometry traversal that moves a body (`topo::transform::map_isometry`) maps by meaning, not number by number.
- (A2, true in the tree) Steps exchange only node values, held objects (`M27-Q0-note.md`, point 4), so no step reads another's intermediates.
- (A3, assumed) 16 to 32 B per entry; n up to about 10.

| | ops (measured) | largest step (measured) | transient tape, A1 (computed) | whole-build tape if A1 fails (probe's figure) | kept rows, n = 10 (computed) |
|---|---|---|---|---|---|
| median document | 1.34 M | not given | at most 21 to 43 MB | 21 to 43 MB | 1,383 × 80 B = 0.1 MB |
| tour plate | 6.13 M | 3.04 M | 49 to 97 MB | 98 to 196 MB | 0.26 MB |
| largest document | 104.3 M | 29.7 M | 0.48 to 0.95 GB | 1.67 to 3.34 GB | 5.3 MB |

- Time (assumed, from the measured floor): a taped build is at least 2.9 to 3.1× `f64` for the bookkeeping alone. Writing the entries adds more: the corpus tape is 10 to 21 GB against 2.31 s of `f64` work, so memory traffic alone is likely another 1 to 3× (assumed). Each push reads that tape once per parameter. I expect a taped build of 4 to 6× `f64` plus n pushes of roughly 0.5 to 1× each (assumed, not measured).
- The first fallback on the same counts: no tape, no listing, no identity. Each operation does K more multiply-adds; a body holds 1 + K numbers per kept number (largest document: 65,738 × 8 B × (1 + K), under 5 MB at K = 8, computed). Its time is priced by today's dual run against `f64`, which the probe has been asked for.

**3. The signed text.** No sentence of the state-1 text changes. One condition should be worded otherwise. "Memory and time hold" becomes: "the largest step's transient memory is at most 2 GB where the build can list the numbers a step's result keeps, and otherwise the whole build's tape is at most 2 GB; and the build takes no longer than one plain `f64` record plus n dual runs." On the second wording the largest corpus document fails at 24 B or more per entry and passes at 16 B.
- For Ev to weigh, since it bears on the type argument I made in round 12: the listing state 1 needs is the same "visitor over every stored record, kept in step by hand" that I counted against a parallel table in round 10. If it has to be built anyway, it also makes the literal `(d, certify(b))` split possible from an inline build. If it is not built, state 1 is the whole-build tape.

**4. What I need from the read notes before calling the state.**
- Whether the numbers of a node's value can be listed, or what building that takes (decides A1).
- The wall time of today's dual run against `f64`, with gates and without (prices the first fallback and the time test).
- The distribution of n (K for the fallback; whether n > 8 occurs).
- Which certificate fields hold scalar-typed numbers (under the fallback they would hold derivatives).
- Bytes per tape entry as the probe would actually write one (16 against 24 decides the largest document if A1 fails).

**Where I stand:** state 1 if A1 can be made true at a cost the owner accepts and the time test passes; otherwise the first fallback, which these counts favour on both memory and time. Unsure which; I would not call it before the notes above. I expect the other designer may read the counts as passing state 1 on memory; A1 is the point I would ask them to answer.
