# PR 9010 (pads-deleted): fix list 2, from the delta read

The delta read (`oneround/review-pads-deleted-delta-db68b438` @ 1d4e163d4e, `review/PR-9010/delta-1.md`) is MERGEABLE-AFTER. Read it whole, then do the following in ONE push (interim commits go to `oneround/pads-deleted-wip`).

1. **Merge `origin/main`.** It conflicts in `curve_pair/pose.rs`, `implicit.rs`, `scripts/gates/bare-rounding-sites.tsv` and cpair's window-oracle row. Resolve by keeping main's side wherever this PR keeps main's charge (the ten sites are byte-identical to main by ruling), and re-derive the gate's counts rather than hand-merging them. The merge also brings the clevis fix `42fc0310e3f`.
2. **Audit #17's refusal, written down.** It refuses only through the coaxial tube charge's overflow (the reviewer showed it red with M2's wrong `Ok(Built)` at 1.5e308 once that charge is dropped). Add one line to the coaxial tube's entry in the `world-difference-chains-…` row: the re-posing of that site must bring a size-read refusal. Add one sentence to the PR body under item 3 saying why this PR adds none.
3. **`along_b`'s skew term `16ε·(sa+|k|·sb)`.** It is kept as main has it, with no row. It has the shape of the ten (the reviewer puts it at about 6 F), so add it to the design row that holds the ten, with its file:line and the reviewer's measurement: zeroed, geom-brep ci 2861/2861 at the default ε and 1e-12, and at 2e-13 the same 44 reds as the unmutated head. No code change.
4. **Two notes, cheap, in the same push.**
   - The pads module doc says "opposite corners", but three of its rows sit at one corner. Make the doc say what the rows do.
   - The apex row matches on a Debug string (`"ApexContact"`). Match the variant itself, so a renamed variant cannot leave the row unable to go red.

Then send me the head, the hosted run when it ends (each red attributed: the PR's, or main's with its row), and annotate inherited reds in the PR body. I merge on `gate ok`, or on reds that are all main's and annotated. No further review: I read the delta myself.
