#!/usr/bin/env python3
"""Fill the row draft's TODOs. usage: make-row.py <pin-short-sha> <fix-end HH:MMZ> <fixpass-shortstat> <out>"""
import sys, os
pin, fixend, shortstat, out = sys.argv[1:5]
o = os.path.expanduser('~/.local/share/cad-work/tesslane-orch/')
t = open(o + 'PR-8613-row-draft.md').read()

def rep(old, new, count=1):
    global t
    assert t.count(old) >= 1, old[:80]
    t = t.replace(old, new, count)

rep("dispatched as Opus 5.5, its `last_served_model` reading MISSING (not found in `CHECKIN-STATE.md`))",
    "configured `claude-opus-5-5`; `last_served_model` `claude-opus-5-5`, read at 19:19Z on 2026-12-07 during its last pass and not at its earlier reports)")
rep("`last_served_model` `claude-fable-5-2` read at 06:46Z and after its report)",
    "`last_served_model` `claude-fable-5-2` read at 06:46Z, after its report and after its delta read)")
rep("`last_served_model` `claude-opus-5-5` read at 06:46Z and after its report)",
    "`last_served_model` `claude-opus-5-5` read at 06:46Z, after its report and after its delta read)")

rep("TODO(orchestrator): the fix pass's size (findings taken, commits, lines changed), its later lists (the rulings of 09:06Z and 10:29Z, F22, W1–W3, the A items) with what was taken and what was left, and the head it ends on.",
    "After the list, each taken in full: the rulings of 09:06Z and 10:29Z (`on_their_rows` stays, pinned at the default ε, and its question goes to Ev; the nearest-copy rule stays, measured on the lift read); F22 (the pole-graze pin, which main then carried first as PR 8725); W1 to W3 (the open rows and logs that cite the renamed `walk.rs`; the territory list and the coupling notes; the thin lemon's ε table with its owning rows); the attribution items (the census against main as well as the retired lane, per face); and after the delta reads E1 to E5, B3 and B4 (below). Size: "
    + shortstat + f". The unit against main is 103 files under `crates/`, +2,661 −9,143 (188 files, +7,052 −9,221 with the tracker and the measurement files, before the measurement directory was deleted at closing). It ends on `{pin}`.")

rep("- **Hosted CI on the final head:** TODO(orchestrator).",
    "- **Hosted CI on the final head:** the last head with a complete run is the code head `67a1bf5ec81` (a merge of main `55ffcb561e5`; run 47890273993): every job green, and in `test (kernel)` every step green (14,388 tests at each tolerance row) but the slow set (130 run, 127 passed), red on three source-census rows that are red on main's own tree (hosted probe 47829607533) and are GREEN's rows. "
    f"After it: `1e71195614b` (two test bounds and the census script; its run 47898294900 was cancelled by the next push, having gone red in `corrupt input` on topo's varying-seed fuzz row, CHARTTAIL's open row, seed added there), `{pin}` (one new test row, 0.05 s alone by its lane), and the closing commits (tracker and log text, the measurement directory's deletion, this row). The PR was merged over the run on its last head; that run is read after the merge.")

rep("TODO(orchestrator): confirm it was written before the coding (the file is begun before R1's report and codes R1's findings against R2's at R1's report; it marks no finding of R2's UNILATERAL by name). ",
    "The file was begun before R1's report and codes R1's findings against R2's at R1's report (07:45Z), before the coder's byte was drawn (07:46Z); it marks no finding of R2's UNILATERAL by name, so R2's unilateral list below is the blind coding's. ")

