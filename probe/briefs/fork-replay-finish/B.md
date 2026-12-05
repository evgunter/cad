## For Ev

**Recommendation (likely): do not change what the `Dual` finish runs. Say what a finished `Dual` body is, fix the three texts that say something else, and close the one hole that is really open, which is test code.**

**What it is.** A body at the `Dual` scalar is a first-order jet of a one-parameter family of bodies: its value channel is a body, its tangent channel is a velocity of that body at fixed combinatorial structure. "Finished" (passed every tier of the at-rest gate) is a property of the value channel only, and at a dual it is *inherited, not derived*: the evidence is the base-scalar build of the same inputs (the "build of record"), where the gates ran. So:
- a consumer may rely on everything tier 3 (the geometric tier: residuals, wedge angles, positive volume, session box, maximal edges and faces) establishes, about the value channel;
- it may rely on nothing about the tangent channel, and reads no verdict or contact record from the dual body itself;
- this holds only for a dual body reached through the record-bound evaluation. `topo` alone cannot see the record, so inside `topo` the type states an assumption, not a verdict.

**Premise check: the row's claim that "nothing ties a Dual finish to an f64 finish" is wrong for production, right for tests.** (sure)
- Production: `editor_core::evaluate_recorded` is a dual's only evaluation door (`evaluate` is bounded on `OwnRecord`, which no dual meets). It takes the base evaluation, refuses every node unless the record is a build of the same document pin, tolerance and options, and refuses each node the record built no value at. A CI gate (`dual-doors-only-through-the-record.sh`, passing today) holds that no other production code names a concrete dual. Same structure then follows from determinism (D9: the value channel is the base run bit for bit), not from a per-body check; drift is caught at the report, as you approved on PR 5689.
- Tests: 16 `topo`, 16 `sweep` and 21 `topo/src` test files call doors at a dual directly, with no record. The row's reproduction is one of these.
- Reproduced on today's main: a brick with one edge split at its midpoint is refused at `f64` (`JoinableVertexAtRest`) and finished at `Dual64`. Two more of my choosing: a brick built inside out (`NegativeVolume` at `f64`) and a brick at z = 1e30 (`OutsideSessionBox` at `f64`) are both finished at `Dual64`. (sure)
- This question is already filed and parked: `work/onecopy/should-topos-dual-doors-take-tier-3-evidence-by-type.md`, waiting on you, with no PR ever opened for it. This report is that question.
- The blend branch the row describes was unreachable at every certifying scalar; the dual did not create it, it was only the one way to execute it. (likely)

**The final states.**

1. **Tier 2 at a dual, the claim inherited through the record (recommended).** Today's code, with its words corrected (below) and the test hole closed (choice B).
   - Makes true: one place where the claim is asserted; a dual never runs a gate; no correspondence between the two builds beyond identity of inputs.
   - Leaves possible: a caller that reaches `topo` at a dual outside the record path, through a gap the gate names (a macro, a renamed alias), gets readers that read wrong silently (a torus assumed to have R > r, an edge assumed on its carrier). Reversible.

2. **A witness by type** (the parked option): a dual finish takes the record's finished body for the same step and compares bits. (lean against, likely)
   - This is the per-node anchor you questioned away on PR 5689 ("why does it still need to find its anchor / maintain a correspondence like this?"), now per body.
   - A type can require *a* finished base body; it cannot require the right one without the bit comparison. So it is either a token that restates the gate, or D9 re-checked on every body.
   - A Boolean or a split finishes intermediate bodies inside one step; the record holds none of them, so the guarantee has holes exactly inside the doors unless the base build keeps every intermediate.

3. **Run tier 3 at a dual, whole.** Not possible: residual certification and volume need lanes a dual cannot hold, by your own type-level rule. (sure)

4. **Run the tier-3 checks a dual can decide** (maximal edges, maximal faces, session box). (against, likely)
   - "Finished" would then mean a third set of bodies. The premises consumers actually lean on (edge on carrier, R > r) are the certified ones it would still skip.
   - In production it re-decides bits the record decided, on every one of E4's passes.

5. **Finish the value projection at the base scalar.** Semantically the cleanest: one sentence at every scalar, "its value channel passed tier 3". (against, likely)
   - A dual's edges carry no certificate, so the projection must re-certify every edge: a full base build's certification per pass, repeating the record. With the record used as its memo, this is state 2.

**Choices for you.**

