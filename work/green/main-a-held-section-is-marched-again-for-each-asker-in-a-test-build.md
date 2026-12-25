---
id: main-a-held-section-is-marched-again-for-each-asker-in-a-test-build
kind: issue
title: A test build marches a held section again for each frame that asks for it, and one slow row went from 38 s to over 20 minutes
status: open
opened: 2026-12-25
priority: P1
---

`topo::kept_reading::Kept::get` (PR 10503) hands a held reading to a later
decision frame through `replay_or_derive`, whose check in a test build derives
the reading again and compares. For a `SectionTable`'s section the derivation
is the whole march of the pair, so a Boolean that asks for one section from
many frames marches it once for each. A production build has no such check.

**Seen.** `germ_torus_components::two_donuts_in_general_pose_pass_the_germ_mint`
(sweep, slow set) at ε 1e-6: 38 s on `sect/proof-reds` before main was merged
into it. On main `7f737785e` it ran 1186 s and then met the panic that PR 11105
mends; with that mend it had run 31 minutes without an answer when stopped.
The machine was loaded in both of the later runs. Three stack samples, a few
seconds apart, were all inside one re-derivation: `germ_section` > `carried` >
`trial` > `PairSection::carry` > `march_torus_torus`.

**The slow set may not finish.** All of `sweep` with its slow set, at
`35b858f5c` and the default ε, had finished 7 of its 5,270 rows after 28
minutes, when it was stopped.
`cylinder_sphere_frame::a_ball_across_a_cylinder_wall_in_two_loops` took
1,169 s of them. Another build and its rows ran beside it on the four cores. PR
10503 merged at 11:26 UTC on 2026-12-25, after that night's nightly, so the
next nightly is the first to meet it.

That the check is the cause of that row's time is not measured yet.

By reading and by those samples: the asks were not counted, and nobody
bisected the 38 s against PR 10503.

**Suggested.** `Kept` checks a held reading on its first later ask and marks it
checked, as a locus certificate's `proved_again` does
(`crates/geom-brep/src/locus_certificate.rs`). Not tried. The mark stays out of
the reading's `Debug` text, which the check compares.
