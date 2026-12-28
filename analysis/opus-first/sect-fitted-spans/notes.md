R1: session created 20:24:00Z, report 22:11:46Z, last served claude-opus-5-6 (Opus 5.6). Wall 6,444 s to turn end. Tokens: output 92,353; input 1,896; cache write 514,367; cache read 17,239,123; context at end 268,472; $9.42.
Verdict NOT-MERGEABLE-AS-IS; 3 MAJOR (M1 gate unrun/conflict BY RUN LIST; M2 Met lost DEMONSTRATED; M3 cost class DEMONSTRATED), 6 MINOR, 4 NOTE; ratings 4/3/3. Executed probes and mutants.
Branch moved during the freeze: f1134c40fc (doc link, one line) at 22:06Z, after both briefs; neither reviewer reviews it.
PR body updated 22:14Z.
R2: created 20:24:02Z, report 23:13:06Z, last served claude-opus-5-6 (Opus 5.6). Wall 10,106 s to turn end. Tokens: output 117,114; input 4,030; cache write 734,037; cache read 22,421,809; context at end 193,869; $12.72.
Verdict NOT-MERGEABLE-AS-IS; 4 MAJOR (M1 slim tori lost DEMONSTRATED; M2 CellBudget losses DEMONSTRATED; M3 cost DEMONSTRATED; M4 gate unrun), 7 MINOR, 1+2 NOTE; ratings 4/3/3. Executed probes, mutants, callgrind.
Adjudication sent to the lane 23:15Z (union). Not taken: 360 window; constants' register (docs only); miss at samples kept, told in body.
R1 correction message: coverage only.
coder byte 186 (even: A=R1, B=R2; odd: A=R2, B=R1)
2026-12-26 05:20Z: fix pass, first rule in at 76909a760f. R1 (same agent) dispatched on the certificate delta 004f7ce526..76909a760f only; a re-review, not a new draw (rule 3).

## After the fix pass (2026-12-26)
- R1 re-read the certificate delta 004f7ce526..76909a760f: all four edits sound; F1 rows missing, F2 `listed`, F3 cost of a standing refusal.
- Fix pass found main's side rule (`side_piece`) pairs wrong ends; `joins_two_arms` added at 336b1c876c; R1 broke it with three end-of-chain poses; cured at 2ebf532b3d; 1200 poses, 0 wrong left, 0 of 570 right lost.
- 12-27: the lane's full runs found losses against main that neither review named: 23.I (an ulp in `admits_view`, main's hole too), two at 1e-6 (miss share; now ε/64), then at 1e-9 a cut loft (a gap between samples missed by 4.8 ε; gaps now measured at 0.02 ε) and a spent injectivity budget (rate over an ulp-long stretch; now off the span's differenced net). Head 34d1e1a8b2 at 13:30Z. Implementation: first commit 12-24 18:48Z, report 12-25 20:21Z. Lines against main: 86 files +2719/-1328 at the report; 121 files +5881/-2052 at 34d1e1a8b2.

- 12-28: R1's last two re-reads: `graded_out` broken (sixth/, e0a0bbff6), cured by knotting the open cubic at its samples (450444705d); confirmed (seventh/, af2ff406c), with a tie's refusal class (G2, being fixed) and loops at 1e-9 up to 5.1 eps (filed). R1 final cumulative: out 270,292, cache read 49,977,944, write 2,446,739, uncached 62,026. topo's default set first run on the last lap: 3 red, 1 a real doubled cost, cured at 32660dd428.

- 2026-12-28 15:35Z: row committed as PR 11224's last commit (ab92ec3749), merged as 2db5e2c2fe7. Lane's final cumulative tokens are in the row.
