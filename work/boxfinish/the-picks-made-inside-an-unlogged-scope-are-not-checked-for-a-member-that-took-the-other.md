---
id: the-picks-made-inside-an-unlogged-scope-are-not-checked-for-a-member-that-took-the-other
kind: issue
title: The picks made inside a k_stats::unlogged scope are not checked for a member that took the other candidate
status: dispatched
opened: 2026-12-24
priority: P2
cost: M
---

## What

`geom_core::k_stats::Pick` states what a pick off the record has to hold:
whatever is handed on is true of every member of the box, whichever
candidate that member takes, and a conclusion about all the candidates is
never drawn from the one kept. Every call of `respell` and `steer` is
checked against it, one by one. A pick that a reader makes inside a
`k_stats::unlogged` scope is the same thing by another door, and none is.

The scopes that choose, by ledger row: `Period::near`'s mark walk,
`Azimuth::near`'s cut side and `box_atan2` (F31); a direction's axis (F43);
a foot's search (F55); the point that a ring is placed by (F59,
`pcurves_rings.rs` `reference_point`); the directions two faces are parted
along (F61, `separating.rs`); which corner is at a singular point (F53,
`chart_singularity.rs` `corner_at`); what steers a volume's walk (F63); an
arrival's own pairs (F69); a clear candidate (F71); and `topo::draft`'s two
(F75); and the point two are read about (F73, `props/mod.rs`
`first_by_coordinates`). `pcurve_cache.rs` (F47), `clearance.rs`
(F41) and `props.rs` (F48) hold readings off the log, and which of them
choose is to be read too; so does `held.rs` (F38), a debug assertion.

The list is every line of `crates/*/src/**/*.rs`, comments and test modules
left out, that calls `unlogged(` or `unlogged_but_escalations(`. It does not
see a scope opened through another function, nor `detached(` with its recording
dropped, which is the same thing and names no row.

## What is owed

The table that the picks have: each scope's pick, its kind, and the reason,
with a member that differs wherever there is one. The scopes then say their
kind as the doors do, so that `flagged_census` can hold the ledger to it.

## The table (2026-12-25, main at 02b9ed2b4a2)

All by reading: no member was drawn or driven. 26 production calls, besides k_stats.rs's own door. One can hand on something false of a member: F75, in the text of a refusal, and no certificate rests on it.

**F75, `draft.rs`.** `shells_nest` takes the wall from `passed_by`, and from it which of two shells was passed (`own`). With no wall named it takes `!around.changed`, so if the draft changed both shells it always says that `of` was passed. A member that does name a wall, on `of`'s shell, says `around`. `turned_over` answers "none" for every open sign, so a box can get there; so can `f64`, where several walls moved at once. Also, `passed_by` falls through from an open `turned_over` to the one drafted wall at the corner, and names it though another wall may have turned over the point.

| row | scope | picks | kind | a member that differs | why it holds |
|---|---|---|---|---|---|
| F31 | period.rs `near_turns` | which copy, a period apart | names of one value | short of the mark that the box is astride | true of the point; a run read off the name is the caller's duty (PR 11017 checked the callers that step) |
| F31 | azimuth.rs `named` | side of the cut | names of one value | astride the cut | equal modulo a turn |
| F31 | mate/solve.rs `box_atan2` | the same, of a spin | names of one value | astride the cut | one angle; I did not read what the solver does with names a turn apart |
| F38 | held.rs `check` | nothing | assertion | none | debug only |
| F41 | clearance.rs `run`, `min_separation` | cells to split, witness first | search | another violation or bracket | a violation is verified, a bracket prices every pair dropped, an open reading refuses |
| F43 | seg.rs `axis_of` | which way along the axis | decision | none: an open sign refuses | every member's sign |
| F47 | pcurve_cache.rs `fitted_refusal_without_lane` | which refusal | names a refusal | one with a decided defect | refused either way |
| F48 | props.rs `lifted_closed_form` | nothing, a second reading | second reading | none | its premises are on the log already |
| F53 | chart_singularity.rs `corner_at` | which corner is named | several true names | an earlier corner | the one named is decided at the point. Two distinct vertices within the zero of one pole: not checked that tier 1-3 rules it out |
| F54 | census.rs `edges_overlap`, curved.rs `meet_unlogged_past` | the route | decision | none | a refusal hands on its escalations |
| F55 | on_carrier.rs `settle`, `seek_foot`; one_foot.rs `search` | the foot's place | search | another place | only what the admission or the gap certifies is claimed |
| F59 | pcurves_rings.rs `reference_point` | which point is asked | search | another sample | one shift for the whole ring; the side is decided after, on the log |
| F61 | separating.rs `face_axes`, `OperandAxes::of` | directions tried | search | one that merges two axes | "apart" is decided along one; "not apart" claims nothing |
| F63 | settle.rs `probe_reads` | whether to refine | search | one that refines further | two logged readings settle the claim |
| F67 | span.rs `witness_params` | points a run is read at | decision | one whose foot is inside | an open one is handed on |
| F69 | census.rs `OwnPairs::clean` | arrivals read again | search | one clean where the box is not | clean over the box is clean at every member |
| F71 | census.rs `opposed_area` | whether apart | decision | one that decides where the box says `Unread` | the answer is the pair's name on the record. The open escalation is dropped: check that such a leaf is split and not refused as final |
| F73 | props/mod.rs `first_by_coordinates` | the point read about | search | another order | one volume from either. A torus loop off its torus within the band differs by about that much; I did not bound it |
| F75 | draft.rs `turned_over`, both | the wall named | names a refusal | one that names a wall | **not always: above** |
| F78 | solid_contain.rs `before_rays` | faces read | decision | one that stops earlier | every holding face says `OnBoundary` |

**Dropped `detached(` recordings**, with PR 11128's rows: these hold by reading: F80 `lies_within`; F81 `edge_error`; F82 `carriers_crossed`; F83 pictures and the debug assertion; F86 `decide_cover`; F89 `choose_quarters`.
- **Not settled:** F81 `vertex_errors` reads an open closure as not closed; I did not trace what a missed copy leaves.
- **I saw no row there for** k_stats.rs `past_by` (holds: an open sign is handed on as open), locus.rs `definite_over_in_band` (holds by its own account) and offset_axial.rs:1308 (not read to the end). F85 `line_on_plane` also not read to the end.
