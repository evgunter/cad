# Lane `heldrecords/ringed-line` — the union that joins the rod and the square along a ruling records the edge lying in the wall

Row: `work/heldrecords/a-ringed-walls-pocketed-pair-against-the-plate-holds-its-line-contact-unrecorded.md` (P1, M). Read it whole, above all its 2026-12-06 section: no op downstream drops a record; **the join never records the line**. The square's ruling edge (z 1..1.81 above the plate) lies in the rod's cylinder wall, and the union holds only the ruling's two ends (an EE crossing at the rod's bottom rim, a VF record of the square's top corner).

Branch `heldrecords/ringed-line` off `origin/main`; PR base `main`.

Owed:
1. Find the door where the rod ∪ square union decides that edge lies in the wall: the tangency or coincidence lane that leaves an edge of two planes lying in a cylinder's ruling. Find why it mints no edge–face record there. Name the site with file:line.
2. Make that door record the edge lying in the face (edge–face), citing the decision it took, as the other doors record (PR 5967 decision 2's spirit: what the op decides it records). Do not infer the record at rest: the gate infers no contact (PR 8574, `[topology.tiers]` ties rule).
3. Pin it. The row's test asserts the line's record is held at every stage (join, pocket, plate). Withholding the record turns that assertion red. Also show tier 3′ on the body's own records still passes.
4. If the decision the door takes does not cover the whole edge (e.g. it decides only the ends), stop and report: that is a design question, not something to paper over.
5. Evidence: the bar in `briefs/common.md` against `origin/main`. Use hosted `probe.yml` for slow sets. If `main` is busy with other dispatches, probe the base on a ref of your own, `heldrecords/ringed-line-base`; you may push that one and delete it after.
6. Report: head sha, the site, the per-test diff, `gate ok`. Do not merge.

Coupling: PR 8628 (`heldrecords/slit-pinch-records`) is editing `crates/topo/src/boolean/slit.rs` `part_riders`. Avoid that function. If you must touch it, say so first.

Review tier: single FULL review.

Standing rules: `briefs/common.md` on this branch.
