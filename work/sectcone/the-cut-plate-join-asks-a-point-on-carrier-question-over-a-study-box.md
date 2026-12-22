---
id: the-cut-plate-join-asks-a-point-on-carrier-question-over-a-study-box
kind: issue
title: The tour's cut plate refuses since the conic foot ordering: the join asks a point-on-carrier question over a study box
status: open
opened: 2026-12-22
---


`demos/tour` `tolerance::tests::the_cut_plate_evaluates_over_its_study_box_with_no_node_refusing` (`tests/tolerance.rs:207`) has been red on main at the default ε since PR 9734 (merge be756e7d364), first in nightly run 50980679397. It is one node refusing:

> node 70: `Boolean { Escalated { decision: Coincidence(Join, Moot), Indeterminate { margin Enclosure [0, 1.5999954e-4], band zero 1e-9 escalate 1e-8, predicate "curve_carrier_gap" } } }`

**Bisect.**
- 9688, 9698 and 9723 are green.
- 9734 is red. Inside it, d4f2c1ec498 ("topo join: retire the frame lane's turn ordering; germs along a conic edge order by foot on its carrier") is red, and its docs-only parent 37d5b5dac99 is green.
- The steps ran in debug with `RUST_MIN_STACK=512M`, and agree with the release points. Every red prints the identical refusal.

**Mechanism** (by reading; not instrumented).
- **Before d4f2c1e:** the join ordered germs along a conic edge by a signed turn about the section frame's axis, `axis·((p − c) × v)` (`turn_of` / `turned_past`, `crates/topo/src/boolean/join.rs:2152`, `:2180` at 37d5b5dac99). It never asked whether a site lies on the conic.
- **After d4f2c1e:** `germ_locus` wraps the circle edge's carrier as `CarriedComponent::closed_loop` (`join.rs:2648` at be756e7d364; `crates/geom-brep/src/pair_section.rs:4024`, pad 0, no runs). Then `edge_facing` → `edge_foot` → `edge_foot_of` finds each site's foot with `carrier.reads(p, band)` (`join.rs:3998`).
- **Where it refuses:** for a closed form, `reads` goes through `witness`. That takes the foot on the whole carrier and decides `foot.on_carrier` with a zero pad (`pair_section.rs:4088-4140`, `crates/geom/src/curves/on_carrier.rs:311`/`:327`).
- **Why it can't decide:** the test evaluates at `Sym<Interval>` over the plate's whole study box, where the radius and the spacing are intervals. There the site-to-carrier gap encloses [0, 1.6e-4]: neither within the zero nor apart.
- **How it surfaces:** `edge_foot` maps it through `join_escalate` (`join.rs:3987`) to `Coincidence(Join, Moot)`.

So the foot ordering asks a point-on-carrier question the turn ordering never asked, and over a parameter box that question has no decided answer. The fix belongs to this program: either the foot ordering must not need the on-carrier decision where the site is on the edge by construction, or the row's contract changes. That second option is a design question.
