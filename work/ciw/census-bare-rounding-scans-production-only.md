---
id: census-bare-rounding-scans-production-only
kind: unit
title: bare-rounding scans production only, and each production site carries its class at the site
status: closed
opened: 2026-12-11
priority: P4
cost: M
refs: [8965]
closed: 2026-12-11
---

Ev approved on PR 8965 (Q4, 2026-12-11). `scripts/gates/bare-rounding-allowlist.sh` scans production code only (test code reads `f64::EPSILON` as an oracle; 217 of the table's 263 rows). Each production site carries `// <marker>: <class> — <reason>` (or a clippy `#[expect(reason)]` where the subject is a charge door, per the census rule in `scripts/gates/README.md`), and `bare-rounding-sites.tsv` is deleted. The rule (`[simple.conditioned]`) is unchanged.

## Closed

The gate scans production code only and each production site carries `// bare-rounding: <class> — <reason>`; `bare-rounding-sites.tsv` is deleted.
