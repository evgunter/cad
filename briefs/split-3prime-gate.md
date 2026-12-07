# Lane `heldrecords/split-3prime-gate` — the split gates each side at tier 3′ against the records it holds

Row: `work/heldrecords/the-splits-at-rest-gate-reads-tier-3-where-a-finished-body-owes-tier-3-prime.md` (P1, M). Read it whole: its 2026-10-28 measurement and cause list (A–E, W1–W3), and Ev's decision on PR 5967.

Branch `heldrecords/split-3prime-gate` off `origin/main`; PR base `main`.

**Where things stand since that measurement.** The type and door change landed (a finished body holds its records; cause A). The split takes records in, its crossings share keys, and it records its own coincident edges, citing `SplitOn` (B and W1; PR 7421, PR 7481). It checks each side's half-space postcondition (PR 8661). The census reads a recorded tangency over the faces' meet (PR 8476). The census's shared-bounds exemption is still in (step 3 is pending).

Owed:
1. **Re-measure first** on a scratch commit: `split`'s at-rest gate runs tier 3′ over each side against that side's own records (whatever finished-body gate the Boolean door pays, e.g. `AtRestBody::validate` with the side's records; name the call). Run topo, sweep, editor-core (UNFILTERED) and pncad-py's Rust tests at default ε, 1e-6 and 1e-12, slow sets included. Use hosted `probe.yml` for the slow sets: push the scratch to `heldrecords/split-3prime-gate-measure`, and the base to `heldrecords/split-3prime-gate-base`.
2. **Bin every mover** (Ok → refusal) by cause against the row's list:
   - a cause that should be gone by now but is not, which is a finding;
   - the known open ones: W2 elliptic hole, C curved edge–edge count, D in-band typing, E cross-solid curved reach;
   - anything new.
   For each class, name the open row that holds it, or file one (`work.py new … --program heldrecords`, with file:line).
3. **Decide, then report before landing:**
   - **(a)** If every mover is a body that is wrong, or a known class whose row is open, and the split now refusing it typed is right, land the gate. Re-pin each mover to its typed refusal, with the row cited in the test.
   - **(b)** If some movers are valid shapes the census cannot read yet, the gate cannot land without regressing them. Report the slate and stop. Do not land a gate that refuses valid shapes.
   Report (a) or (b) with the slate, and wait for the orchestrator's answer before re-pinning.
4. Evidence for a landing: the per-test built↔refused diff at three ε against the merge base, and `gate ok`.
5. Report: head sha, the call, the mover slate by cause at each ε, the rows filed, and your (a)/(b) call. Do not merge.

Review tier: single FULL review (Opus 5.5; the user asked for Opus throughout).

Standing rules: `briefs/common.md` on this branch.
