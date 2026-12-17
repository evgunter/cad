---
id: a-union-beside-an-empty-world-takes-no-at-rest-badge
kind: issue
title: a census that ran beside a gather the landing does not keep (an empty world, or a product the scene could not compose) takes no at-rest badge
status: open
opened: 2026-12-03
priority: P2
cost: E
---

Found by `badge-every-union` (branch `chrome/badge-every-union`, PR 8171),
sweeping what else keeps a `⊔`'s census off the at-rest badge once the
instantiates-a-part gate came out.

**The finding.** The badge lives in `Gathered`, the `Ok` side of
`LandedRun::gather` (`crates/viewer/src/session.rs`, `DocSession::land`),
while the report it reads is `LandedRun::checks`, kept in both arms. Two
landings hold census findings in `DocSession::checks` and answer
`DocSession::at_rest() == None`:

1. **An empty world.** When the gather says `EmptyProduct`
   (`ProductErrorKind::means_no_body`), `land` runs the registry on
   `Subject::EmptyProduct`, and the at-rest pass
   (`editor_core::checks::at_rest`) censuses every `⊔` beside the empty
   world. A document whose world is empty and which holds an interfering
   `⊔` in a space of its own lands with its overlap in the report and no
   badge.
2. **A product the scene could not compose.** In `land`'s `Ok` arm the
   registry runs over the gathered product first, and only then
   `scene::product_in_world` composes the body; when that refuses
   (`ProductError::ProductInvalid`), `gather` is `Err` while `checks`
   holds the census's findings, interference included.

`[assertions]`: "a `⊔` the product does not read is checked all the same".

**Why filed, not fixed.** The first is pinned by
`crates/viewer/tests/landing_gathers.rs`
`a_document_of_instances_with_nothing_in_the_world_takes_no_at_rest_badge`,
and the badge's place on the `Ok` side is Ev's ruling on
`docs/DESIGN-FORK-LOG.md` row 25, verbatim: "Silent on a gather refusal,
and held as one `Result` so the state is unrepresentable (A's structural
step), after asking whether it had a downside (2026-10-01, PR 3604
comments)". That ruling was taken when the badge was the retired gate's
verdict; whether a census that ran beside a gather the landing does not
keep should badge is a question for Ev, not a re-baseline.

**Owed.** Ask. If the badge should read the census in both cases, read it
off `LandedRun::checks` rather than `Gathered`. Note what that also does:
a new, empty document lands `EmptyProduct` with a clean report, so it
would show "at rest: clear" too (see
`a-census-that-compared-nothing-reads-at-rest-clear`), and the
unrepresentable state the ruling bought would have to be re-argued.
