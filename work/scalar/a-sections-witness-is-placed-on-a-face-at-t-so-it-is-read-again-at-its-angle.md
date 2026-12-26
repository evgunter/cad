---
id: a-sections-witness-is-placed-on-a-face-at-t-so-it-is-read-again-at-its-angle
kind: issue
title: A section's witness is placed on a face at T, so the ruling sweep's point is read again at its angle
status: closed
opened: 2026-12-25
parent: from-computed-claims-a-zero-tangent-at-a-dual
priority: P1
cost: M
closed: 2026-12-25
pr: 11127
---

Found by `the-ruling-sweep-reads-its-cells-at-t-and-hands-out-selections-as-t-points`. The rule is DL5.2 and DL5.3 (`crates/geom-core/README.md`).

The ruling sweep (`crates/geom-brep/src/pair_section/ruling.rs`) runs on the value channel and chooses a witness for each component, a place. `SectionComponent::witness` is a `Point3<T>`, so `Chosen::on` reads the witness's ruling again at `T`, and `Cell::chosen` enters the angle there as if it stood still. That is the sweep's one `from_computed` mark. A cone pair's touch does not go this way: its point is the closed form of the tangency (`RuledCone::double_root`), with its true tangent.

**Why the field is still at `T`.** One reader holds its geometry at `T`: the section guard in `topo` (`boolean/section_cert.rs`, `certify_section_pair`) places the witness, and a lone point's `Section::touch`, against the two faces, by `ops::place_witness` and `contain::placement_on_carrier` over a `Body<T>`. Every other reader decides which marched branch holds the point, or starts an `f64` march from it, and reads values.

**The shape** (the orchestrator, 2026-12-25). By DL5.3 a finding reads values. What `contain::placement_on_carrier` returns is a selection, so the placement is parted in two: what it gathers from the body (the loops on their carriers, the point rings, the face's region, the surface) stays at `T` and is projected, and everything after it runs at `T::Value` with a `Point3<T::Value>`. `witness` and `Section::touch` become points at `T::Value`.

Two other shapes are refused. Asking the finished base body does not serve: an operand of several solids, or one that a sphere extent or an interior loop cuts in (`one_solid`, `reenter_cut_in`), is a working copy with faces the finished base does not hold. Copying the operand's body out (`copy_out::copied_out`) certifies every record again, so a dual's Boolean could fail for a reason that is none of its own.

**A dual reaches `Chosen::on`**: `topo::subtract` of two crossing rods (radii 1 and 0.6, 0.05 off centre) at `Dual64` reads two witnesses there, and then refuses at the carry, which a dual has no lane for (`CarryError::NoLane`). At `f64` it builds. That was the review of PR 11077 (`briefs/reports/review-pr-11077.md` on `scalar/briefs`, F4). A dual also places a swept witness on a face: `a_loop_past_an_open_wedge_is_out_at_a_dual` (`crates/sweep/tests`), a rod with a sector taken out and a thin rod through the gap, places its loop's witness on both walls at `Dual64`, as at `f64`. In `sweep`'s fast set, counted before the split, no other row does.

`point_touch.rs` calls `place_witness` too, and owes nothing: its point is a closed form of the two carriers (`Form::at`), so it has a true tangent. A placement at `T::Value` takes that point's value.

## Closed by PR 11127 (2026-12-25)

A point's place on a face is decided at `T::Value`, from what the body stores at `T` (`contain::unheld_by_value`, `read_as.rs`). `SectionComponent::witness`, the section guard's `Component::witness` and its `Touch::at` are places at `T::Value`, and `Cell::chosen` is gone with the sweep's last `from_computed`. `a_loop_past_an_open_wedge_is_out_at_a_dual` is the row that places such a witness at a dual, and says so.
