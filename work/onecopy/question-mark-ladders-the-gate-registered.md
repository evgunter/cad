---
id: question-mark-ladders-the-gate-registered
kind: issue
title: Loops that return a band decision's escalation by ? ahead of a later answer, registered by escalation-question-marks.sh
status: closed
opened: 2026-11-06
priority: P2
cost: H
closed: 2026-11-10
pr: 6739
---


Found by `scripts/gates/escalation-question-marks.sh`'s first register
(`onecopy/refusal-standing`, tranche 4; `edge_join` moved here by PR
6553's review). Each site below returns a band
decision's escalation by `?` inside a loop, ahead of a later reading
that could answer definitely. It is a hand-rolled search or identity,
the class of `an-escalation-returned-by-question-mark-ahead-of-a-later-answer`.

Each was dispositioned from its loop header and its hit line. **None is
measured yet.** Read each in full before porting it.

| site | shape | port |
|---|---|---|
| ~~`boolean::solid_contain::point_in_faces` (six on-face reads)~~ | **ported** (`onecopy/refusal-standing`, tranche 5): the pre-pass climbs its faces | — |
| ~~`boolean::rim_wedge::departures` (`abut`)~~ | **ported** (`onecopy/refusal-standing`, QML T1): `climb(Any)` over the two end pairs, a theorem (either abuts) | — |
| ~~`boolean::rim_wedge::rides`~~ | **ported** (`onecopy/refusal-standing`, QML T1): `read_identity` over both ends | — |
| ~~`splitting::containment::certify_plane`~~ | **ported** (`onecopy/refusal-standing`, QML T1): one `read_identity` over every datum; the datum apart names the cause | — |
| ~~`boolean::sectors`' crescent search (two reads)~~ | **ported** (`onecopy/refusal-standing`, QML T2): `climb(Any)` over the four bound pairs, a theorem; a pair's premise in band is kept by `BooleanError::refusal` (PR 6576) | — |
| `splitting::join::conic_pairs` (the first cut) | **WHICH** (place_off ruling, QML T1): the cut rotates the pairing; the `?` stands, the site says so | — |
| ~~`shell`'s moved-walls overlap search~~ | **ported** (`onecopy/refusal-standing`, QML T2): `climb(Any)` over the pieces, read lazily; the overlap only names the fault | — |
| ~~`boolean::surface_group::WrapRims::holds`~~ | **ported** (`onecopy/refusal-standing`, QML T1): `read_identity` over the two coaxial margins | — |
| `boolean::reduce`'s line-cone apex end search | **WHICH** (place_off ruling, QML T1): the end is the root whose spread is read next; the `?` stands | — |
| ~~`ring_path`'s lead-point read~~ | **ported** (`onecopy/refusal-standing`, QML T2): `path_parity` climbs every (piece, arc) pair; any pair at which the path says nothing answers `None`, a pair in band is kept, the rest fold the parity | — |
| `offset_derive::nearest` | an argmin | **filed** (`onecopy/refusal-standing`, QML T2): `an-argmin-by-decided-comparison-is-spelled-three-ways` (a copy of `join::keep_nearer`, and the argmin rule is a design question) |
| ~~`sweep::loft::stacking::rim_pinned`~~ | **ported** (`onecopy/refusal-standing`, QML T1): `read_identity` over the rows | — |
| ~~`boolean::edge_join::joinable` (the chart-class read over the two surfaces)~~ | **gone** (TANG, `tang/edge-join-pair-loci`, 2026-11-29): an `OnPair` joins on its carrier, read at every station with an Off answering first (`edge_join::one_carrier`), so no loop over the two charts is left | — |

`offset_derive::nearest` is listed for its argument, not as a clear
port. An in-band comparison between the best so far and a candidate
leaves the minimum open, unless a later candidate is decided nearer than
both. Whether the ladder's rule applies to an argmin is a design
question.

## What closing it takes

Port each site, measure its reach over the `ci` sets, and pin every
outcome or ranking move. Lower its file's count in
`scripts/gates/escalation-question-marks.counts` in the same commit.
`solid_contain` is the largest and the most used: the point-in-solid
door.

## The callee shape (tranche 5)

`escalation-question-marks.sh` now also registers a `?` on a callee
that reads the band, inside a loop that answers early
(`escalation-question-marks-callee.counts`). These are the HAND-ROLLED
entries of its first register. Each was read in its loop, and none is
measured yet.

| site | shape | port |
|---|---|---|
| ~~`geom_brep::curve_pair::pose::one_line`~~ | **ported** (`onecopy/refusal-standing`, QML T3): `read_identity` over the four end offsets | — |
| ~~`geom_brep::props::curved::sphere_region_material_sign`, `pole_side`~~ | **ported** (`onecopy/refusal-standing`, QML T3): `climb(Any)` over the arcs, a theorem (the pole on any arc); `PropsError::refusal` is the standing | — |
| ~~`profile::seg::arc_arc`~~ | **ported** (`onecopy/refusal-standing`, QML T3): `climb(Any)` over the four ends, a theorem, on `geom_core::ladder` (the ladder moved to geom-core so profile can reach it) | — |
| ~~`boolean::carrier_touch::off_face`, `ball_off_face`~~ | **ported** (`onecopy/refusal-standing`, QML T4): `climb(Any)` over the clusters and over the boundary members, identities; `BooleanError::refusal` is the standing | — |
| ~~`boolean::region::on_boundary`~~ | **ported** (`onecopy/refusal-standing`, QML T4): `climb(Any)` over the edges, a theorem; `RegionRefusal::refusal`, new and exhaustive, stands each as its point-in-loop image does | — |
| ~~`boolean::sectors::rays_within`~~ | **ported** (`onecopy/refusal-standing`, QML T4): `climb(Any)` over the sectors, an identity | — |
| ~~`boolean::sectors::crescent` (its callee reads, beside its decide sites)~~ | **ported** (`onecopy/refusal-standing`, QML T2), with its decide sites | — |
| ~~`boolean::rim_wedge::departures` (its cover reads)~~ | **ported** (`boxfinish/a-rims-cuts-have-an-order`): no search is left: every piece is read, its refusals kept by `Evidence::keep_or_abort`, and `of_pieces` answers what the decided ones make true whatever the kept ones read (`NoEdge`, then `Mixed`). It was **WHICH** (`onecopy/refusal-standing`, QML T4), and which piece came first rested on the rim's own zero | — |
| ~~`census::span_clear`~~ | **ported** (`onecopy/refusal-standing`, QML T6): `climb(Any)` over the boundary's members, a theorem (anything meeting answers "not clear"); each member's reader reports into a buffer of its own, and only the ranked kept member's report reaches `errors` (`census-span-clear-readers-push-their-refusal-as-they-read`) | — |
| ~~`chart_region::polygon_relation`~~ | **ported** (`onecopy/refusal-standing`, QML T4): `climb(First)` over the vertices, an input premise (uniform only where the boundaries do not cross), `Alike` once 6592 lands; `ChartRegionError::refusal`, new and exhaustive, is the standing | — |
| ~~`ray_walk::on_boundary`~~ | **ported** (`onecopy/refusal-standing`, QML T4): `climb(Any)` over the segments, a theorem | — |
| ~~`replace_face::carried_alike`~~ | **ported** (`onecopy/refusal-standing`, QML T1): `climb(Any)`, any sample past ε answers "not alike" (a theorem) | — |
| ~~`shell::band_seam`, `wraps_its_period`~~ | **ported** (`onecopy/refusal-standing`, QML T4): `climb(Any)` over the two sides (an identity) and over the boundary cycles (a theorem); `winds_once` returns its one reading, `Indeterminate` | — |
| ~~`stands::face_interior_point`~~ | **ported** (BOXFINISH, 2026-12-25): `climb` over the candidates, `Any` where any point of the face serves alike and `First` where the point read may matter (`stands::PointRead`) | — |
| ~~`stands::witness_insides`~~ | **ported** (`onecopy/refusal-standing`, QML T5): `insides_at` climbs `Any` over the probed shells, a theorem (a witness on any shell says nothing); the kept reading is ranked by `Evidence`, a limit before an in-band one, where the loop returned the first | — |
| ~~`boolean::insert::held_cut`~~ | **ported** (`onecopy/refusal-standing`, QML T5): `climb(Any)` over the cuts, each cut's reads premises inside its rung; any held cut answers, its owner only naming `SharedVertexCrossings` | — |

## The assignment-exit loops (outside the gate)

The gate's callee register does not see a loop whose answer leaves by
assignment (`found = Some(..)`, `answer = Some(s)`, read after the
loop): its header names the gap. PR 6574's review asked for these to be
kept somewhere checkable, so they are listed here. **34 lines in 24
loops**: the sweep's wider exit shape (an assignment of `Some(..)` or to
`found`) less every loop the gate's own exit rule (a `break`, or a
`return` of a value or a bare binding) already reads. The count is the
same at 6574's first head (`42d9cc9759`). The review's 43 was the
sweep's 126 lines that exit early less the register's 83, which counts
a line the two scans read differently on both sides. Each loop was read
once at its hit lines and its exits.

