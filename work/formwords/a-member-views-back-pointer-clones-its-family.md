---
id: a-member-views-back-pointer-clones-its-family
kind: issue
title: A member view's back-pointer clones the whole FamilyResult once per overlaid read
status: open
opened: 2026-11-30
priority: P2
cost: M
---

Found while unifying every per-member node on `NodeResult::Members`
(`formwords/binders`, the one gather door `FamilyResult::bodies`).

**What.** `overlay` (`crates/editor-core/src/eval/members.rs`, the
`NodeResult::Members(family)` arm) stands a member in a reader's results
as a `NodeValue` whose back-pointer to its family is
`family: Some(Arc::new(family.clone()))`: each overlaid member of each
family a member's reader sees deep-copies the `FamilyResult` struct (its
`carry`, its keys, its `Arc`'d logs and members, by `Clone`) into a fresh
`Arc`. The gather memo is not lost (`gathered` is an `Arc` the clones
share), so no family is gathered twice, but a family of N members read by
a per-member reader of M members makes M clones where one shared `Arc`
would do.

**Why it is not done here.** Sharing one `Arc<FamilyResult>` means the
results map holds `NodeResult::Members(Arc<FamilyResult>)` (or the overlay
keeps a side table of `Arc`s per family), which touches every
`NodeResult::Members` match site and the memo's prior; the overlay itself
also clones every other result per member, which is the larger cost and
the same change.

**Done when** a member view's back-pointer is an `Arc` shared with the
result it was read from, and the overlay clones no `FamilyResult`.
