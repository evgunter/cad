## For Ev

**Recommendation (likely): your suspicion applies to the word, not to the mechanism. A dual body should not be called "finished". "Finished" is a property of the body the build of record made; the dual body is a tangent vector at that body. So the dual's own step should check nothing, and the one thing a dual run needs from the record is the fact PR 6735 already reads.**

**What a dual body is, and what it is for (sure).** E4's sensitivity driver (`stackup.rs`) needs ∂m/∂p: m is one measured quantity (a volume, a distance), p is one document parameter. It gets it by forward-mode differentiation: the same build program is run at `Dual64`, with p seeded. Two things are read at the end, both off the measured node: its tangent (the answer) and its value half, which is compared bit for bit with the `f64` record's (the drift check you approved on PR 5689). No body is read as a shape. In your terms:
- The build is a map from parameters to bodies. Each door (Boolean, split, blend, …) is a map f from bodies to bodies, defined only on bodies that passed the gate ("finished": its domain).
- The dual run evaluates the pushforward df at a point (b, v): b is the value channel, v the tangent.
- So the value channel is not a second shape. It is the base point b, and forward mode cannot run without it: every branch a door takes is decided on b.

**Where your suspicion holds (likely).** "Finished" is a predicate on bodies (on B). It is not a predicate on tangent vectors (on TB). Today the code puts it on the dual anyway. `AtRestPolicy::Finished` at a dual is `Replay`, and the dual's `finish` runs tier 2 (the topology checks) on the dual body as if it had a standing of its own. My round-1 definition ("finished at a dual means its value channel was finished by the record") was the value channel standing in for the dual so that one word fits both scalars, which is what you suspected.

What a door at a dual needs is not that its operand is finished. It needs df to be defined at (b, v), that is, b in f's domain. That is a fact about b, and the record already established it.

What each reader inside a door takes from the operand at a dual (checked, likely):
- the body's numbers, to compute;
- the domain condition (for example a torus with R > r, or an edge on its carrier) to read correctly;
- never a verdict: every verdict reader takes `AtRestBody`, which a dual cannot have.

**Provenance.**
- "a dual's finished body is a replay's, tier 2 alone": PR 6326, approved in passing. Your comments there were on the refusal's arms.
- "never read as a shape": PR 5689, agent text written after your questions.
- The dual running through the scalar-generic doors is the ratified dual contract (DL1 "the tangent bundle of the T build"; `[scalars]`). Your 5689 comment accepted values in the computation where they are needed for something legitimate.

**The final states.**
1. **(Recommended) A dual has no standing of its own.**
   - The doors' type `Finished` is renamed to what a door takes, its operand. It is `AtRestBody` at the certifying scalars; at a dual it is `Replay`, "a recorded step replayed with a tangent".
   - The dual's step completes the pcurve rows (construction the replay must repeat bit for bit) and runs no gate. That drops tier 2 and the move's session-box ask: re-deciding any part of the record's verdict is the third set of bodies we rejected for tier 3, and tier 2 is no different.
   - The domain condition is the one per-node fact a dual run reads from the record: *a dual runs a node only where its record built one* (PR 6735).
   - Makes true: "finished" means one thing, at every scalar that has it.
   - Leaves possible: a replay that branches differently from its record (a determinism break, D9). That is caught by the drift check and by a test comparing structure, not by a gate.
2. **(Round 1) The same code, with "finished" defined at a dual by inheritance.** Rejected: it keeps the word your suspicion is about, and it keeps tier 2 running at a dual, which by our own argument restates the record.
3. **No dual through the kernel**: each door gets a hand-written linearization (a shape derivative) over the `f64` body. Rejected: a second implementation of every door, kept in step by hand. This is the tangents-only option (ii) both designers withdrew on 5689.
4. **A witness by type** (the parked question: the dual's step takes the record's body and compares bits). Rejected, as before: it is the per-node anchor you questioned away on 5689.

**Decisions.**
- **A.** A dual body is a tangent vector at a body the record built. "Finished" is not said of it, and the type doors take is renamed so that at a dual it names a replay. Yes (likely). Rejected: state 2.
- **B.** The dual's step runs no gate (no tier 2, no session-box ask on a move); it only repeats the construction. Yes (likely). Rejected: keep tier 2 as a cheap tripwire. It is still a partial verdict at a dual, and drift belongs to the comparison test.
- **C (your 4).** PR 6735's rule becomes the definition of a replay in DL3: "a dual runs a node only where its record built one. It reads nothing else of the record: no body, no value, no key". Context: without it, a door runs at a dual on a body the gate refused, and its readers answer wrongly or panic before the report discards the result. Yes (likely).
- **D (your 2).** Close the parked witness-by-type question: no. Context: that question asked whether a dual's step should be handed the record's finished body to prove the domain condition by type. C gives the condition per node from the record's outcome alone. Yes (likely).
- **E (your 3).** Tests: a dual body in test code comes only from a test door that builds and finishes the same fixture at `f64` first, then replays it, and the CI gate reads test code. Context: the original defect was a test that made a dual body production cannot make (an unjoined split edge), and a blend branch grew for it. Yes (likely).
- **Waits on no measurement.** If the commissioned comparison finds a structural difference between a replay and its record, that is a defect at the door that diverged, and the comparison stays as a corpus test.

## For the orchestrator
- This supersedes my round-1 text edits. DESIGN `[topology.tiers]` and `[scalars]` lose "finished … replay's" and say the operand at a dual is a replay with no standing. DL3 takes C's sentence. topo's tiers page gets state 1's paragraph.
- Not checked: whether any door's own code panics, rather than misreads, on a tier-2-invalid body. That matters only off-record, and E closes off-record.
- Not sized: the rename `Finished` → operand across the generic doors (cost, not a ground). `FinishedBody`'s methods (`moved_by`, `records`) stay as they are.
- B removes the move's ask at a dual. `MOVE_LOGS_ITS_ASK`'s log-parity purpose (unread) goes with it, or moves to the record.
