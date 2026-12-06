---
id: a-slow-set-cost-comment-sends-the-pr-to-tier-all
kind: issue
title: A slow-set entry's measured-cost comment sits outside the filter string, so ci-filter bails and the PR runs TIER=all
status: closed
opened: 2026-11-29
priority: P0
cost: E
closed: 2026-12-03
pr: 8080
---


`.config/nextest.toml`'s convention is a measured-cost comment above
the `ci` profile's `default-filter`, one per slow-set entry
(`#    0.27 s  sweep::all …`). `scripts/ci-filter.py`
`_slow_set_seeds` scopes an edit to that file only when the text
before and after the filter string is unchanged:

```
if (old_before, old_after) != (new_before, new_after):
    raise Bail(f"{NEXTEST_CONFIG} changed outside the ci profile's default-filter")
```

The comment block sits in `old_before`/`new_before`, so a PR that
follows the convention takes `Bail`, then `TIER=all`, and runs every
row: the whole suite at every eps row, tools, python and demos.

**Measured.** PR 7868's head `a7f286d` added one slow-set entry and
its cost comment. The change filter logged `falling back to TIER=all:
.config/nextest.toml changed outside the ci profile's default-filter`,
ran 13416 kernel tests, and turned red on three unrelated main reds
(the tess-lint baseline census, python `Evaluation::parts_sym`, and
the 1e-12 prism-corner row). After the comment was dropped (head
`042b6b9`) the run was scoped (7906 tests at default eps).

**Why P0.** Ten of the last sixty non-merge commits to
`.config/nextest.toml` on main add `#` lines. Each such PR pays for a
full run instead of a scoped one, which is the gate median the
latency alarm watches. It also tells implementers that adding a slow
test costs a full run, and the comment, which the discipline asks for,
is the cause.

**Fix shapes**, for the taker to choose between: let `_slow_set_seeds`
ignore comment-only changes outside the filter span, or move the cost
comments inside the filter string if nextest's filter grammar accepts
comments. The first is local to `ci-filter.py` and its selftest.

**Again, PR 7886 (TANG U2b, 2026-11-30).** Head `6151c8e` added one
slow-set entry of eight tests with its cost comment and ran `TIER=all`:
the `tools` job red on the tess-lint baseline census and the python
suite red on `Evaluation::parts_sym`, neither in its diff. The comment
was dropped at `ee693f5` and the costs moved to the PR body.

## Closed (2026-12-03, PR 8080)

`_slow_set_seeds` (`scripts/ci-filter.py`) now leaves whole `#` lines out of the comparison outside the filter string, and also requires the parsed config less the `ci` filter to be equal, so a `#`-led line inside another multi-line string cannot hide a setting. A changed comment line seeds the members it names in the cost-line shape (`<pkg>[::<bin>] <test name>`), alongside the moved entries' packages; a comment-only edit naming a member seeds it, and one naming none (prose alone) still bails. Selftest cases in `_selftest_slow_set_edits`: an entry with its cost comment, a cost comment alone, a prose comment alone (all), and a comment beside a setting change (all).
