---
id: a-second-big-integer-beside-num-bigint
kind: issue
title: quantity carries its own natural-number type beside num-bigint, to stay a zero-dependency leaf
status: open
opened: 2026-11-22
priority: P2
cost: M
design: true
---


`crates/quantity/src/exact.rs` is a hand-written natural-number type (`Nat`: about 300 lines of limbs, multiplication, shift-and-correct division, Machin's series for π) that the once-rounded door (PR 7291) needs, written in-tree because `quantity` has no dependencies (`crates/quantity/Cargo.toml`'s note: it sits below `editor-core` and is re-exported by `pncad`). `geom-core` already depends on `num-bigint` for `sym::Rat`, so the kernel now carries two big-integer types. No ruling that `quantity` must stay a zero-dependency leaf was found (PR 7291's reviewers looked too).

## The question

Is `quantity` staying a zero-dependency leaf worth a second big integer, or should it take `num-bigint` (or a shared in-tree one) and drop `Nat`?

## Read 2026-12-26 (nothing run)

- `quantity` is no longer a zero-dependency crate: `crates/quantity/Cargo.toml` takes `libm`. Its comment now states the leaf property as "no dependency on a crate of the tree", with an external leaf allowed. `num-bigint` is external, so that wording does not by itself rule it out.
- Direction matters for the "shared in-tree one": `geom-core` depends on `quantity`, so `quantity` cannot use anything in `geom-core` (`sym::Rat`, `exact/dyadic.rs`). A shared type would have to live in `quantity` or in a crate below it.
- `num-bigint` is named in the manifests of `geom-core`, `geom`, `geom-brep`, `topo` and `editor-core` (which of these are dev-only was not checked).
- `crates/quantity/src/exact.rs` is 764 lines now, tests included if any.
- The open question narrows to whether the external dependency is worth it for `quantity`'s own dependents.
