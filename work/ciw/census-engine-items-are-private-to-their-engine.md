---
id: census-engine-items-are-private-to-their-engine
kind: unit
title: topo's engine items are private to their engine, and engine-leaves is deleted
status: closed
opened: 2026-12-11
closed: 2026-12-27
priority: P2
cost: X
points: 12
refs: [8965]
---

**The question (Ev, PR 8965 Q7e, asked for an explanation).** `[topo.homes]`
(`crates/topo/README.md`) already rules that an operation's directory
(`boolean/`, `splitting/`) is a leaf: its `pub` items are its doors,
re-exported by `lib.rs`; nothing outside it imports from it, test code
included; neither operation imports the other. Today Rust does not hold
that rule. `boolean` and `splitting` are `pub mod`, so any module of
`topo` can write `crate::boolean::<anything>`, and a grep gate holds the
rule instead: `scripts/gates/engine-leaves.sh` counts every outside
mention of an engine's items, 1,818 of them, and since PR 8966 reds when a
count rises above the merge base's.

**Proposal.** Make Rust's visibility say what the clause says. Each item
inside an engine is declared `pub(in crate::boolean)` (or
`crate::splitting`), visible only inside its own engine; the doors stay
`pub` and are re-exported at the crate root. An outside module, or the
other engine, that names an engine's insides then fails to compile, and
`engine-leaves.sh` is deleted. The rule is unchanged; only its holder
moves from a text count to the compiler. The cost is the move itself:
the 1,818 outside mentions are code that today reaches into an engine and
must move to the engine, go through a door, or become a crate-root
reading (the clause's rule 2). That move is owed under the clause
already; the gate's counts are its list.

**The alternative weighed.** Split each engine into its own crate
(`topo-boolean`, `topo-splitting`). "Neither names the other" becomes a
Cargo fact as well, but the homes the clause names change, and a
crate-root reading both engines share would have to move to a third
crate. The designers leaned to visibility.

**Ev's answer (PR 8990, 2026-12-12): visibility, approved.** "concept is
good; that is an intimidating number of outside mentions, but hey, at
least that'll be something compute-light for your subagents to work on.
(but if it seems like there aren't a few nice patterns to make those go
through instead, we might need to reconsider)". So the unit's first step
is to sort the 1,818 outside mentions by the route each would take
(into the engine, through a door, a crate-root reading) and check that a
few patterns carry most of them. If they do not, the unit goes back to
Ev before any code moves.

## The sort (2026-12-15)

The gate's counter, run on main at `e758923fa5`, counts 1,559 sites (the
1,818 above has fallen since). Sorted by the route each takes:

| route | sites | what it takes |
|---|---|---|
| a door named outside its engine, through the root (`crate::union`, a bare re-exported name) | 648 + 34 in the other engine | nothing: doors stay `pub` |
| a door spelled through the engine's path (`crate::boolean::Op`) | 109 | the path becomes the root's |
| a crate-wide qualifier inside an engine (`pub(crate)`, `pub(super)` in a `mod.rs`) | 387 | `pub(in crate::<engine>)` |
| lib.rs's own re-exports, and refused bindings | 26 | nothing, or spell the name |
| an engine's inside named from outside | 355 (99 names) | a move |

The 355 fall into six clusters, each one pattern:

1. **splitting's loop containment and its arc readers** (`containment`,
   `pieced_arc`, `spline_arc`, `spiric_arc`; ~120 sites, `OnEdge`,
   `LoopEdge`, `ArcRefusal`, ...). They name no splitting type, so they
   are crate-root readings (rule 2): a module move to the root.
2. **boolean's readings at rest** (`RestTangent`, `FaceUnread`,
   `tangent_pair_at_rest`, `rest_line_in_both_faces`,
   `carrier_pair_decided`, `rest_pair_verdict`, ...; ~60 sites, read by
   the census at rest and `merge_faces`): a module move to the root.
3. **a test that reads an engine's inside** (`link/cone_fuzz.rs` over
   `sectors`/`vtxfac`, root `#[cfg(test)]` modules naming engine items;
   ~90 sites): the test moves into the engine.
4. **a test fixture declared in an engine** (`splitting::reassembly::
   quad_prism`; ~33 sites): it moves to `test_support_fixtures`.
5. **`lib.rs`'s `test_support` levers over engine insides**
   (`through_the_join`, `section_report`, `take_bridges`, ...; ~25
   sites): the lever's body moves into its engine, as a `pub` door.
6. **single readers** (`Chord`, `describe_edges`, `boundary_edges`,
   `index`, ...; ~30 sites): each goes the way of one of the above.

So a few patterns carry all of them, and the unit goes ahead, one PR
per cluster, the last flipping the visibility and deleting the gate.

## Progress (2026-12-16)

Merged: cluster 1, the loop containment and arc readers to the root
(PR 9473); cluster 4, `quad_prism` to `test_support_fixtures` (PR 9476);
cluster 5, `test_support`'s levers into `boolean::levers` and
`splitting::levers` (PR 9477); and the largest part of cluster 3, the
gathered-cone fuzz into the boolean (PR 9478). On main after them the
counter reads 977 sites (from 1,559), of which ~118 still name an
engine's inside, over ~42 names:

