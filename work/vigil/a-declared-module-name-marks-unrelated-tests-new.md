---
id: a-declared-module-name-marks-unrelated-tests-new
kind: issue
title: check-fast-set-times marks unrelated tests as new or edited by a bare module name or a file's basename
status: open
opened: 2026-10-19
priority: P4
cost: E
---


Found while landing PR 5401 (`encl/kernels-own-type`).

`added_tokens` (`scripts/check-fast-set-times.py` ~101) emits a bare
`pkg:mod:<name>` for every module an added line declares, with no path.
`is_new` (`scripts/slow_set.py` ~129) counts a test as new when **any**
module on its path is in that set. So declaring `mod census` or
`mod tests` anywhere in a package marks every test of that package under
any module of that name as new. That puts unrelated slow tests in the
PR's run, and holds unrelated fast tests to the 0.5 s new-test bar.

PR 5401 declared `mod census` in `crates/topo/src/policy_lane.rs`, which
matched other `census` modules in `topo`, and renamed it to
`origin_census` to work around this.

The leaf rule (`{pkg}:{leaf}`) has the same weakness: an added identifier
anywhere in the package that equals a test's leaf name marks that test as
new.

**Repair shape.** Key the module token by its path: the file's module path
plus the declared name. Then `is_new` matches it only as a prefix of the
test's own path.

- 2026-11-22 — **Re-banded unbanded → P4 by CIW triage.** - Still true. `scripts/check-fast-set-times.py:127` emits a bare
`pkg:mod:<name>`, and `scripts/slow_set.py:142` `is_new` matches any
module of that name on a test's path.
- One instance, PR 5401 (10-19). The cost is over-selection, a few
seconds.

## Merged from a-readme-edit-marks-every-test-file-that-spells-readme-md-as-edited

The same over-selection by a bare name, in `edited_tokens` of the same script.
A Rust file whose string literals spell the **basename** of an edited non-Rust file
counts as edited (`_git_referrers` greps every `*.rs`). So an edit
to any `README.md` holds every test in `crates/viewer/tests/frame_policy.rs`,
which spells `"README.md"`, to the 0.25 s bar. In PR 8364 it reded a row
that the diff never touched. Repair: match a data file by its path, or
by a literal that resolves to it from the referring file.

- 2026-12-28, from CANAL: two more, and each reds a gate. PRs 10442 and 10488
  each add one `mod tests {` in `geom-brep`, so every `tests` module there read
  as new, and `carrier_resolution::tests::the_resolution_bounds_each_section_tables_carrier`
  (0.295 s, in a file neither touches) failed `test (kernel)` at the 0.25 s bar.
  Any PR that gives `geom-brep` a new `tests` module meets the same red while
  that row costs more than the bar.
