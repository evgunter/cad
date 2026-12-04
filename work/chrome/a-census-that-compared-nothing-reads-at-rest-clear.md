---
id: a-census-that-compared-nothing-reads-at-rest-clear
kind: issue
title: a census that compared nothing reads 'at rest: clear'
status: open
opened: 2026-12-03
priority: P4
cost: M
---


Found at review of `badge-every-union` (PR 8171). Filed so Ev can rule
after the fact on a behaviour that PR took on the orchestrator's ruling.

**The behaviour.** Since PR 8171, `DocSession::land`
(`crates/viewer/src/session.rs`) takes the at-rest badge for every gathered
product whose checks ran. A document with one placed body has a census of
one arrival, which compares no pair, finds nothing, and
`frame::at_rest_badge` (`crates/viewer/src/frame.rs`) draws "at rest: clear"
(`Tone::Advisory`). Pinned by `crates/viewer/tests/landing_gathers.rs`
`a_part_document_lands_on_one_gather`.

**For keeping it.** It is the literal reading of `[assertions]` ("no
outcome of the census is silence"; "the census is each `⊔`'s door") and of
the row PR 8171 closed ("the badge reads each `⊔`'s census, whatever the
document instantiates"). Gating on the document's shape is the viewer
policy that row removed.

**Against.** Zero comparisons read as a positive verdict: "clear" claims a
look that did not happen. It is also inconsistent at the edges: an empty
document (`EmptyProduct`) shows no badge, while a one-body document shows
"clear".

**The honest fix, if Ev wants one.** Silence, or a different word, where
the census compared nothing. `ChecksReport` cannot say that: a zero-pair
census and an all-clear one both leave no `CheckId::AtRest` finding. The
fix needs the census to report what it compared (an arrival or pair count
per census), carried in the report for the badge to read. It is not a
filter on the report as it stands.

**Ev (in chat, 2026-12-04):** having heard how this compares with the other cases (no badge when the document is empty, the gather refuses or the checks didn't run; the general checks badge silent when clean), "silence would also be good on a single body tbh", but "not worth extra code though". Ev also expects to revisit the badge later, possibly showing it only when there is a finding, and is not sure yet what to want.

So: no census pair count is to be added for this row alone. If the badge is reworked (for example, shown only when there is a finding), single-body silence should fall out of that rework. Until then, "at rest: clear" on a single body stands.
