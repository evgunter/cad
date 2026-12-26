---
id: main-red-the-foot-seed-scan-counts-a-second-read-in-pose-window
kind: issue
title: Main red (slow set): geom's a_foots_seed_is_read_only_where_it_seeds_a_search_or_a_bound counts two seed() reads in curve_pair/pose/window.rs where its list has one
status: open
opened: 2026-12-26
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

**Done** when the list's count is two with the test's read named, or the test stops reading the seed.
