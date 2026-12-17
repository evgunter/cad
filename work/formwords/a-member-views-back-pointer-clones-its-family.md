---
id: a-member-views-back-pointer-clones-its-family
kind: issue
title: A member view's back-pointer clones the whole FamilyResult once per overlaid read
status: closed
opened: 2026-11-30
priority: P2
cost: M
branch: formwords/member-view-shares-its-family
closed: 2026-12-06
pr: 8417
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

**The same class, at the projection** (found by 7938's review): a member
read projected for its reader (`wire::member_projected`, `xs[i]`) keeps
the family it was read out of as `projected_from:
Some(Arc::new(family.clone()))` at each of its two returns, so every
projected read clones the `FamilyResult` again. Both back-pointers
(`NodeValue::family` for a member's view, `NodeValue::projected_from`
for a projected member) are `pub` fields, and the gather memo's
coherence rests on every clone sharing `gathered`; one shared
`Arc<FamilyResult>` would make both pointers one `Arc` clone and take
the reliance on the fields off the memo. **Done when** neither the
overlay nor the projection clones a `FamilyResult`.

## Closed (2026-12-06)

PR 8417. `NodeResult::Members` holds one `Arc<FamilyResult>`, and both
back-pointers share it: a member's view (`overlay`, `NodeValue::family`)
and a projected read (`wire::member_projected`,
`NodeValue::projected_from`) each take an `Arc::clone` of the family the
results hold. `FamilyResult` no longer implements `Clone`, so no site can
copy one, and its gather memo holds its slots directly rather than
relying on clones to share them. The overlay's copy of every other entry
per member, and `wire::with_replaced`'s per projected read, are
`a-member-and-a-projected-read-copy-every-result`.
