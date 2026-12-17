---
id: census-site-marker-conversions
kind: unit
title: the remaining census tables become site markers or merge-base deltas
status: open
opened: 2026-12-11
priority: P4
cost: M
refs: [8965]
---

From PR 8965 (the census rule, `scripts/gates/README.md`, Ev approved). The tables left after the in-flight PRs: `cover-kind-match.readers` (direction marker at each reader), `bounds-allowlist.sh`'s inline list (ruling marker at each bound; stays a grep per PR 2067), `escalation-question-marks`/`-discards` (4 tables), `atan2-sites`, `period-spelling`, `loop-boundary-discards`, `display-payload-only` rule 2, `span-end-gap-sites`, `argmin-folds`, `conic-centre-reads`/`frame-mint-doors` counts (the `#[expect(reason)]` already present is the marker), `any-climb-pins` and `ladder-re-export-callers` (merge-base delta, or finish the move), `lever-sources.counts` (merge-base delta until the doors go, Ev PR 7141). Small rosters: `bounds_census`, `staleness_posture`, `review_m1_pr5_internal` ALLOWED, `prose_census` UNDECIDED, `sym_rule_f` copysign, pncad `NOT_CARRIED` (derive like the binding census), `tree_badges`, mesh eps inventory; `node_standing` by privacy. Split into units as taken.

- 2026-12-14 — `cover-kind-match.readers` taken by branch `census/cover-kind-readers-markers`: the registry is deleted and each reader of topo's cover doors carries `// cover-reader: DIRECTION — ARGUMENT` at its site, read by `site_markers.py`.
- 2026-12-14: `bounds-allowlist.sh`'s inline list taken by PR 9343: 352 sites, each marked `// bounds: <class> — <why>` with the ruling its file entry cited; the gate stays a grep (PR 2067).
- 2026-12-15: the four escalation tables taken by branch `census/escalation-markers`: `escalation-question-marks{,-callee,-rung}.counts` and `escalation-discards.counts` are deleted; each of the 86 `?` sites carries `// question-mark: CLASS — WHY` (`not-a-search`, `which`, `premise`, `hand-rolled` naming its `work/` row) and each of the 7 discarding arms `// discard: CLASS — WHY`, read by `site_markers.py`.
- 2026-12-15: `conic-centre-reads.counts` and `frame-mint-doors.counts` taken by branch `census/conic-centre-counts`: both are deleted, and each use's `#[expect(clippy::disallowed_methods, reason)]`, held by the unforced gating clippy, is its marker. `conic_centre_census.py` keeps only `geom::Centre`'s datum doors, selected by name (Ev's closed caller list, PR 7523; still pinned against the merge base).
- 2026-12-16: `ladder-re-export-callers` taken by branch `census/ladder-re-export`, which finishes the move: every caller spells `geom_core::ladder`, and the re-export, the gate and its counts are deleted (`geom-brep-ladder-re-export-awaits-its-callers` closed).
- 2026-12-16: `any-climb-pins.counts` taken by branch `census/any-climb-markers`: the register is deleted, and each of the 58 `Any` ladders carries `// any-climb: pin|row|proof — REF` at its site, read by `site_markers.py` and checked by `any_climb_pins.py`. `scripts/any-first-mutant.sh` reads its plan from the pin markers.
- 2026-12-16: `atan2-sites.tsv` taken by branch `census/atan2-markers`: the table is deleted, and each of the 69 production `.atan2(` calls outside the angle home carries `// atan2: CLASS — WHY` (its row's class) at its site, read by `site_markers.py`; `in-frame` is still refused.
- 2026-12-16: `period-spelling.tsv` taken by branch `census/period-markers`: the table is deleted, and each of the 46 production spellings of a turn outside its homes carries `// period: CLASS — WHY` (its row's class) at its site, read by `site_markers.py`.
- 2026-12-17: `loop-boundary-discards.sh`'s register taken by branch `census/loop-discard-markers`: the register is deleted, and each of the 45 discards carries `// loop-discard: audited|unaudited — WHY` (its entry's disposition) at its site, read by `site_markers.py`.
- 2026-12-17: `display-payload-only.counts` (rule 2) taken by branch `census/reading-markers`: the counts are deleted, and each of the 86 production spellings of a reading outside `geom_brep::recourse` carries `// reads-at: build|at_rest|import — WHY` at its site, its class checked against the reading spelled, read by `site_markers.py`.
- 2026-12-17: `span-end-gap-sites.tsv` taken by branch `census/span-end-gap-markers`: the table is deleted, and each of the 4 hand-metered gaps from a span's end carries `// span-end-gap: CLASS — WHY` (its row's direction class) at its site, read by `site_markers.py`.
- 2026-12-17: `argmin-folds.tsv` taken by branch `census/argmin-fold-markers`: the table is deleted, and each of the 5 folds carries `// argmin-fold: CLASS — WHY` at its incumbent's `let mut` (the sites' "not the decided argmin" comments became the markers), read by `site_markers.py`.
