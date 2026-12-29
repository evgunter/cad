---
id: a-rows-rs-edit-marks-every-rows-module-of-its-crate-as-edited
kind: issue
title: check-fast-set-times reads an edit of any rows.rs as an edit of every rows module of its crate
status: open
opened: 2026-12-24
priority: P2
cost: E
---

Found by EMBEDGATE on PR 10429 (2026-12-24, closed since as overtaken). The PR edits
`crates/topo/src/tongue_rows/rows.rs` and `.config/nextest.toml`, nothing
else. Its hosted `test (kernel)` job passed all its tests and failed the
0.25 s bar for added or edited tests on
`topo rest_rows::{at_f64,at_interval}::rows::every_rest_of_the_slotted_pyramid_clears_at_every_slot_width`
(0.40 and 0.44 s alone), in `crates/topo/src/rest_rows/rows.rs`, which the
diff doesn't touch. Under the 1.0 s bar for any other test they pass.

**The mechanism.** `edited_tokens` (`scripts/check-fast-set-times.py`)
names an edited file by its stem alone, here `topo:file:rows`, and
`slow_set.is_edited` (`scripts/slow_set.py`) calls a test edited where any
module on its path has that name. `topo` holds 6 files named `rows.rs` (the
twin-scalar rows' convention), so an edit of one marks the tests of all, and
of every inline `mod rows`.

The same tokens choose what the slow-set step runs, so such a PR also runs
the slow tests of every `rows` module of the crate.

**Repair shape.** Name an edited file by its module path from the crate's
source root (`tongue_rows::rows`), and match it against a run of the test's
path. A file included by `#[path]` stands under its includer
(`tongue_rows::at_f64::rows`), so compare by the directory's module and the
stem, in order. The README case beside this
(`a-readme-edit-marks-every-test-file-that-spells-readme-md-as-edited`) is
the same kind of fault, by basename, in the other branch of the function.

- 2026-12-29, from CANAL: again, in `geom-brep`, which has 15 files named
  `rows.rs`. PR 12083 adds one, and `test (kernel)` went red on
  `ssi::apart::rows::a_corner_two_walls_share_is_all_they_share` (0.259 s) and
  `walls_that_meet_again_past_a_standing_corner_are_not_cleared` (0.262 s), in a
  file that it does not touch. It was merged over that red. The next PR that
  adds or edits a `rows` module there meets the same two.
