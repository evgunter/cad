---
id: the-predicate-census-does-not-read-a-prove-sites-name
kind: issue
title: The predicate census does not read a prove site's name
status: closed
opened: 2026-12-04
priority: P2
closed: 2026-12-24
pr: 10483
---

Found on PR 8161's fix pass.

`test_utils::source::predicate_census` (`crates/test-utils/src/source.rs:1678`) lists the names handed to `decide` sites, by literal, by a declared carrier call, const or table. A name handed to `prove(` is not a census site: `CONE` (`crates/geom-brep/src/curve_face/line_patch.rs:650`) is unlisted on main, and PR 8161's `NARROW_SPREAD` (`line_patch.rs:838`) and `conic_stored_root_bracket` (`crates/geom-brep/src/certify.rs`, `admit_stored`) are unlisted the same way. So `geom-brep::all recourse_roster::every_decided_name_is_read` and `curve_face::rows::every_door_name_carries_a_listed_prefix` cannot see a proved sign's name: a new one is not held to the door's prefix and is not checked for a reader.

A second shape, closed by PR 8161 where it met it and still open in general: a const handed to a carrier INSIDE A TUPLE is not seen (`past_band((WINDING, NARROW_WINDING), ..)` dropped `WINDING` out of the list without a red). PR 8161 re-spelled its own sites with plain arguments; the census still passes silently on the next tuple.

`k_stats::param_order` is the same: its names (`pcurve_span_covered`, `curve_pair_span_held_end`, and the fix pass's `curve_face_bracket_scalar_order` in `curve_face/cross.rs`) are read by no roster.

What it needs: `prove(` read as a site beside `decide(` (and the rosters' lists grown by what that finds), and a tuple argument either read through or refused by the census as a shape it cannot read.

**2026-12-24:** a decide door takes a variant of a closed enum (`geom_core::decisions!`) and never text (PR 9460), and the census this row is about, `test_utils::source::predicate_census`, is deleted with every roster that ran it. `prove(` and `k_stats::param_order` take a decision as `decide` does, and a tuple that carries one carries a variant.
