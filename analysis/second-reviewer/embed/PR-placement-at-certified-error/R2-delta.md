9642 DELTA @ 35afdbad5f — **CLOSED**, with two small things left (neither blocks).

**(a) M1: closed by the cell-level row; the argument holds as far as I checked.**
- `a_cell_across_the_doors_trim_is_never_decided` goes red under clear-at-0 (my run). It pins the property the verdict rests on: a cell holding a point of the trim the door reads is never decided.
- The argument matches what I measured in round 1: step 2's top is the face's greatest error, so loosening step 1 misleads only where the door's trim lies off the stored carrier. That is the line-as-chord case, which `StopError::of` now carries (locus zero + end residuals).
- Verdict-level scene the row misses, reachable today: none found. Unchecked by me: that the curved door reads a conic on its stored carrier and span, as `StopError`'s doc says (I read the planar door only). If it trims an arc by its vertex points, the vertex stop (now both edges' worst, pinned) still covers the ends.
- Left: this is a substitution for the unit row's letter ("a crossing … still refuses"). Say so in the PR body.

**(b) Mutants on 35afdbad5f, each over topo's lib fast set (4300 rows; the two tilted_cap base reds aside):**
- clear at 0 → `a_cell_across_the_doors_trim_is_never_decided`, `a_line_trim_off_its_locus_is_read_with_its_end_residuals`, `a_stop_is_cleared_past_its_certified_error_and_only_past_it`.
- m/2 (`decided_miss × 0.5`) → `a_line_trim_…` and `placement_decides_at_the_trims_certified_error_and_only_there`. Not `a_stop_is_cleared_…`, which stays green: your note names it as a pin of m/2 and it is not.
- drop `max_residual` (`pinned` returns self) → `a_line_trim_…`.
- vertex takes only its first edge's error → `a_line_trim_…` ("both its vertices carry 1.4ε").
- pair gate always true → `a_locus_whose_pair_lacks_the_faces_carrier_is_read_at_the_band`.
- step 2 always at the verdict band → `a_line_trim_…` (behavioural: "3ε past the line"), `placement_decides_…`.
- step 2's zero = least → `placement_decides_…`, at the literal on the band only.
- singular-chart test dropped → `a_face_with_a_chart_singularity_is_placed_at_the_band`.
- `StopError::of` always Band → `a_line_trim_…`, `placement_decides_…`.
All of items 2–5 are pinned. Baseline on the fix head: 4298 pass, the same two base reds.

**(c) New in the fix.**
- `placement_band`'s doc now says the bottom m/2 is read by "no decision of a centre so placed", and the held check is on the verdict band; yet `placement_decides_…` pins zero = ε/2 by a literal. That is a pin of a value the doc calls immaterial. Minor.
- Sphere, torus, spindle and cone faces are now placed at the verdict band whatever their trims carry: conservative, and it narrows the mend's reach again. The new issue file covers moved bodies and Sym/Probe but not this.
- The slot issue is closed on the measurement and its row removed; the moved/Sym/Probe issue is filed. Both as I would want.

Not run: sweep, hosted CI on 35afdbad5f, my round-1 probes against the fix (they read the removed `Trim`). Mutants were working-tree edits, not pushed.
