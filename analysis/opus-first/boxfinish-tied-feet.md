# Opus-first record: PR 11169

- Unit: BOXFINISH, `a-tie-between-two-feet-hands-on-one-branchs-parameter-with-a-reach-that-misses-the-other`, PR 11169.
- Protocol: 1a8bbd36424. Letter M, tier DUAL (logged in `work/boxfinish/log.md` at 225ceef941f, before the draw).
- Reason: every reading of a foot on a curve goes through this pick, and a reach that misses a member's foot is a false certificate.
- Draw: byte 134, 2026-12-25 -> even -> arm OO (a second Opus, only if the first review raises a MAJOR).
- First review: frozen head 61a343ac785b99229ba296d253c6364972cfcfbd.
- Implementer: claude-opus-5-6 (session_013QoYWVpWYkgqXUrZyzGkK3).

## First review

- Session session_013QoYWVL234Xvckymnz2jC7, last served model claude-opus-5-6. Dispatched 19:38:32Z, first MAJOR 19:50:17Z, report 19:59:27Z.
- Tokens at the report: output 42,354; cache write 226,722; cache read 4,578,366; input 50.
- Verdict NOT-MERGEABLE-AS-IS. MAJOR 2 (both DEMONSTRATED), MINOR 2 (both DEMONSTRATED), NOTE 2 (BY-INSPECTION), 8 style findings. Ran probes, hunts and six mutants. Report: `boxfinish-tied-feet-review-1.md`.
- MAJOR 1: a tie followed by a decided pick drops the tie's reach (main reads the same). MAJOR 2: a closed clamped spline that moves with its point is off at its join at every box size (a regression against main).
- Rubric: idiom and structure 3, test quality 2, honesty of docs 3.
- Deviations from the body: three, all silent (two are the MAJORs, one is too narrow a "not covered").
- Hosted fast set on the implementer's first pushed head: see the PR; on the frozen head 18,943/18,943.
- Adjudication (unblinded, 20:01Z): M1, M2, m2, n1 TAKEN; m1 TAKEN as text and a wider P2 row, no cure here (main has it); n2 TAKEN as a trace. Style: `length_hi`, the closure's home, the widened foot in the type, F32's text, the row's claim, the bare flag TAKEN; `arc_from` ARGUED DOWN (conics, half a turn: parallel, no copy); the `End` split falls under m2.
- A MAJOR was raised, so the second review (OO) runs after the fix pass.

## Second review

- Dispatched 2026-12-25 21:52:26Z to session_013QoYWWF4R6dS3UsR8nLG1G, a fresh session, on the fix pass's head 1fbc68b90bd94d0698da35c5ca26983f9a6a53e2. Brief: `probe/briefs/11169/review-2.md` on `boxfinish/briefs` at d8f5baf086e: the same claims, one more on the new type's bounds, and the adjudicated findings whose fixes it confirms.
- Fix pass: 20:01Z to 21:51Z. `on_carrier.rs` and its rows, `Reach::larger_of`, two tracker rows.
- Last served model claude-opus-5-6. First MAJOR sent early (~22:01Z), report 22:17:38Z.
- Tokens at the report: output 41,477; cache write 233,582; cache read 5,453,878; input 48.
- Verdict NOT-MERGEABLE-AS-IS. MAJOR 2 (both DEMONSTRATED), MINOR 3 (two DEMONSTRATED, one BY-INSPECTION), NOTE 3 (one DEMONSTRATED, two BY-INSPECTION), 8 style findings. Ran 67 rows, a fold hunt on head and main, loop poses, 13 mutants. Report: `boxfinish-tied-feet-review-2.md`.
- MAJOR 1: like-named ends of two different pieces are taken for one place, so a member's foot can lie outside the reach. Not raised by the first review; the fault is in the fix pass's own code. The orchestrator's read of the fix pass missed it too.
- MAJOR 2: a closed clamped spline still loses On at its join, for other seeds and for ends 1e-16 apart. The first review's MAJOR 2 in ways its cure did not cover.
- Rubric: idiom and structure 3, test quality 3, honesty of docs 3.
- Deviations from the body: four, all silent.
- Adjudication (unblinded, 22:18Z): M1 TAKEN (cured at c1ba0626804437664edd00e479562087ed2eaa99, pushed 22:15Z by the lane's stop hook, before the report). M2 TAKEN as a stated loss with a row, if a count over the suites finds no reader that meets it; no cure here. m1, m3 TAKEN as text; m2 TAKEN (the unpinned field goes); n1 TAKEN; n2, n3 TAKEN as sentences. Style TAKEN but for the enum, left to the implementer.

## Re-read by the second reviewer (same agent, same arm)

- Second fix pass: 22:18Z to 22:35Z (the count that M2 asks for ran on after it). Asked at about 22:36Z, on 4ebf452d900de50aa9a2b2f608bc805b84923105; report 22:48:13Z. Last served model claude-opus-5-6.
- Tokens, the whole session after the re-read: output 64,363; cache write 291,665; cache read 9,679,018; input 75 (the re-read is the difference from the second review's figures).
- Verdict APPROVE-WITH-FIXES, on the count. MINOR 2 (both DEMONSTRATED: two mutants green), NOTE 2 (one DEMONSTRATED and main's own, one BY-INSPECTION), 2 style findings. Ran three probes of the bounds, hunts at two zeros on head and main, ten mutants. Report: `probe/briefs/11169/findings-3.md` on `boxfinish/briefs` at b0f48a67060186e1432cec1360442d2edc3fc297.
- Adjudication (unblinded, 22:49Z): both MINORs TAKEN as rows; the notes TAKEN as text and a new P2 row; style: the double name TAKEN, the tuple left to the implementer.
