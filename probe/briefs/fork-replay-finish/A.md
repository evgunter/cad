## For Ev

**Recommendation (likely): leave the dual finish as it is: tier 2 only, no tier 3, no record handed to it. Instead, write down what a finished body at a dual *is*, and close the one way a body the record would refuse still reaches the kernel's doors at a dual. That way is test code, not the finish.**

Terms. *Tier 2* is the closed-surface checks (topology plus the scaffolding). *Tier 3* is the geometric checks at rest, which include check 11: maximal edges, meaning no vertex where two edges on one carrier could be joined. *Replay* is the type a dual's finish returns: it has passed tier 2 and carries no verdict. *Record* is the base-scalar (`f64`) evaluation of the same document that a dual evaluation is bound to (`editor_core::evaluate_recorded`).

**What a finished body at a dual is (the definition to adopt, likely).** It is a body whose value channel is, bit for bit, a body its record finished: tier 3 ran on those bits at `f64`. Consumers may rely on every tier-3 property at a dual, because the record holds them; the dual's own finish does not establish them. That is DL3 as written, and it is already true wherever production code makes a dual body (below).

### Premise check
- **Reproduced on today's main (sure).** A 2×2×2 brick with one edge split at its midpoint. The `f64` finish refuses it with `JoinableVertexAtRest`, whose text calls it "a kernel defect or a damaged file". The `Dual64` finish returns `Ok`. My extra check: the structural half of tier 3 (`validate_geometric_structural`) compiles and runs at `Dual64` and finds the same `JoinableVertexAtRest`. So check 11 is a decision a dual can make; it is not certification.
- **"Nothing relates a Dual finish to a finish of the same structure" is false for production and true only off it (sure).** `evaluate_recorded` is a dual's only evaluation door. It refuses a record of another document, version, tolerance or options (`RecordMispaired`) and refuses every node at which the record built nothing (`RecordRefused`). `evaluate` itself is bounded so that no dual can call it. A CI gate (`dual-doors-only-through-the-record.sh`) holds that production code names a concrete dual only in that path; it passes today. The pairing is by build identity, not node by node, which is what you asked for on PR 5689 ("why does it still need to find its anchor / maintain a correspondence like this?").
- **Where the reproduction came from (sure).** A test that called a raw Euler operation (`split_edge`, which skips the join every finishing door ends with) and then `finish::<Dual64>`. Gate gap 1 is stated in the gate itself: test code is not read. Many topo and sweep tests finish at a dual directly. The harm was real: the blend's joined-chain branch had no input except such a body. That branch is now deleted.
- So the defect is not the dual finish. **Test code can make a dual body that production cannot, and consumer code then grows branches for it.**

### Provenance
DL3 was written on PR 1146 ("in-conversation sign-off on the draft as written") and revised on PR 5689 in your own words over several comments: no stored values paired with the base shape, no node-level correspondence, and the report binds by build identity. Fork row 196 records your line "impossible at the type level for a dual to enter into certification". There is an open ruling row, `should-topos-dual-doors-take-tier-3-evidence-by-type` (option B: hand the dual finish the record's `AtRestBody` for the same node and check the pairing by value bits). Option B is the node-level correspondence you turned down on 5689. I would close that row "no" (likely).

### The final states
**A (recommended). The dual finish stays tier 2; the record is the only producer, in tests too.**
- topo's test vocabulary gets one door for dual bodies. It builds a generic construction at `f64`, finishes it there, and only then builds and finishes the same construction at the dual; it fails the test if the `f64` finish refuses. That mirrors `evaluate_recorded`.
- The gate extends to test code, with that door as its test home.
- The `Replay` docs state the definition above as its meaning at a dual.
- Makes true: no body a record would refuse reaches a door at a dual anywhere in the repo, so no consumer branch can be justified by one. No DL3 change, and nothing at a dual certifies or decides more than today.
- Leaves possible: a door whose dual run takes a different structural branch than its `f64` run (a D9 break, for example where a lane `f64` holds is absent at a dual). The report's bit comparison of the measured value would not see a structural divergence that leaves the value unchanged: a split edge does not change a volume (unsure whether any such branch exists; measurement M1 settles it).
- Reversible: yes.

**B. Run the decision-only part of tier 3 at every scalar** (check 11, and the maximal-faces check if that lands).
- Makes true: "finished" names one set of structural facts at every scalar, checked locally, with no reliance on discipline.
- Against it: the dual's verdict restates the record's verdict on the same bits, so there are two sources of truth that can disagree only off-record or on a D9 bug. It needs a new partition of tier 3 into "decision-only" and "certifying" that has to be kept up. The full structural half cannot be the cut, because check 7's closed form refuses curved faces at a dual (DL3's measured problem), so availability is lost wherever the dual lacks a lane `f64` escalates through. It also amends DL3's "re-validating the same bits adds no information".
- Defensible, and better than A only if M1 finds structural drift in production.

