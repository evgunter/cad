# EMBEDCHART torus-wedge: measure (lane `embedchart-torus-wedge`)

MEASUREMENT ONLY, never merges. Row:
`work/embedchart/a-torus-corner-of-two-wall-arcs-leaving-one-side-of-its-column-reads-no-run.md`.

## Tree and harness

- **Base**: `origin/main` `2eae29171`. Harness written here (the old
  census-door commits conflict on all three files): `TMP_GATE` asks the
  door of every solid at the two at-rest doors (`validate.rs`), prints
  every refusal (`clearance.rs`) with a note from `departure`: each
  face's surface and presentation (`Of`, `Local`, `Structural`), the
  sites stamped while presenting it, and the separator arms' stamps
  (`graph_of`).
- **Fix**: `embedchart/torus-wedge` merged in.
- **Profile**: dev, `CARGO_PROFILE_DEV_OPT_LEVEL=1`; tests run by the
  `sweep` `all` binary, `--exact --nocapture --test-threads=1`.

## The fat corner bar (`germ_plane_torus_spiric::the_fat_corner_bars_lens_is_the_true_body`)

265 asks, all `f64`, none `Crosses` before or after.

| | Embedded | Refused |
|---|---|---|
| main | 25 | 240 |
| fix | 185 | 80 |

Refusals by exit, main:

| n | site | torus side | other |
|---|---|---|---|
| 184 | budget d40 | `Structural`, `present_walls` wedge return | plane `Of` |
| 32 | budget d40 | `Structural` (vertex-alone two-wall corner) | plane `Of` |
| 12 | refuse d10 | torus × torus, both `Structural` | |
| 12 | refuse d0 | `Structural` (both-shared two walls) | plane `Local` |

Fix: the 184 become 160 `Embedded` and 24 `budget d40` with the torus
`Of` (the wedge run) against the plane `Of`, every piece pair unparted:
`graph_of` returns `None` at `graph_run`. The other 56 are unchanged
(per-ask verdict diff: only the 160 move). With the second-pass stamps:
the 32 are `reading_in`'s vertex-alone arm (`alone_run` false, two wall
images) then `beside_curve`'s unread corner; the 12 at d0 are its
both-shared arm (wall-image guard) then `beside_curve`.

## The body rows (`a_torus_wall_corner_waits_on_the_planes_side`)

- The lens: main `Departure` torus × plane in all ten runs (the wedge
  return); fix `Embedded` in all ten, about 2 s each.
- The pierced ring: `Departure` plane × torus in all ten, before and
  after; at the depth floor the torus side is `Local`.

## The tour walk

See the PR body.