| loop | `?` lines | disposition |
|---|---|---|
| `geom_brep::certify::run_checks` | 4367, 4546, 4572, 4579 | NOT A SEARCH: every sample is checked; `tangent_prev` is running state |
| `geom_brep::pair_section::torus_arms::square_folds` | 948 | NOT A SEARCH: both folds are collected |
| `geom_brep::pair_section::matched` | 1584, 1598 | NOT A SEARCH: a unique-holder read (two holders are a `Desync`), so every branch is read |
| `geom_brep::pair_section::ended_by` | 1718, 1757 | NOT A SEARCH: a unique-holder read |
| `geom_brep::pair_section::site` | 2684 | NOT A SEARCH: a unique-holder read (a site on two components refuses) |
| `geom_brep::pcurve_cache::projected::met_floors` | 2354 | NOT A SEARCH: a fold |
| `geom_brep::props::curved::unanimous_rim_side` | 1283 | **ported** (`onecopy/refusal-standing`, QML T1): `climb_agreeing` over the rims. A move is reachable only at the rounding's width: every rim is required at `lo` or `hi` first, so each rim's margin is ±(hi − lo) up to how far its level sits from that extreme (within the band), and the rims read in band together or not, except where `hi − lo` itself sits at the band's edge |
| `geom_brep::props::curved::torus_chart` | 5389 | NOT A SEARCH: a fold over every loop |
| `step_import::entities::loop_u_wrap` | 2084 | NOT A SEARCH: every use is read (an `Option` `?`, running `prev`) |
| `sweep::blend::surgery::ring_clearance_pass` | 2874, 2887, 2896 | NOT A SEARCH: a minimum over every ring. It raises the argmin question `offset_derive::nearest` raises above |
| `topo::boolean::contact_verify::tangent_pass` | 504 | NOT A SEARCH: every sample is checked |
| `topo::boolean::fate::piece_beside` | 1282 | NOT A SEARCH: every holding face is collected |
| `topo::boolean::insert::mint_plans` | 932 | NOT A SEARCH: every plan is keyed |
| `topo::boolean::insert::fan_germ_dir` | 2590 | NOT A SEARCH: a unique-holder read (two rays within one pair refuse) |
| `topo::boolean::join::surface_pair_reach` | 2976 | NOT A SEARCH: a maximum over every pair |
| `topo::boolean::join::seam_germ_side` | 5653 | **HAND-ROLLED, the agreeing shape**: ported to `ladder::climb_agreeing` (`a-ladder-that-checks-its-answers-agree-has-no-home`); its `?` is now a rung |
| `topo::boolean::ops::apply_cut_ins` | 7211, 7212 | NOT A SEARCH: a unique-holder read (a second holder is unread) |
| `topo::boolean::recl::resolve_edge_edge` | 1614 | NOT A SEARCH: each slot is filled from its own face |
| `topo::boolean::reduce::face_tree` | 918 | NOT A SEARCH: every face's box is collected |
| `topo::boolean::solid_contain::ray_crossings` | 4521 | NOT A SEARCH: every meeting is counted |
| `topo::boolean::vtxfac::classify_vertex_on_face` | 867 | NOT A SEARCH: every sector is collected |
| `topo::census::chord_on_edge` | 9213, 9239, 9244 | NOT A SEARCH: both halves are collected |
| `topo::offset_nappe::group_nappe` | 181 | **ported** (`onecopy/refusal-standing`, QML T1): `climb_agreeing` over the faces; a face in band is kept, a stale or straddling face stops the read |
| `topo::pcurves::pcurve_pass` | 5402 | NOT A SEARCH: every face's findings are collected |

A unique-holder read is not the agreeing shape: two holders are a
contradiction, so the read needs every element, and a `?` in band
refuses what the uniqueness needs.

## Moved out at closing

- The agreeing loops PR 6606's review listed: `agreeing-loops-left-beside-climb-agreeing` (P3).
- The `?` inside a rung, and the `rung:` register proposed for it (PR 6675's review): `a-question-mark-inside-a-rung-is-registered-nowhere` (P3).
