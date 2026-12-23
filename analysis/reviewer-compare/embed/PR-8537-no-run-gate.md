# PR 8537 and PR 8634's new part: no length gates the certificate

- Tier DUAL, FULL, letter H, a concurrent pair, set in the tracker row on 2026-12-06, before the draw (it takes a gate out of the path to a verdict).
- Unit: PR 8537 whole, and PR 8634 since `1b22872a13` (which two reviews and two delta reviews read under an earlier experiment). One pair reads both.
- Frozen heads `8aabd9489b5bfa5e1e0a7839bee9e00a14ffdba2` and `6e767eccfe37053c4033c2c37bdb4c4a090d900e`, base `e0bf0052daed5e02f6d193ddfe98b9fad46f497f`. Brief `briefs/review-no-run-gate.md` @ 86dfe2552ec on `embed/w3-briefs`. Protocol a1a39cc344c.
- Implementer of the part since main moved: session_018u3gVF8uqrdGpknsE3CTq6 (Opus), dispatched 2026-12-23T10:37:56Z, reported 16:48:49Z. PR 8537's own code is of 2026-12-06 to 12-14, by earlier lanes (versions: see those sessions, else unknown).
- Byte drawn 2026-12-23T16:50:52Z: **209** → R1 = **Fable**.
- R1 session_018u3gVHwPt3qGfw9JAC6SPh dispatched 2026-12-23T16:51:07Z; R2 session_018u3gVFVxNGjNAZcVJMaGHn dispatched 2026-12-23T16:51:10Z.
- Coding byte 206 drawn 2026-12-23T18:17:19Z: A = R1, B = R2.
- R1 = Fable 5.2 (served `claude-fable-5-2`): 16:51:07Z to 17:38:52Z (48 min; its report says 3 h 55 min, which the harness does not bear out), tokens 174 / 75,267 / 295,036 / 22,094,530. APPROVE-WITH-FIXES, 0/3/4, rubric 4/3/3.
- R2 = Opus 5.6 (served `claude-opus-5-6`): 16:51:10Z to 18:16:45Z (1 h 26 min), tokens 193 / 127,238 / 559,681 / 46,573,818. APPROVE-WITH-FIXES, 0/3/5, rubric 4/4/4.
- Both read the scratch tree at `295010a98f`; at 18:05Z it moved to `306a191291`, of which neither was told (R1 had finished).

| finding | R1 | R2 | call |
|---|---|---|---|
| no body row goes red with the length back; two docs say one does | M1 MINOR, DEMONSTRATED | N5, claim 8, in part | TAKEN, with R2's rod segment as the lead |
| a restated row stays green under the mutant | style Q7, another aspect | M2 MINOR, DEMONSTRATED | TAKEN |
| the quoted ruling is not in DESIGN.md | M3 MINOR | style, that it is restated | TAKEN: checked, it is the README's |
| the rest ask stands down at Interval | not raised | M1 MINOR, DEMONSTRATED on a pair | TAKEN: the row; main certifies the pair too |
| the horn's far height in no roster | N3, its prose | M3 MINOR | TAKEN |
| what is conceded has no bound along the separator | claim 1, in part | N4 NOTE | TAKEN |
| claim 6 as dispatched is false | M2 MINOR | claim 6 | the brief's; one citation TAKEN |
| the L at 1.05 bands with the rest ask on | not raised | N3 NOTE | to the rest ask's lane |
| the walk's cost | could not confirm | measured, 3 times | TAKEN: the P3 row |
| style | nine | six | TAKEN but tier 3's run in the README (its own unit) and a register for the 2.7 (nothing computes with it) |
- Fix pass: session_018u3gVGc9xVq2VdiBgGunbB (Opus), dispatched 2026-12-23T18:19:40Z, before the blind coding returned.
- Blind coding (a fresh Opus agent, 2 minutes, 95,988 tokens in all): 5 bilateral, 12 unilateral to A (R1), 15 to B (R2), none above MINOR. No tally candidate. Contradictions of fact sent to the fix pass: how many rows the `near` mutant and the length-back mutant turn red, the cost in the band, and whether a body newly certifies (R2 names the cone-cut row).
- Fix pass reported 2026-12-23T20:45:26Z (2 h 26 min) at `4076682591`: all nine items. R1's M1 is right for one body of two: the control tongue does go red with the length back at both first-order arms (the fix pass ran it; R1 had likely put the length back at one), and the narrow arm's row does not. A body row that goes red alone was found (the lid). `near` turns five rows red, as R2 or R1 had it by their own counts. One finding thus PART ARGUED DOWN: "no body row goes red".
- Fix pass tokens 284 / 155,660 / 574,765 / 71,604,340. Its answers to the coder's contradictions: five rows red under `near` (R2 right); the cone-cut row asserts a body that main refuses (R2 right), unproven under the length-back mutant (no answer in 19 min).
