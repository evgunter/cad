---
id: a-negative-extrude-names-its-sketch-plane-cap-the-end-cap
kind: issue
title: an extrude with a negative distance names the cap on its sketch plane the end cap, where CapEnd says the start cap is on the sketch plane whichever way the sweep points
status: open
opened: 2026-12-13
priority: P2
cost: M
refs: [a-row-of-holes-lights-the-checks]
---


Filed by a filer lane for the UX orchestrator, 2026-12-13, from exploratory drive 2 and a design review of it. Read in the tree at `3344c734d4`; nothing was run by this lane.

## Finding

In exploratory drive 2's run 3 (`work/ux/a-row-of-holes-lights-the-checks.md`, "Drive 2 follow-up" item 3), the pin is drawn on the plate's bottom face and extruded with `distance` = −10 mm, which runs it up through the plate. The checks then name the pin's cap lying on the plate's bottom, which is the pin's sketch plane, as its **end cap** ("each member's copy of the pin's *end* cap").

The code does this:

- `wire_extrude` (`crates/editor-core/src/eval/wire.rs:2337-2369`) lowers a signed distance `d`. When the sweep refuses `NegativeDepth`, it sweeps `|d|` with `ExtrudeSide::Along` and lifts the body `d` along the profile's `z` (`Some(distance)` at `:2364`, `lifted` at `crates/editor-core/src/eval/anchor.rs:494-517`). Its doc says so: "the extrude is the sweep of `|d|` whose start cap sits `d` along the profile's `z`".
- The kernel's `bottom` cap is the one at the start of the sweep it was given (`crates/sweep/src/extrude.rs:211-215`), and `name_extrude` names `bottom` `Cap(Start)` and `top` `Cap(End)` (`crates/editor-core/src/names/emit_sweep.rs:225-230`). After the lift, `Start` is at `z = d` and `End` is at `z = 0`, on the sketch plane.

The name's own definition says otherwise. `CapEnd` (`crates/editor-core/src/names/role.rs:648-662`) defines `Start` as "where the sweep vector starts: on the sketch plane it is measured from" and `End` as "on the sketch plane translated by it", "so both variants hold whichever way it points". The kernel's `Extruded::top` and `bottom` docs say the same of a signed `w` (`extrude.rs:202-215`). Under a negative distance, then, the face on the sketch plane carries the name the definition gives to the far face.

What follows from this, all unverified:

- The checks and failure text call the sketch-plane face "end cap", which is the word a person reads (`a-row-of-holes-lights-the-checks` item 3).
- When a variable-driven distance changes sign, both cap names move. A reference to `Cap(End)` (a profile drawn on the far face, a fillet on its rim) jumps from the far face to the face on the sketch plane. Under the definition it would stay on the far face and follow the body across the plane. FORK 22 (`docs/DESIGN-FORK-LOG.md`, row 22) measured that behaviour under the old signed distance, and FORK 238 (PR 6298) returned to a signed depth.
- `the-coincidence-doors-construction-facts-have-no-one-source`'s 2026-12-13 note (a cap lies on the face its profile is drawn on) would have to key on which cap is on the sketch station.

## Fix

The candidate this lane sees: lower a negative distance as `|d|` with `ExtrudeSide::Against`, the kernel's own side (`extrude.rs:202-215`, `w = −n·depth`), and not as a lift. The kernel's `bottom` then stays on the sketch plane, so `Start` does, and `crates/sweep` is untouched, as the VSEAM plan asked (`work/vseam/log.md:443`). Why the lift was chosen over `Against` was not found; that has to be answered before switching. The alternative is to keep the lift, swap the two names under it, and keep the lift's frame and reach reading as they are.

Before either: a test that pins the two cap names for d = +10 mm and d = −10 mm against the face on the sketch plane, and a check of what a saved document's cap references bind to after the change (the persisted-name question).

## Priority and cost

P2. Names are what references and checks bind to, and documents written under the current naming entrench it, so it matters soon. It blocks no authoring. M: a lowering change or a name swap, the pinning test, and re-baselined rows that name a negative extrude's caps.