**C. Option B of the parked row (a record witness by type).** Rejected for the reason above: it is the node-level pairing you declined.

**D. Consumers do not rely on tier 3 at a dual.** Each premise site would re-check at every scalar: about nine sites (`torus_region`, `ruled_region`, `solid_contain`, `contain`, `corner_normal`, and so on) restating tier 3. This was already set aside once. Rejected.

### Measurements that would decide A against B
- **M1 (decides it).** Over every dual row that runs through `evaluate_recorded` (the stackup driver and the dual corpus), at each node the record built, run `validate_geometric_structural` on the dual body, minus check 7, and compare with the record's pass.
  - Zero findings: A, sure.
  - Structural findings (joinable vertex, carriers): production drift exists; B, or a debug-time structural comparison, is needed.
  - Only lane-absent indeterminates: B costs availability and A stands.
- **M2 (sizes A).** For every test that finishes at a dual directly, finish the same construction at `f64` beside it. Count refusals, and list the consumer branches reached only by those bodies.

Confidence: recommendation A, likely. The premise correction, sure. That check 11 is a dual-runnable decision rather than certification, sure (measured).

## For the orchestrator
- The brief's framing ("nothing in the code relates a Dual finish to … a certifying lane") misses `evaluate_recorded`/`BoundToRecord` and the gate (PR 6735, `onecopy/dual-tier3`). The row author did not cite them either. The real fork is the open ruling row `work/onecopy/should-topos-dual-doors-take-tier-3-evidence-by-type.md` and its parked issue `topos-doors-at-a-dual-take-no-tier-3-evidence-by-type.md`. This question should be merged with those rather than asked as a second `[ev]` question.
- STRUT's other row (`blend-tests-same-support-pair…`) is closed (PR 7924). `joined_blends` has 0 hits on main.
- How the reproduction ran: a temporary suite in a private worktree under /home/user/designer-scratch (since removed), `brick::<T>((0,2),(0,2),(0,2), Tol::witness())`, splitting the first edge of `edges()` at t=1, then `topo::finish` and `validate_geometric_structural`. The output is quoted above. Nothing was pushed.
- Off-question: `Replay` means two opposite things while the box-scalar leaf switch lives. At a dual it is finished, with tier 3 held by the record; at `Interval`/`Sym` it is not yet finished, with tier 3 run by the taker. That goes away with `delete-the-box-scalar-sweep-leaf-switch`. Worth a line in that row, so that once the switch is gone, `Replay`'s docs say only the dual meaning.
- Not checked: whether any production door branches on a lane being absent so as to diverge structurally from `f64` (M1 covers it). Also not sized: how many test dual rows build through raw Euler operations (M2).
- 54 files in topo/sweep src and tests name a concrete dual. Only one call is a literal `finish::<Dual…>`; most go through generic fixtures, so A's test door would be a fixture-trait wrapper.
