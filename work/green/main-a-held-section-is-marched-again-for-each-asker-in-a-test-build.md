---
id: main-a-held-section-is-marched-again-for-each-asker-in-a-test-build
kind: issue
title: A test build marches a held section again for each frame that asks for it, and one slow row went from 38 s to over 20 minutes
status: open
opened: 2026-12-25
priority: P2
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

By reading and by those samples: the asks were not counted, and nobody
bisected the 38 s against PR 10503.

**What waits on this.** That row of the donuts has no answer on main at ε 1e-6
or at the least ε since the check came: a hosted run at the least ε stopped at
2718 s on the panic, before the mend. PR 11095 changed what the row expects at
1e-6, and it passed there before main was merged in. Run it again at both once
this is mended.

**Suggested.** `Kept` checks a held reading on its first later ask and marks it
checked, as a locus certificate's `proved_again` does
(`crates/geom-brep/src/locus_certificate.rs`). Not tried. The mark stays out of
the reading's `Debug` text, which the check compares.
