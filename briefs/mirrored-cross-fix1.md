# mirrored-cross: fix pass 1 (PR 9336, from 2c8e2d1862)

The FULL review (session_01BJC3B1CoB3GRr7qrUWSZKL) found it NOT MERGEABLE. The end rule (place_root) is copy-free and lane-alike on 33,280 cases, and the pins are real. Each of the two MAJORs is a lane-dependent pick that this PR's fix made.

The probes are on `heldrecords/review-mirrored-cross-build-a3f91c` (e0e77e767): the `probe_*` rows at the foot of `crates/geom-brep/src/curve_pair/span_rows.rs`. Run them with RUST_MIN_STACK=8388608 and --no-capture. Port the ones named below as pins.

1. **MAJOR 1: the whole-turn read records by lane** (span.rs:732-749).
   - At f64 the identity decides Zero and is spliced into the log. At Interval the period is a 1-ulp enclosure, so the read never decides and is superseded. That happened on 1,440 of 1,440 such cases.
   - A span of τ + 1 ulp refuses at f64 and answers Joined at Interval.
   - **Ruling:** the whole-turn fact must be read identically in both lanes, trail included. Prefer the structural reading: the span carries "whole turn" from where it is minted (t1 = t0 + P set exactly), and no metric read is taken at all. If a span can reach place_root as a whole turn without being minted as one, decide it through the one rule, geom-core `Period::whole_turn`, and show that rule's verdict is lane-alike on these spans. Do not keep a second whole-turn rule beside period.rs (style Q1).
   - Pins: a two-lane log row at a whole turn, and at τ ± 1 ulp: the same answer and the same trail in both lanes.
2. **MAJOR 2: witness_params is lane-dependent for a foot within an ulp of an end** (span.rs:772-789). The tie now sits at the ends, where a shared vertex's feet land.
   - **Ruling:** read it as place_root reads: at an undecided cut, read both copies, and answer only where they agree, else escalate typed. If that cannot be made to hold, restore main's naming (the tie at the antipode) for witness_params only, and narrow F31's last clause and the onecopy closing note to what is true.
   - Either way, `probe_meet_of_two_arcs_of_one_circle_lane_logs` must show no meet that parts at head and agrees at base. Report all three counts: base, head, and fixed.
   - Port `probe_witness_params_at_an_end` as a pin.
3. **MINOR 3:** says() compares an escalation by predicate name only, and has an unreachable End arm. Compare the escalation in full (the chord as well as the predicate), or assert the property it rests on. Remove the unreachable arm or make it fail loud.
4. **MINOR 4:** the PR body's "under no other mutation" is false for the whole-turn pin (it reds under "an undecided side always escalates"). Correct the body. After the MAJOR 1 change, re-run that mutation table.
5. **NOTE 5** (sound, by inspection): agreement compares which ends are joined, not the runs, so the EndRun handed on depends on region order. Make it independent of order (for example the lesser or the wider certified run, stated) or say at the site why it is not owed.
6. **Docs that rotted** (the code is right):
   - cross.rs:1908 and 1916-1917 (place's doc).
   - span.rs:19-28 and 73-83: say the module now holds two namings, and which reader uses which.
   - Check every doc that cites Span::branch as "the span's naming".
7. **Style:**
   - span.rs:734-737: use k_stats::param_order, unless the structural reading removes it.
   - cross.rs:1946/1953: one spelling of "periodic".
   - The 2.5z-on-radius-2 test names: say "in arc" or fix the numbers.
   - Trim the 15-line span_margins comment if the new reader supersedes it.
   - Give place_root's regions a type (copies as named values, not bare [i32; 2]). Keep it modest: no rewrite of the reader.
   - EndRun.at: say which end it is, or derive it.
8. **Rows:**
   - File a heldrecords row (P3) for the blind spot the PR body disclosed: raw atan2 compared against span ends. Cite the reviewer's reading list: pose.rs reaches, half_angle.rs:879-922, curve_face.rs:531, circle_roots, conic_quadric near_mid.
   - Note in the PR body that short_arcs_at_a_crescents_tip is red at 1e-12 on main (row `main-red-short-arcs-at-a-crescents-tip-builds-at-1e-12-where-it-pins-a-pierce`).
9. **Evidence:** re-run the sweep and the movers at both ε as before, plus the parity rows. Report any built→refused, or any lane parting, by name. Stop and report if a built→refused appears.

New commits only. Do not merge. Report to session_01BJC3B4hMz7j6aCEF4MEnj2 by send_message: the head, a line per item, and the counts.
