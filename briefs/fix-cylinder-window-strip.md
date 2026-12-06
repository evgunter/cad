# Fix: a cylinder window's strip past its rim (P1)

Row: `work/embedchart/a-cylinder-windows-strip-past-its-rim-is-covered-by-no-edge-once-its-rulings-end-at-their-corners.md`.
Read its "## Design (2026-12-06, two designers, converged)" section: it binds.
Branch `embedchart/cylinder-window-strip`. Set the row to `status: dispatched` with that branch on it, in your first commit.
Discipline: `docs/prompts/trace-then-fix-common.md`.

## Probes to start from

- `embedchart/design-cylinder-strip-A`: `PROBE_LOOPS` is U1 (a new `Boundary.loops`, the union of `extent_of` per loop, built in `boundary_of` and read in `sheets` on `Extent::Wraps`); `PROBE_RECT` is U2.
- `embedchart/design-cylinder-strip-B`: `PROBE_STRIP`, `PROBE_FIX`.

Build it properly, not behind flags.

## One PR, two parts, landing together

**U1: `Extent` per axis.**
- On an axis with no period, on a chart with no singular set, the face's extent is the hull of every loop's lifted rows with corners met (`extent_of` per loop, unioned). This holds even where another axis wraps.
- `Wraps` stays only for the periodic axis.
- Every loop counts, not only the outer one.
- `face_extent`'s line check must also apply to lines held on that axis. Today `Wraps` returns before that check.
- Correct the docs of `Extent::Wraps` and `Boundary.extent` for the axis with no period. They are agent-written; retire the line saying the hull says nothing on either axis.
- The hull is built in `clearance::boundary_of`, which is EMBEDWALK's file. Log the change in `work/embedwalk/log.md`. Do not touch `window_of` or the window: it stays the clearance's 3-D superset.

**U2.** `vacuous` reads the rectangle clipped to the sheet (the `(x, y)` that `present_chart_in` already builds), not the raw `cell`.

## Pins

- The ×1.1 pose of `a_wedge_through_a_collar_holds_beside_the_seam_in_every_pose` is `Embedded`. Un-pin `assert_refuses_at_the_wall_beside_a_cap`.
- The wall's sheet reads v exactly [0, 1.1].
- A band cell wholly below the rim reads `Missed`.
- A sphere or cone face is unchanged (singular set).
- A contradiction from a line held on v refuses Structural.
- U2: a known-extent plane face whose cell overhangs the extent by a rounding, beside a line that covers only the face's part, reads Vacuous. Also a row where the clipped rectangle is vacuous and the raw cell is not.

## Open; report, do not decide

- `posed_boundary` sets `loops: None`, so poses keep today's behaviour. Say whether `posed_extent` should get the same per-axis reading, and file a row if so.

## Check

- `wedge_end_doors::a_plane_tangent_to_a_hole_answers_every_op` failed for designer A with both flags off. Check it on clean main. If it is red there, file it as its own row and do not fix it here.
- The topo lib fixtures build `Boundary` literally and need the new field.
- Run the tour walk, or say plainly that you did not.

Not in scope: optional U3 (one corner test shared by `extent_of` and `corner_or_map`; fold `PeriodicChartWindow`'s u into the hull). Do not build candidate 3.

Open the PR, do not merge it. Report via send_message to "@parent".
