# PR 7573 — the first addendum report, ruled (04:52Z 2026-12-05)

First addendum report: APPROVE-WITH-FIXES, no MAJOR; R-A, R-B and R-C agreed
with, claims 1–9 held. Two things for you; the PR body's sentences are mine.
The second report is still out: **prepare these locally and do not push** until
I send its ruling (one push for both).

1. **A row for the census' typed refusal** (MINOR, by inspection).
   `join::census`, join.rs:217-221: a face using one id pair more than twice
   answers `TessellateError::Triangulation { face }`. No row reaches it; every
   `census` call in the tests unwraps. It replaced a panic, and the PR says
   nothing shows the case unreachable, so it is the one branch of the census
   with neither a body nor a unit row. Add a unit row beside the census' other
   rows: triangles of one face that use one id pair three times, the answer is
   that typed refusal naming that face. If a real body reaches it cheaply, use
   the body; do not spend more than half an hour looking for one. Check the row
   reds with the branch removed (the old panic or a silent pass).

2. **The multiplier goes on the density row.** On
   `work/tesslane/a-tilted-circle-near-a-sphere-pole-refuses-at-the-sphere-arm.md`
   add to the evidence you already wrote: the pair trigger multiplies the two
   lens rows' triangles by about 2.3 (189,772 → 433,656 and 132,172 → 301,672,
   trigger off → on, reproduced by review to the triangle), so whoever fixes the
   density re-takes the trigger's cost on `sweep` and the overhead figure in
   this PR. `work.py lint` clean.

For the push when I release it: the new row's crate tests at the three ε, the
gates, fmt, clippy, tracker lint; say which legs of the whole pre-push list you
are carrying over from the frozen head `56f3ec37d0` (a test-only row and a
tracker line do not move them) and which you re-ran.

Mine, at closing: the overhead condition is restated as what it now is (about
1 % per body outside the density row's class, the letter exceeded on `sweep`
by that class alone); the README citation reads "on main since `21835d7f6f`;
this branch holds an earlier main".

## Second addendum report, ruled (05:18Z 2026-12-05): push released

Second report: APPROVE-WITH-FIXES, no MAJOR, the delta MAJOR (the lone ring)
cured; its fixes are wording, all mine. Nothing new for you.

- Its one note on code: `census` refuses with `TessellateError::Triangulation`,
  a variant named for CDT failures. Ruled: it stands; the `# Errors` paragraph
  already says why (a face whose triangulation cannot be joined). Item 1's row
  is what was missing.
- **Push when items 1 and 2 are ready**: one push to `tesslane/join-split`,
  after the checks named above. Then one message to me: the head's full hash,
  the row's name and its red under the branch removed, which legs were re-run
  and which carried over from `56f3ec37d0`, and the last legs of the frozen
  head's pre-push list (tour tests, wild, the uncapped sweep modules) as they
  stand.
