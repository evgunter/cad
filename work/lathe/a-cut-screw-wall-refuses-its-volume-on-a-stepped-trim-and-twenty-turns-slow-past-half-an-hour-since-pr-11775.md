---
id: a-cut-screw-wall-refuses-its-volume-on-a-stepped-trim-and-twenty-turns-slow-past-half-an-hour-since-pr-11775
kind: issue
title: Since PR 11775 a cut screw wall's result refuses its volume on a stepped spline trim, and twenty cut turns at 1e-6 run past half an hour
status: closed
opened: 2026-12-30
priority: P1
cost: M
closed: 2027-01-02
---


## What

LATHE's PR 11775 (`282778be975`, "A Boolean's output stage makes a cut edge's image on a spline wall once") turned ten rows of `sweep::all` red in the 12-29 nightly. Each passes at its first parent `11119de2ea3` and fails at the merge (GREEN lane B, round 15, bisected locally over the 124 merges between the 12-28 and 12-29 nightlies). They read the same on main `0d25d9b5b3d`.

**Six refuse the cut's volume**, at the ε the nightly failed them at:

| row | ε |
|---|---|
| `screw_walls_cut_square::a_plane_cuts_a_wall_at_any_height` | least |
| `screw_walls_cut_square::a_tap_a_die_a_bar_and_a_join_keep_their_screw` | least |
| `screw_walls_turned_and_bored::a_cylinder_and_a_thread_agree_either_way_round` | 1e-6, default, least |
| `screw_walls_turned_and_bored::a_thread_is_turned_bored_and_joined_between_root_and_crest` | least |
| `screw_walls_turned_and_bored::threads_of_coarse_iso_sizes_are_cut` | default, least |
| `screw_walls_turned_and_bored::threads_of_fine_iso_sizes_are_cut` | 1e-6, default, least |

The Boolean's result fails its finish:

```text
ResultInvalid { findings: NotFinished { findings: [VolumeUncomputable { solid: SolidKey(1v1),
  source: Face { face: FaceKey(4v3), source: QuadratureUnsupported { what: "a NURBS-face side's
  pieces lie on different chart lines, with no collapsed side of its chart between them — a
  stepped trim is outside the rectangle lane (the cut-loft unit's)" } } }] } }
```

At the default and least ε the rows' helper prints it as "a solid's volume could not be computed to check that it is not inside-out: the kernel cannot yet measure a face of this kind". The PR completes a spline face's cut-edge images at the output stage, before the face is described. On these cut screw walls the completed face's trim now reaches the volume reader with its side's pieces on different chart lines. The PR's body names no change to what a cut builds or refuses.

**Four slow down.** `screw_walls_cut_square::twenty_turns_are_cut_at_any_angle_of_{first,second,third,last}_quarter`, at 1e-6, took 125 to 220 s in the 12-28 nightly and ran out of 1800 s in the 12-29 one. Run locally, the first quarter runs past 1500 s at the merge and on main, and passes in under that at the first parent. A timeout is held here, not pinned.

The six are pinned at main's reading on this row. No wrong body: each refuses.

## What would close it

The cut screw walls' results measure again (the stepped trim read, or the images completed so that the trim is not stepped), and the twenty turns run in their old time at 1e-6. Then the pins come off.

## Three settled since (GREEN lane B, round 15)

PERF's PR 12337 (`7edd71fb755`, "a foot on a cut line is read once") names three of the six as passing at the least ε with it: `a_plane_cuts_a_wall_at_any_height`, `a_tap_a_die_a_bar_and_a_join_keep_their_screw` and `a_thread_is_turned_bored_and_joined_between_root_and_crest`. A cell beside a foot is now proved empty where it was left unsettled. Their pins are off. The PR also says the four twenty-turn quarters run in about half their time on its box, still two to three times their 12-28 time. Run locally at 1e-6 on main as of 12-30 (GREEN's branch with main merged in), the first quarter still runs past half an hour, so the timeout stays held here. The other three rows stay pinned: `a_cylinder_and_a_thread_agree_either_way_round` and `threads_of_fine_iso_sizes_are_cut` at every ε, and `threads_of_coarse_iso_sizes_are_cut` at the default and least ε.

## Closed: what stepped the trim

NEWVERBS's PR 12445 (`5f803b0296`) mended it, as a slowdown. A cut piece of a
screw's wall lies in a surface slot of its own, and its edges still state their
row of the chart on the slot that it was copied from. PR 11775 completed the
piece's images before the describer had moved those statements. An image whose
edge states another slot is not read off the statement: each edge's ends were
searched for on the whole chart. So the pieces of one side came out at chart
values a rounding apart, where the statement gives them one. PR 12445 moves the
statements first (`move_screw_statements`, called by `describe_minted_edges` in
`crates/topo/src/boolean/ops.rs`).

With that call taken out of main `fa9f9d3302`,
`a_cylinder_and_a_thread_agree_either_way_round` refuses as it was pinned, at
1e-9, 1e-6 and 1.37e-12. With it, this row and the two of ISO sizes pass at all
three, and their pins are off.

The four quarters of the twenty turns take 142 to 218 s at 1e-6 (opt 1, beside
other runs). What they still cost over 2026-12-27 is FINETHREAD's
`a-square-cut-of-a-long-thread-costs-nearly-twice-what-it-did`.
