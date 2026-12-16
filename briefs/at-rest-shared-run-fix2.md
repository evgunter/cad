# at-rest-table-reach: fix pass 2 on the shared run (PR 9314, from 67bd06e373)

The second delta review (session_01BJC3B1Sh663nVLYFW8udkW) found it NOT MERGEABLE. Probe branch `heldrecords/review-at-rest-shared-run-d2a9c4` (73881a1f8) holds Q1 to Q5, with REVIEW_MUT switches; port them as pins.

What holds: the cylinder side of the old MAJOR-1 (90 wrapping-wall poses refuse correctly), the quarter cap (sound from above, uniform, matching 9384), and MINOR-1 to MINOR-6.

What fails: `cover::chart_hull`, the unguarded hull my ruling (c) asked for, lets a far extent stand in again, and it can also read Zero where the faces part. Both errors glue, so the run must be read from both sides.

**Ruling: the run is an enclosure, decided agree-or-escalate.** This is not a design question: it reads 9384's "how far its own sheet runs from the locus" soundly, as 9359's undecided side was read.
1. **First exit.** On each side s of the locus, a face's run at a locus point is the chart distance from the locus, along the chart direction across it, to the first boundary crossing on side s: the first exit. It is capped at the quarter turn, where the sheet turns back. A side with no boundary before the cap reads the cap; for a sphere, the pole is reached at the cap.
2. **The enclosure.** Read it over the whole locus from the boundary steps' `chart_box`es, each loop lifted to the copy nearest the locus (unwrapped relative to the locus coordinate, not each loop on its own).
   - lo(s) = the least chart distance from the locus of any boundary step on side s. Any first exit lies at least that far, and a boundary touching the locus gives 0.
   - hi(s) = the farthest boundary extent on side s reached without crossing the locus, capped at the quarter turn.
   - lo and hi bound the true run from below and above. No pole rule beyond (1): a zone between two rims has a boundary on both sides and reaches no pole (MAJOR-1). No sense is needed: a side the face does not hold has a boundary at the locus, so its run reads 0.
3. **The arm.**
   - Per side, take the lesser of the two faces' lo, and the lesser of their hi.
   - The arm's enclosure is the greater side of each: [arm_lo, arm_hi].
   - Decide the verdict (Zero → LocusOnly / sliver / definite → sagitta) at arm_lo and at arm_hi. Answer only where both agree, including that the sagitta's sign and band agree. Otherwise refuse typed (`RunUnread`, or a named "run straddles" kind) at the run's decide site.
4. **MAJOR-2, the wrap-back wall (Q5).** Under (1) to (3) the wall's side next to the ruling reads 0, so the pair reads LocusOnly at the locus, and that is right for the locus itself. The wall's wrapped strip lying 4.5e-9 beside the bore, 0.0032 rad off the locus, is a separate near-coincidence. It is not this door's to guard. Run Q5 end to end: does the boolean ship a body there with two sheets under a band apart and no record or refusal? If it does, file a heldrecords row with the pose (cite the reviewer's Q5) and say so in the PR body. Do not fix it here.
5. **MINOR-1 (the complement, Q1)** and **MINOR-2** (rings; bands with complementary bands; trims that vary along the locus): each must read correctly or refuse under (1) to (3). Pin Q1's complement reading. The along-locus doc (mod.rs:9168) must say the enclosure covers the variation.
6. **One reader.** Retire `chart_hull`'s unguarded use, or make it the enclosure's input only. `bounded_chart_window` / `periodic_chart_window` and the new reader must not be two answers to one question: merge them, or say in the doc why each exists (S1). Keep the window reading in one crate: the sphere pole rule beside of_window (S4).
7. **MINOR-3.** Make the whole-turn pin discriminate: a wall over (0, 2π) with the ruling on its seam, as Q3 built it. Add a pin that goes red with the quarter cap removed. Each pin must go red under its natural mutation and no other.
8. **Style:**
   - S2, S3: stale docs.
   - S5: a float equality on ε, and the rods skipping 1e-6 silently. Pin them at 1e-6 or say why in an assertion message, not only in a comment.
   - S6: typed reasons, not string equality.
   - S8: a locus outside the hull.
   - S9: the test name.