rep("- **Delta read of the fix pass:** TODO(orchestrator).",
    "- **Delta read of the fix pass (both, one brief `briefs/PR-8613-delta-brief.md` @ `7176efb9f50`, frozen head `97479a895880a751bb946bb71784b56d649ba66d`; not blind-coded).** "
    "R1: APPROVE-WITH-FIXES, 0 MAJOR, 3 MINOR, 2 NOTE. The MAJOR closed at its cause and pinned (its mutant reds `a_rim_corner_is_the_lifts`). MINORs: the PR body's paragraph on dropped columns is false for thin-lemon wedges at δ 3 (DEMONSTRATED by its print and probe: a wedge lays columns and no row, drops the interior ones, and the fold cure adds points, 2 → 6 or 12 triangles); the lane decision still has a second match in the chord pass and `Routes::sizes` is silent on an unknown key (BY-INSPECTION); stale sentences, one of which the fix report lists as fixed (BY-INSPECTION, grep). NOTEs: four census classes unnamed; its own probe's \"fewer\" counts are its bodies', not the census's. It ran its 11,382-mesh differential again, and mutants that each go red (on the corner pin, the thin-lemon rows, the floor row and `three_uses_of_an_identified_edge_is_the_defect`). "
    "R2: APPROVE-WITH-FIXES, 0 MAJOR, 1 MINOR in its report (the census attribution: the join compares renamed and ported rows to nothing, DEMONSTRATED by running it) with the second match of the lane decision as a style item, and in its addendum 1 MINOR (`route_rows::k_slab` accepts its refusal at any ε and pose, BY-INSPECTION with the stand-down set measured) and a NOTE on the join's keys. "
    "Each was asked for one addendum on the claims its report had not reached (R2 asked 16:48Z, in 16:52:45Z; R1 asked 17:01Z, in 17:07:06Z); both skipped the same run (the nearest-copy mutant over `sweep`, a build over 15 minutes). "
    "Correspondence, the orchestrator's, unblinded: bilateral, the second match (R1 MINOR, R2 style: severity divergence) and `k_slab` (R2 MINOR, R1's addendum the same remainder); unilateral R1, the false paragraph (MINOR, DEMONSTRATED), the stale sentences (MINOR), the unnamed census classes (NOTE); unilateral R2, the join's one-sided keys (MINOR, DEMONSTRATED). No MAJOR either way. "
    "Adjudication: all TAKEN (E1 the second match, fixed in this PR; E2 the walk's shape parsed twice, a filed row; E3 the paragraph, with the lane's own print, and `one-element-grid-axes-drop-schedule` kept open on the live member; E4 the sentences; E5 the census classes named; B3 `k_slab` and the thin-lemon stand-down bound to their measured cells; B4 a rename map in the join, the mesh census's one-sided keys 5,683 / 5,917 → 133 / 367) but one DROPPED: R1's unsure question whether the slit-band rows belong in the slow filter. R1's unsure note that `mesh::boundary` holds four things under one name and `trimmed::loop_polygon` reuses a retired name is a chore row.\n"
    f"- **The last pass was read by the orchestrator only**: E1's diff, B3's two test bounds, and the pin row of `{pin}`; no reviewer read a head after `97479a895880`.")

rep("| fix pass | list sent 07:50Z (the notes and `adjudication.md`; the lane and the sent copy's file name read 07:47Z) | TODO(orchestrator) | TODO(orchestrator) |",
    f"| fix pass | list sent 07:50Z (the notes and `adjudication.md`; the lane and the sent copy's file name read 07:47Z) | last push {fixend} (`{pin}`) | @FIXWALL@ |\n"
    "| delta read, R1 | 16:32:23Z | 17:00:20Z (addendum 17:01Z to 17:07:06Z) | 27 m 57 s, and 6 m |\n"
    "| delta read, R2 | 16:32:23Z | 16:47:18Z (addendum 16:48Z to 16:52:45Z) | 14 m 55 s, and 5 m |")

rep("Dispatch to merge: TODO(orchestrator).", "Dispatch to merge: 2026-12-06T18:43Z to @MERGE@, @TOTAL@.")
rep(" TODO(orchestrator): anything after 15:10Z on 2026-12-07.",
    " After 15:10Z: the render lane took 2 h 26 m (run 47850759796, green 17:36Z), and the delta reads waited on nothing; the lane rebuilt main's tree for the attribution (about an hour) after deleting it; two items of the orchestrator's 16:52Z list (B3, B4) did not reach the lane and were re-sent at 18:47Z.")

rep("| implementation | TODO(orchestrator) | | | | |",
    "| implementation | MISSING (no reading at its report; the session's one total is below) | | | | |")
rep("| fix pass | TODO(orchestrator) | | | | |",
    "| delta read and addendum, R1 | 70 | 24,123 | 18,040,809 | 496,503 | 12.52 |\n"
    "| delta read and addendum, R2 | 102 | 27,862 | 20,789,920 | 374,997 | 7.72 |\n"
    "| fix pass | MISSING (the session's counters did not move after 07:10Z) | | | | |")
rep("no reading at the report was found.",
    "no reading at the report was found, and every later reading of that session, to 19:19Z on its last pass, returns the same five numbers (`worker_epoch` 5), so the fix pass's tokens are missing and not zero. R1's delta figure splits as the delta read alone 51 / 17,578 / 13,085,617 / 479,732 / 10.99 USD and the addendum 19 / 6,545 / 4,955,192 / 16,771 / 1.52 USD, each a difference of two readings of its session.")

rep("- TODO(orchestrator): whether the delta round, if any, was blind-coded; who read the last head; the state of the hosted gate on the landing head and what it was merged over.",
    "- **The delta round was not blind-coded**; its correspondence above is the orchestrator's, unblinded. Both delta reviewers had the same brief, the same offer of unspent time and the same kind of addendum; R1's session read `worker_epoch` 4 at its delta report.\n"
    "- **Two lists reached the lane late or in part**: the orchestrator's messages of 09:06Z to 10:29Z (re-sent 11:05Z) and two items of the 16:52Z list (re-sent 18:47Z). Neither changed what a reviewer was asked or permitted.\n"
    "- **Merged over a red step and a running check**, as above: the three inherited census rows of the slow set, and the run on the last head.")
assert 'TODO' not in t, [l for l in t.splitlines() if 'TODO' in l]
open(out, 'w').write(t)
print(len(t))
