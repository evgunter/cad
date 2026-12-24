# oneround: a nappe's part beside its apex is read at bounds that are true of it

Items: `work/oneround/a-nappe-parts-bound-beside-its-apex-is-its-form-over-its-least-lever.md` and `work/oneround/a-face-limb-two-reading-clears-a-carrier-on-the-other-nappe.md`, both moved here from `work/pcert/` and closed.

An edge on a cone's face is held to one half of the double cone, its nappe. Beside the apex, limb 2's reading of the distance from that nappe was wrong both ways.

- **Refused, and should not have been.** The slant of a dimple 5 m across, revolved by a quarter turn, ends on its cone's apex. With its direction one unit in the last place shorter than today's rotation rounds it, it still lies on the cone to about 1e-16 m, and was refused as 23.3 m off. So whether main built such a body turned on a last bit.
- **Certified, and should not have been.** A ruling run 1 mm past the apex, onto the other nappe, passed the edge's own door at ε 1e-9. In a body (a cone notched along that ruling), tier 3 then refused the result by another check, so that body did not finish.

## What changes

`Meters::certified` (`crates/geom-brep/src/pcurve_cache/projected.rs`) reads a part of a nappe at the least of three bounds, each true of the part:

1. **The form over its lever**, read only where the foot on the nappe's line is not behind the apex. Beside the other nappe of a narrow cone it was under the distance, by up to a factor `sin 2α`.
2. **`√|f|` and twice the part's depth behind the apex's plane.** Mirroring a point across that plane keeps `|f|` and moves the point by twice its depth. `√|f|` alone, the old fallback, is the distance from both nappes.
3. **The reach from the apex**, a point of the nappe.

The double cone's reading, the other charts and check 4 are unchanged.

**What newly refuses:** an edge with a part more than ε from its face's nappe, on the other one.

## Rows

- The ruling into the apex, with its exact bits, certifies.
- The first item's two rulings, 1e-7 m and 5.9e-9 m off a narrow cone, are told as 3.2e-6 m and 7.7e-7 m. They were told as 43.8 m and 29.3 m.
- A ruling run past its apex reads its distance from its own nappe.
- A body's edge past the apex builds at 0.5 ε and 0.9 ε, and is refused from 1.1 ε on.
- A random search over boxes beside the apex finds no reading under the true distance. The existing search now takes the windows that cross the apex, which it left out.

Restated:

- `an_edge_ends_at_an_apex_only_within_eps_of_it`: past the apex the cone's limb 2 now refuses before the tube does.
- `the_double_cones_reading_beats_the_nappes_…`: its patch now stands behind the apex. Ahead of it the two readings agree.
- `a_nappes_reading_is_not_undercut_by_the_double_cones` asks for the true distance, not the distance from the nappe's line.

## Mutants

| Planted | Red |
|---|---|
| the lever's bound dropped | 21 rows of geom-brep |
| the lever's bound without its foot check | two rows of `limb_bound_rows` |
| `√\|f\|` without the depth, or with it once | `limb_bound_rows`, up to four rows |
| `√\|f\|` dropped | the rulings' told distance, and the edge ending at an apex |
| the apex reach dropped | the edge ending at an apex (0.9 ε past it) |
| the lever's bound alone wherever it reads | four rows of `limb_bound_rows`, the ruling into the apex among them |
| the mirror nappe's heights not turned over | the random search, and two rows of `analytic_net_rows` |

## Checked

On this branch's head, over main `3ce826a0c5`:

- Fast sets of geom-brep, topo and sweep at the default ε: 12,642 of 12,642.
- geom-brep's fast set at ε 1e-6: 3,587 of 3,587. At 1e-12: 3,586 of 3,587; `contact::tests::a_cover_records_the_piece_closest_to_the_band` is red.
- The slit-tip rows of topo at 1e-6 and 1e-12: 6 of 6 each.
- The slow rows of the three crates that name an apex, a ruling, a nappe, `limb_bound` or a dimple: 150 of 156. The six red are `a_cap_moved_off_a_frustum_wedge_apex_plans_its_wall_edge`, `an_hourglass_touches_at_the_apex_alone`, `the_body_two_tipped_cones_share_is_refused_within_a_few_splits` and `a_plane_through_a_{30,45,60}_degree_cones_apex_cuts_its_closed_forms`.
- All seven red rows are red on main `3ce826a0c5` too, with the same messages.
- The dimple lune through revolve, 1,084 of them (four sizes, 271 angles each), with every cone ruling's direction made one unit in the last place shorter: none refused here. With main's certificate in the same tree, three are, told 23.3 m, 11.7 m and 0.42 m.
- Clippy over the workspace with all features, the gates and the doc gate: clean.

The mutants were run on `4f545fa911`; the crate they alter has not changed since.