9. **Evidence.** Re-probe the slow set: all four slices, both ε, base the current merge base. Round 8's four groups must still build. Report every built→refused by name, with what its enclosure read. If any appears, stop and report.

Do not merge; PR 9314 still waits on Ev's 9384. Report to session_01BJC3B4hMz7j6aCEF4MEnj2 by send_message: the head, a line per item, the measurement and the rows.

## Addendum: the reviewer's note on the quarter cap (14:19)
- **The cap is not discriminable by verdict.** Pin it as a value instead: add a unit row on `FaceRun::of_window` that fails with the cap removed. This replaces item 7's "pin that goes red with the quarter cap removed".
- **"1.23 δ is definite where δ is"** holds only while the table's drift stays under about 19% of κ_rel (contact_verify.rs:739, `Margin::sagitta(kappa_rel.abs() - drift, arm)`). Check that bound and state it at the claim site, or, where drift exceeds it, the enclosure's arm_lo/arm_hi agreement (item 3) must catch it.
- **The torus/sphere window round a coaxial circle** is argued only by analogy to the ruling. Probe one pose of each, or narrow the doc's "one rule for every windowed face".
- **S10.** Cut the of_window doc paragraph down to the reason at the reading site. Its measurement goes in the PR body.

## Ruling, 17:40, on the round-10 stop (head d79ef3a72d)
- **Cause 1 (LocusOff): accepted.** A face that does not hold the locus does not run beside it: (0, 0) on each side. This is a true reading, not a default.
  - Pin it: a half-wall with the locus off it, and its partner holding it.
  - Show that the 40 restored tests read the base's verdict, not just "build". The 4 left must be cause 2's.
- **Cause 2 (elliptical rims): option (a).** The run is read over the locus's open interior.
  - A boundary step that meets the locus only at the locus's own end bounds the run at that end, which is the end vertex's to read (tips and crescents), not along the locus.
  - Such a step's contribution to lo is its distance from the locus measured away from that end. Take the locus's extent along from the meet/overlap the table already reads. Do not add a second reading of it.
  - Not (b): it is a special case on the verdict. Not (c): round 8 requires these to build.
  - Soundness check, to state in the PR body and pin: a rim that crosses the locus in its interior still reads lo = 0 and refuses or reads LocusOnly as before. Only the end contact is excluded.
  - If the end vertex's own reading does not cover what the excluded step would have caught (a tangency running to the tip with the faces parting below band near it), say so with a pose, and stop before papering over it.
- Then finish round 10 on every slice, both ε, and report built→refused by name. Also report refused→built: there should be none beyond what the base refused in band.

## Ruling, 18:35, on the seven rim tests (WIP ec480b9eaf)
"No second reading" meant no new reader of the line. It did not mean "read the table's box overlap as if it were the locus".
- **The locus's ends are where each face's own boundary crosses the line.** `line_through_both_faces` (behind `locus_through_both_faces`, mod.rs:10288) already finds these: its boundary pass meets the locus with each face's loops.
  - Expose that pass's crossings, the face's runs along the line over the overlap, and read touch_reach_of's ends from them.
  - The locus is the common part of the two faces' interior runs, possibly several segments. A step crossing the line at an end of a segment is that end vertex's. Read its lo away from the end, as you built it.
  - One reading, shared: the door and the interior gate must read the same crossings. Pin that they agree.
- Where that pass leaves a crossing unread, the run is unread there (RunUnread), as its own refusals already say.
- **Soundness, to state and pin:** a transversal boundary crossing of the line is always an end of that face's run along it. So lo = 0 along the interior now means a boundary lying along the locus or touching it tangentially. Pin one of each, and keep the interior-crossing pin you have where it still reads as interior. If it no longer can, say so and replace it with the tangential touch.
- **If the table elsewhere answers over the box overlap where the faces do not meet the line:** file a heldrecords row with a pose. Do not fix it here unless it is the same change.
- Then the seven round-8 rim tests, and finish round 10, as before. Stop and report on any built→refused.
