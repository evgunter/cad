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
