# Lane `heldrecords/gate-flip-measure` — re-measure the gate flip on today's main

Row: `work/heldrecords/the-gate-raises-no-unbacked-meeting-until-the-census-reads-what-doors-build.md` (P1, M; plan step 5). Read it whole, with its dated sections. Also read `work/heldrecords/plan.md`.

Branch `heldrecords/gate-flip-measure` off `origin/main`. **Measurement only. No PR for code.** The deliverable is the row updated, and the rows filed, on a PR of tracker text.

**Why now.** The row's measurement is from 2026-11-18 (55 fast-set rows refuse under "confirm its records and refuse an unbacked meeting inside one solid"). Since then:
- every door holds and carries records;
- the split and the Boolean's slit and pinch lanes record their coincident edges (PRs 7481, 8628);
- the census reads recorded tangencies over the faces' meet (PR 8476).

Owed:
1. On a scratch commit, flip the gate as the row defines it: `AtRestBody::validate` runs the whole census (`census::census_and_certify`) where it runs `census::confirm_only`, and refuses on every finding. Measure two variants, as the row did:
   - (i) the whole census;
   - (ii) confirm the records, plus refuse an unbacked meeting inside one solid (not between result solids).
   Use the ci profile over topo, sweep, editor-core (UNFILTERED) and pncad-py's Rust tests at default ε, 1e-6 and 1e-12, slow sets included. Use hosted `probe.yml`: push the scratch to `heldrecords/gate-flip-measure-{i,ii}`, and the base to `heldrecords/gate-flip-measure-base`.
2. Also measure (ii) with the census's shared-bounds exemption off (`census.rs` `ee_collinear_lane`, the `(low,high)==(Shared,Shared)` term dropped). That is step 3's slate under the flipped gate. A sibling lane, `heldrecords/doubled-line`, measures step 3 under today's gate; coordinate through the orchestrator if you overlap.
3. Bin every mover by cause. For each class, name the open row that holds it, or file one (`work.py new … --program heldrecords`, file:line). The row's 2026-11-18 list is the starting key; say which of its classes are gone. Also report the wall-time and census-call cost of (ii), as the row did.
4. Rewrite the row's "Measured" and "Owed before the flip" sections to today's state, keeping the old figures as a dated section. Open the PR as tracker text only.
5. Report: the slate by cause at each ε for (i), (ii) and (ii)-without-exemption, the cost, the rows filed, the PR. Do not merge.

Review tier: orchestrator's read (tracker text and measurement).

Standing rules: `briefs/common.md` on this branch. Hosted probe runs on a busy runner pool are slow: dispatch them early and in parallel, and poll.
