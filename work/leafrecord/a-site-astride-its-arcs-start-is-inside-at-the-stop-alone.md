---
id: a-site-astride-its-arcs-start-is-inside-at-the-stop-alone
kind: issue
title: A site whose box stands astride its arc's start reads inside the arc though a member before the start is off it, where the foot has no reach
status: open
opened: 2026-12-27
priority: P2
cost: M
---

Found by the review of PR 11855, on main too. That PR's cure of the gap from an arc's end does not reach it.

**The reader**: `CarriedComponent::within_span` (`crates/geom-brep/src/pair_section.rs`), asked with no
reach along the carrier (`along` is `None`). It names the site's parameter in the turn from the arc's
start (`Period::at_or_above`) and asks the gap to the stop alone.

**The pose**: the unit arc over (0, 1), the site a box ±w about its start, w from 1e-9 to 0.5. The box
answers "inside" with nothing open. Its member at −w/2 is named a turn on, past the stop, and answers
"not on it". With a reach of 1e-10 the start is asked too, and the box stays open.

**Not known**: whether a document reaches it. `place_leaving` asks the nodes first, which likely guards an
arc that starts at one.

**What not to do without measuring**: hold the copy a turn on in the gap itself
(`Period::copies_from`). Every box that stands on an arc's start would then be open against its stop, one of
no width by its rounding too.

**Closes when** the start is asked there as well, or it is shown that no caller hands it such a box, with
the pose as a row.
