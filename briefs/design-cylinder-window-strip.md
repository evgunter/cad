# EMBEDCHART design: a cylinder window's strip past its rim

Read `docs/prompts/designer.md` first; it binds. You are designer A or B; your session title says which. The other designer works the same question independently, and the orchestrator reconciles your two answers.

## The row

`work/embedchart/a-cylinder-windows-strip-past-its-rim-is-covered-by-no-edge-once-its-rulings-end-at-their-corners.md` (P1). Read the whole row; it lists three candidate fixes and a root ("two readings of one vertex in one certificate").

## Background, all merged to main

- **PR 8328 (clip-end K)** reads an image's end at a corner as the other line's held value. `clearance::corner_or_map` does this only where the map's end lies within few_ulps of that value; otherwise the end keeps the map's reading. The soundness rests on the joint concession.
- **The case this costs:** a wedge-through-collar pose (×1.1, Interval) whose cell holds none of the face lost its `Vacuous` cover. Main covered the strip `v ∈ (−5.8e-15, 0)` below the rim only because the window and the ruling's map rounded alike. That pose is pinned refusing: `assert_refuses_at_the_wall_beside_a_cap`.
- **Ownership:** `clearance::window_of` and clearance.rs are EMBEDWALK's. A change there is allowed, but log it in work/embedwalk/log.md and say why.

## What to answer

1. **The candidate fixes.** For each of the three, plus the root fix of one reading of a vertex across images, curve span and extent:
   - Is it sound? Give the argument.
   - Is it decidable without a new ε?
   - Who else reads what it changes? Cite file:line.
   - What does it cost elsewhere?
2. **Probe the most promising one or two** on your branch `embedchart/design-cylinder-strip-<A|B>`.
   - Does the ×1.1 pose return to Embedded?
   - Does anything else move? Cover at least the collar/wedge rows, `self_intersection_proves_injectivity`, `a_reflex_corner_on_a_cells_side`, and the tour walk if feasible.
   - Report the numbers ask by ask.
3. **Recommend** one fix, and a unit split if it is more than one unit. Name what each unit must pin.

Reply via send_message to "@parent". Keep it brief: a verdict per point, with evidence and file:line. Do not open a PR or comment on GitHub.
