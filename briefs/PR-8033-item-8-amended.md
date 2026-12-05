# PR 8033 — item 8 (the 1e-12 rows), amended (orchestrator, 2026-12-05)

This replaces item 8 of `PR-8033-addendum-fix-list.md`. Everything else in
parts 1 and 2 stands.

Both reviews have now answered on the nightly's cost alone, and they pull
two ways:

- one: run all seven at 1e-12 with the volume check stood down there
  (about 74% of a row at 1e-12 is its own checks, the enclosed volume
  above all; about 2% is `tessellate`);
- the other: keep to three until the nightly's 1e-12 leg has room (a shard
  that hits its cap loses the report of every test it had not started), but
  read a near-pole rod at 1e-12, and spell any row that does not run so the
  report can show it: at 1e-12 the four stood-down rows report PASS in
  about 10 ms and their `SKIPPED` line is discarded by the `ci` profile.

Both are met by one rule for the file, and it is simpler than what the
head has:

**At ε 1e-12 every row in `spline_section_trims.rs` runs, and the file
stands down the enclosed-volume check there, on all seven alike.** The
bodies are built, `tessellate` runs, the mesh is closed and wound and its
sampled distance is read; only the volume check is not taken at 1e-12 (it
is taken at the default ε and at 1e-6). No row stands down whole, so no
row reports a 10 ms PASS, and the per-row stand-down code and its table go.
One `kernel_limit::at_row(eps, &[1e-12])` + `vacuity::stood_down` at the
volume check, its text naming the check and the reason in a clause (no
times, no dates).

**Measure before you settle it**: all seven at 1e-12 with the volume check
stood down, two at a time as the group runs them, each row's time and peak
memory. The three kept rows cost 171 + 461 + 548 = 1,180 s there today.

- Seven rows totalling **at most 1,800 s**: done as above.
- Over that: keep the rule, and stand down whole the costliest rows OTHER
  than the two near-pole rods until the total is under it; say which and
  what each cost. A row that still stands down whole is then excluded BY
  NAME in the nightly's 1e-12 legs if `nightly.yml` has a filter that can
  carry it in a line (so the report does not list it as passed); if that is
  more than a line, leave the print and say so in the P3 row.

`work/tesslane/four-section-trim-rows-are-not-run-at-eps-1e-12.md`: re-write
to what is finally stood down, with the measured times and memory, and what
would let the volume check back in (its cost at 1e-12, which nobody has
profiled: is it the check or the ε?). Keep the id; true the `title:`.
The `.config/nextest.toml` group and its comment follow the measurement
(the comment says "nightly", not "every push").
