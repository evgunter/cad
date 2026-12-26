---
id: main-red-the-foot-seed-scan-counts-a-second-read-in-pose-window
kind: issue
title: Main red (slow set): geom's a_foots_seed_is_read_only_where_it_seeds_a_search_or_a_bound counts two seed() reads in curve_pair/pose/window.rs where its list has one
status: closed
opened: 2026-12-26
closed: 2026-12-26
---


`geom`'s `curves::on_carrier::rows::a_foots_seed_is_read_only_where_it_seeds_a_search_or_a_bound`
stops at `crates/geom/src/curves/on_carrier/rows.rs:1592`, "a listed count moved":
`geom-brep/src/curve_pair/pose/window.rs` reads `seed()` twice and the list
(`READERS`, `rows.rs:1459`) has one.

- **What moved.** PR 11570 (`6b26d0a235c`, ONEROUND, 2026-12-26) brought the second read,
  `window.rs:1392`, written in `bd99a4b30b1`. It is in a test: `b.foot(a.eval(m), at, band()).seed()`.
  The listed one is the bound along `b`, `window.rs:449`.
- **Seen** in PR 11580's slow set (run 51953356198). That PR touches neither file,
  and both read the same on main. No run of main has shown it yet; the scan reads text only.

**Do not raise the count.** The read is fine, and the check is going: CIW is replacing
the scan with clippy's `disallowed_methods` on `Foot::seed`, each production read marked
with an `#[expect]` that says what it seeds, and test code free to read one. That PR
closes this row.

**Done** when the scan and its list are gone and an unmarked production read of a foot's
seed fails the lint job.

**Closed, 2026-12-26.** The scan and its list are gone. `clippy.toml` lists
`geom::Foot::seed`, so the lint job reds a production read with no
`#[expect(clippy::disallowed_methods, reason = "…")]` over it. The ten production reads
carry one each, on the statement that reads.
