---
id: a-union-beside-an-empty-world-takes-no-at-rest-badge
kind: issue
title: a ⊔ beside an empty world is censused but the at-rest badge stays silent, because the landing keeps the badge only on a gathered product
status: open
opened: 2026-12-03
priority: P2
cost: E
---


Found by `badge-every-union` (branch `chrome/badge-every-union`), sweeping
what else keeps a `⊔`'s census off the at-rest badge once the
instantiates-a-part gate came out.

**The finding.** `DocSession::land` (`crates/viewer/src/session.rs`) runs
the registry on `Subject::EmptyProduct` when the gather says
`EmptyProduct` (`ProductErrorKind::means_no_body`), and the at-rest pass
(`editor_core::checks::at_rest`) then censuses every `⊔` beside the empty
world. But the badge lives in `Gathered`, the `Ok` side of
`LandedRun::gather`, so a document whose world is empty and which holds an
interfering `⊔` in a space of its own lands with census findings in
`DocSession::checks` and `DocSession::at_rest() == None`. `[assertions]`:
"a `⊔` the product does not read is checked all the same".

**Why filed, not fixed.** The silence is pinned by
`crates/viewer/tests/landing_gathers.rs`
`a_body_less_assembly_takes_no_at_rest_badge`, and the badge's place on the
`Ok` side is Ev's ruling on DESIGN-FORK-LOG row 25 (PR 3604, 2026-10-01:
"silent on a gather refusal, held as one `Result`"). That ruling was taken
when the badge was the retired gate's verdict; whether `EmptyProduct`, which
the landing already reads as an absence rather than a refusal, should badge
the census of the `⊔`s beside it is a question for Ev, not a re-baseline.

**Owed.** Ask; if the badge should read the census there too, read it off
`LandedRun::checks` (kept in both arms) rather than `Gathered`, and restate
the row above.
