# PR 11050: figures for the row, kept as they come in

- Coding byte 106: A = R1, B = R2.
- R1: claude-opus-5-6, 2026-12-25 15:37:54 to 18:13:01Z, 154 min by the harness (155 by the transcript's clock); 139,144 tokens as the harness reports a subagent; by its transcript output 92,335, cache read 15,850,118, cache write 2,772,484, uncached input 150. Verdict NOT-MERGEABLE-AS-IS, 2 MAJOR (one of them main's), 4 MINOR, 5 NOTE. Ratings 3 / 3 / 4.
- R2: claude-opus-5-6, 15:37:55 to 17:40:16Z, 121 min; 363,996 tokens as the harness reports a subagent; output 87,276, cache read 16,930,304, cache write 1,933,791, uncached input 140. Verdict NOT-MERGEABLE-AS-IS, 1 MAJOR, 5 MINOR, 4 NOTE. Ratings 3 / 2 / 3.
- **The PR's body changed at 18:04Z, after R2 had reported and while R1 was writing**: the lane added what PR 11002's reviewer had found (over-refusal on creased splines, the charge that no row pins, main's lost folds) and named a branch for the fix pass. R1 says that it judged the claims against the new body, and did not read or run that branch. R1's rating for honesty and its B2 and B4 lean on the new body, R2's on the old. The PR's comments, which had most of it, were there for both.
- Glimpses: R2 saw the names of R1's directories in one listing; R1 saw R2's process command lines (binary names, row filters, some example names). Neither opened anything.
- One machine, one build lock: each waited for the other's compiles.
- Adjudication (unblinded), sent 2026-12-25 18:1xZ: every finding of both TAKEN, R1's second MAJOR as a tracker row, since main has it alike; the likely and unsure style items left to the implementer with a line for each that it leaves.