- **A. Close the parked question as state 1, no witness.** Lean yes (likely).
- **B. Tests.** Lean yes (likely): every test that holds a finished dual body gets it from one test-support door that runs the same generic fixture at the base scalar first and requires it to finish and to agree on value bits; the gate reads test code too, with that door as its home. Then the split brick cannot be held at a dual anywhere. Alternative: leave tests free, on the ground that a direct dual test owns its own premise; the cost is that a probe can again run consumer code on something that is not a body.
- **C. Ratified text I would change** (all are text; none changes behaviour):
  - DESIGN `[scalars]`: "a dual's finished body is a replay's, tier 2 alone, with no verdict to read". Consumers do read tier 3's premises through it. It should say the verdict is the record's and the dual's own finish runs tier 2 alone. Provenance: you approved the tier-2 replay on PR 6326 (2026-11-02) as part of an agreed recommendation; the words are agent-written.
  - DUAL-DESIGN DL3: "Nothing pairs the two evaluations node by node" (PR 5689, written after your questions). Since PR 6735 a dual run refuses each node its record did not build. That PR was an orchestrator's ruling with no comment from you. I think the refusal is needed (without it a pass runs `topo`'s readers on bodies tier 3 refused, and they read wrong or panic before the report discards the result), but DL3 should state it, and it is yours to accept. (likely)
  - `topo`'s tiers page says nothing of a dual; it should carry the definition above.

**One thing BOXFINISH already owns.** `Replay` means two things today: at the box scalars (`Interval`, `Sym`) an unfinished leaf that no door accepts until it is finished; at a dual the finished body every door accepts. Deleting the box-scalar leaf switch leaves it one meaning; it should then be named and documented as the jet of a finished body. (sure on the two meanings)

**A measurement that would decide B:** run every dual test fixture in `topo` and `sweep` at `f64` through `finish`. None refused: B costs nothing and holds at once. Some refused: those tests pin behaviour on non-bodies, and each is a finding.

## For the orchestrator

**Errors in the brief.**
- "Nothing in the code relates a `Dual` finish to a finish of the same structure" is false in production (see premise check). `Replay`'s own doc ("A tier-3 premise at a dual") already states the contract, cites the gate and cites the parked ruling. The row's author appears not to have read it.
- The STRUT row the brief calls open is `status: closed` (PR 7924).
- The row's three candidates map to states 2, 4 and 1 above.

**Provenance, checked.**
- DL3's heading sentence: `fbcf8ecb6b`, PR 1146 (2026-08-29), ratified in conversation.
- "build identities are equal" and "Nothing pairs…": `95b91ef59e`, PR 5689 (2026-10-25). Ev's own words there: "it was supposed to be impossible at the type level for a dual to enter into certification"; "surely if the dual value drifts it'd be a bug that we should catch"; "it feels like we shouldn't be reverse engineering the cache keys"; "why does it still need to find its anchor / maintain a correspondence like this?"; approval of the no-anchor answer. Fork row 196.
- Tier-2 `Replay` as the dual's finished type: fork row 240, approved on PR 6326.
- `evaluate_recorded`: `af9b068667`, PR 6735; the comment thread is empty.

**Runs.** One temporary test file under `crates/topo/tests`, removed; `git status` clean. Target dir `/home/user/designer-scratch/target`. Gate script run: OK, 860 files.

**Not checked.**
- Whether a `Dual<Interval>` run bound to an `Interval` record would read leaves that are still tier-2 replays (the box-scalar switch). No production code evaluates at `DualInterval` today (the gate's homes name `Dual64` only), so it is latent. It becomes moot when the switch is deleted.
- I did not read all nine premise sites; I took PR 6735's table as its author's account.
- I did not run the fillet half of the reproduction; its branch is deleted.

**Defects off the question** (not filed: I push nothing).
- `validate.rs`, `joinable_at_rest_errors` doc: "so the dual result gate asks it too". Nothing at a dual calls it; its one production caller is tier 3. Stale.
- `finish.rs` module doc and `Replay`'s first line say "carries no verdict, so nothing that reads a verdict accepts one", while the same type implements `FinishedBody` and every door accepts it. Goes with choice C.
- `Replay::moved_by` asks the session box at a dual (a tier-3 family) while the dual finish asks none of tier 3, so a far brick finishes at `Dual64` and is refused only when moved. Either the move's ask at a dual exists for log parity and should say so, or it is a tier-3 decision DL3 says a dual does not make. Unsure which; worth a row.

**If Ev takes B**, the unit is: a generic-fixture trait in `topo::test_support`, the paired door, the gate's test-code reading, and the measurement above as its first step.
