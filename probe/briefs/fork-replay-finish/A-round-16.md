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
