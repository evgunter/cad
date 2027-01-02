---
id: a-screw-walls-section-meets-nothing-where-the-walk-crosses-a-patch
kind: issue
title: On one seed a line's section against a screw's wall meets nothing where the walk of every turn crosses a patch
status: open
opened: 2026-12-28
priority: P2
cost: E
---


`geom-brep::all a_line_meets_a_screws_wall_in_its_section::the_section_reads_what_the_walk_of_every_turn_does`
(`crates/geom-brep/tests/a_line_meets_a_screws_wall_in_its_section.rs`) is a
counterexample search on a random seed, and it draws its own ε for each line.
In the nightly of 2026-12-28 (run 52231440220, the 1e-6 shard) it drew seed
`0xc98f414877de00c1`, and on that seed a line's walk crosses a patch where the
section meets nothing:

```
nothing is met at PatchCrossing { advance: Advance { lo: -4.118970783688256e-5, hi: -4.1189707836882344e-5 }, rect: [0.32500000000000007, 0.32812500000000006, 0.3665771484375, 0.366729736328125], incidence: Negative }: Line { origin: Point3 { x: 0.014425572120368012, y: -0.0011935779869267386, z: -0.003784954139530532 }, dir: Vec3 { x: -0.7316993949304811, y: 0.3212898805049728, z: 0.6011562260706182 } } over (-0.022693906526201266, 0.011993462365890245) at 1.37e-12 against SweptByScrew { … }
```

**Red since the row was born**: NEWVERBS PR 10761 (`newverbs/screw-line`, merge
`c9cb14a6a3f`), which added it, fails that seed the same way, and so do ONEROUND
PR 11713's two sides, the nightly of 2026-12-27's main `654cfd53fab` and main
`97d835719df` (2026-12-28). On other seeds the row passes. The sweep draws each line's ε itself, and this
line is read at the least ε, but the stream reaches it only at the 1e-6 row: at
1e-9 and at the least ε the same seed holds.

GREEN (lane C, round 14) pinned the draw red at 1e-6 as
`the_section_reads_what_the_walk_of_every_turn_does_on_a_found_seed`, beside
the random row, which still meets it whenever it draws that seed.

## Done when

The section meets what the walk crosses on this line, or the walk is shown to
cross where nothing is to be met and the row says when, and the pinned draw's
wrapper comes off.
