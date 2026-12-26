---
id: what-is-still-said-or-offered-as-the-hosts-of-a-parts-name
kind: issue
title: What a refusal or an offer still says of a part's name as though it were the host's
status: open
opened: 2026-12-24
priority: P3
---

Left by PR 10367, which gave "whose is this name" one home (`ReadIn::whose`,
"Whose a name is" in `crates/editor-core/README.md`). None of these loses work.

- `Doc::spoken_name` is still given no read (`Speaker::minted`), so a
  refusal can say a copy's face as the host's.
- A boolean over a copy of an assembled part spells the part's read in
  the host's own level, so no reader can tell whose it is
  (`work/refs/a-boolean-over-a-copy-of-an-assembled-part-spells-the-parts-read.md`).
- A part that holds an older version of itself is not refused, and in one
  case of it the rule is wrong (`Doc::spelled_at` says which).
- A split still records no crossing whose outer side is a part's name
  (`crates/editor-core/tests/rev_fix_xsplit_unreachable.rs` sweeps no such cut).
- The offers beside a vanished name (`resolve/mod.rs`, `merge_offers`,
  `rebind_suggestions`, and the cascade walk's `lookup`) look a name up in
  every table of the run, so one spelled alike in the host and in a copy
  can be offered, or taken for present, from the other. An offer binds
  nothing by itself.
- A name read in a split half or a mirror of an instance's copy is
  refused by split where the cut takes the instance
  (`refactor.rs`, `home`), as before.