- **cluster 2, the boolean's readings at rest** (~45): `RestTangent`,
  `FaceUnread`, `tangent_pair_at_rest`, `line_through_both_faces`,
  `rest_line_in_both_faces`, `tangent_table_at_rest` (`boolean/mod.rs`),
  `carrier_pair_decided`, `carrier_pair_relation`, `SameCarrier`,
  `PairVerdict` (`boolean/carrier_pair`), `rest_pair_verdict`,
  `incident`, `joinable_at_rest`, `spline_known::shared`, read by
  `census.rs`, `merge_faces.rs` and `review_d18.rs`. Not a pure `git mv`:
  `carrier_pair` takes the boolean's `Operand` (`Over::Moved`), so its
  signature must lose the operand, or `Operand` move to the root, before
  the module can leave (rule 2).
- **the rest of cluster 3**: root `#[cfg(test)]` code naming insides
  (`tier3_tests.rs` over `boolean::{finish, combine, describe_edges}`,
  `instance.rs` over `combine`, `review_d18.rs`, `lineage.rs` over
  `SplitNaming`), which moves into its engine.
- **cluster 6, single readers**: `describe_edges`/`boundary_edges` read by
  `merge_faces.rs` and `splitting/finish.rs`; `bound_side`/`EntryFault`
  (splitting) by `vertex_section.rs` and `boolean/sectors.rs`;
  `reduce::index` by `injective.rs`; `insert_hollow_voids` by `shell.rs`;
  `combine::graft_placed` by `finish.rs`; `Exempt` by `one_region.rs`.
  `Chord` (6) is the census's own over-count of enum variants of that
  name, and goes with the gate.
- then the doors spelled through an engine path (~73) become root paths,
  the crate-wide qualifiers (323) become `pub(in crate::<engine>)`, and
  the gate is deleted with `[topo.homes]`'s sentence naming it.

The last step is compiler-driven. A cold `cargo check -p topo --tests`
took 13 hours on the laptop this ran on, so it wants a faster box, or
CI as the compiler.

## Merged from `engine-leaves-by-visibility` (2026-12-24, tracker clean-up)

What this one adds:

- **What is left to check once the compiler holds the rule.** Every `pub` item of an engine is re-exported by `lib.rs`; no crate-visible item sits in an engine; and root code, or the other engine, names a door only through the crate root. Say for each whether a lint already holds it before a gate is written.
- **`S5` waits on this row**, so that it is re-read when the import edges between the two engines are gone.
- The move rows it waited on (`section-cert-classification-takes-no-body`, `bound-side-reading-waits-on-link-metric`, `corner-and-apex-readings-take-no-body`, `the-trace-still-reads-the-root-doors-in-topo`, `splitting-arc-readers-take-no-body`) hold single moves of the clusters above. Read each before moving its items.

Cluster 2, the boolean's readings at rest, is ONECOPY's `the-census-sort-of-a-boolean-refusal-has-no-legal-home-under-topo-homes`: one lane takes the two together.

Band P4 → P2 (2026-12-24): the merged row was P2 and `S5` (P2) is parked here. It is the last step of a ratified layering, and not a guard alone.

## Counted again (2026-12-27, main `6392ca01cdc`)

1,013 sites, against 977 on 2026-12-16: 703 that name an engine (43 of them
`lib.rs`'s own) and 310 of the other kinds, 305 of those crate-wide qualifiers
in the engines. Of the 703, 112 name an
engine's inside, over 42 names, against about 118 over 42; 152 spell a public
door through its engine's path. The clusters are the ones above, so the plan holds.
New since: `held_pair_decided`, `tangent_table_along`,
`section_cert_rows::torus_sheet`, `zip::Roots`, `join::conic_pairs_of_sites`,
`reassembly::reglue_pair`.

`carrier_pair` no longer takes the boolean's `Operand`: the side whose faces a
verdict moves is a `geom_brep::PairSide`.

`is_conventional_vertex` and `incident`, whether one cell bounds another, are in
`cell.rs` beside `Cell`, and root code names `Cell` through the crate root
(2026-12-27).
Cluster 2's readings of two faces at rest are at the crate root
(`touch_at_rest.rs`, `carrier_pair.rs`, `contact_verify.rs`).

The grafts and the void insert are the root's (`graft.rs`, `voids.rs`), with the
union-find the Boolean joins keys through (`union_find.rs`), the zip's fusion
order (`fuse.rs`) and the side of a plane a bound leaves into
(`plane_side.rs`, with `PlaneSide` itself) (2026-12-27). `graft.rs` and `voids.rs` cite this row at
each `BooleanError`: a graft refuses in the Boolean's type, which is public. The
markers go with `engine-leaves.sh`.

Cluster 6's `describe_edges` and `boundary_edges` are in `describe.rs`, and the
join of two edges is in `edge_join.rs`, both at the root (2026-12-27). The join
raises its own fault, which the Boolean words as its own (`From<JoinFault>`,
`boolean/join_stage.rs`), so nothing outside the Boolean reads its refusal
routes for it.

## Done (2026-12-27)

Every item inside an engine is `pub(in crate::<engine>)` or narrower, and
`engine-leaves.sh` is deleted with its markers. No door was kept for a test.

- **Every `pub` item of an engine is re-exported**: clippy's
  `unreachable_pub` holds it.
- **No crate-visible item sits in an engine**, and **neither engine names a
  door of the other**: `scripts/gates/engine-doors-cross.sh` holds both, with
  the doors read from `lib.rs` (PR 9482, option A). `Operand` is the crate
  root's (`operand.rs`), since the split's rows name one.
- Left where it is: `OperandRecords` in the Boolean
  (`work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them.md`),
  and the arc readers' move to `geom-brep`
  (`work/onedoor/splitting-arc-readers-take-no-body.md`).
