#!/usr/bin/env python3
"""Face census: a strict two-sided join of BASE and AFTER.

Usage: compare.py BASE AFTER (each a census directory or a .jsonl.gz) [--list N] [--scale S]

Key = (test, body digest, delta, scale, face). A key read more than once
on one side with different values is a COLLISION and is listed whole,
never folded into the table. A key on one side only is ONE-SIDED and is
listed by test. Every other key is compared: equal / fewer / greater /
refused now / meshes now / refusal changed / both refuse alike.
"""
import collections
import glob
import gzip
import json
import sys



# Tests this unit renamed or ported, base name -> fix-pass name, so a face
# meets its own row across the rename (B4). Applied to every side's keys;
# a name that is not here joins as itself.
RENAMES = {
    "curved::tests::a_multiply_carried_iso_side_is_bitwise_straight_and_meshes_watertight":
        "swept_faces_split_and_placed::every_edge_split_then_placed_meshes_watertight_and_encloses_its_volume",
    "curved::tests::a_placed_band_wider_than_a_half_turn_meshes_its_own_volume":
        "swept_faces_split_and_placed::a_placed_band_wider_than_a_half_turn_meshes_its_own_volume",
    "curved::tests::a_split_band_wider_than_a_half_turn_meshes_its_own_volume":
        "swept_faces_split_and_placed::a_split_band_wider_than_a_half_turn_meshes_its_own_volume",
    "curved::tests::a_split_then_placed_swept_face_is_not_refused":
        "swept_faces_split_and_placed::a_split_then_placed_swept_face_is_not_refused",
    "curved::tests::no_fixture_refuses_through_the_public_entry_point":
        "swept_faces_split_and_placed::no_fixture_refuses_through_the_public_entry_point",
    "iso_rectangle_door::a_zero_width_slit_passes_the_door_and_trips_the_spatial_check_feature_sized":
        "iso_rectangle_door::a_zero_width_slit_passes_the_door_and_refuses_at_its_complement",
    "join::tests::a_side_from_a_cones_apex_splits_on_the_rectangle_lane":
        "join::tests::a_side_from_a_cones_apex_splits_on_the_chart_lane",
    "loops_with_no_rim::a_hemisphere_pair_is_refused_at_the_branch_door_not_by_the_walk":
        "loops_with_no_rim::a_hemisphere_pair_refuses_at_the_lifts_door",
    "loops_with_no_rim::a_rim_free_loop_on_a_chart_with_no_pole_refuses_single_column":
        "loops_with_no_rim::a_rim_free_loop_on_a_chart_with_no_pole_refuses_at_the_lifts_door",
    "loops_with_no_rim::a_rim_free_loop_that_turns_at_a_pole_along_its_own_edge_refuses_single_column":
        "loops_with_no_rim::a_rim_free_loop_that_turns_at_a_pole_along_its_own_edge_refuses_at_the_lifts_door",
    "meridian_free_face::a_rim_only_torus_face_refuses_at_the_shape_door_on_the_same_fact":
        "meridian_free_face::a_rim_only_torus_face_refuses_at_the_lifts_door_on_the_same_fact",
    "mesh11_arc_branch::the_apex_crossing_bowtie_refuses_at_the_shape_door":
        "mesh11_arc_branch::the_apex_crossing_bowtie_refuses_at_the_lifts_door",
    "mesh11_arc_branch::the_pole_crossing_half_cap_refuses_at_the_door":
        "mesh11_arc_branch::the_pole_crossing_half_cap_refuses_at_the_lifts_door",
    "r2_mesh7_probes::the_keyway_is_routed_before_the_spatial_check":
        "r2_mesh7_probes::the_keyway_meshes_on_the_chart_lane_and_its_complement_refuses",
    "route_rows::a_body_that_meshes_records_mains_k_stream":
        "route_rows::a_body_that_meshes_records_its_pinned_k_stream_and_bytes",
    "route_rows::a_door_in_band_refuses_with_its_cause":
        "route_rows::a_swapped_surface_refuses_at_the_lifts_door",
    "route_rows::a_split_side_is_not_read_before_the_doors_answer":
        "route_rows::a_swapped_surface_refuses_at_the_lifts_door",
    "route_rows::an_edge_off_its_surface_refuses_with_that_cause":
        "route_rows::a_swapped_surface_refuses_at_the_lifts_door",
    "route_rows::an_obliquely_placed_rectangle_meshes_on_the_rectangle_lane_to_mains_bytes":
        "route_rows::an_obliquely_placed_washer_meshes_to_its_pinned_bytes",
    "the_one_slit_band::a_filleted_holes_one_slit_band_meshes_with_its_slit_points_between_rows":
        "the_one_slit_band::a_filleted_holes_one_slit_band_meshes_with_its_slit_points_on_its_row",
}

def load(d):
    rows = collections.defaultdict(list)
    files = [d] if d.endswith(".gz") else sorted(glob.glob(d + "/*.jsonl"))
    for f in files:
        for line in gzip.open(f, "rt") if f.endswith(".gz") else open(f):
            line = line.strip()
            if not line.startswith("{"):
                continue
            r = json.loads(line)
            who = r["who"].split("::", 1)[-1] if r["who"].startswith(("all::", "mesh::", "sweep::")) else r["who"]
            k = (RENAMES.get(who, who), r["body"], r["delta"], r["scale"], r["face"])
            v = (r["surface"], r["lane"], r["tris"], r["err"], r["at_rest"])
            if v not in rows[k]:
                rows[k].append(v)
    return rows


def arg(name, default):
    return sys.argv[sys.argv.index(name) + 1] if name in sys.argv else default


base = load(sys.argv[1])
after = load(sys.argv[2])
nlist = int(arg("--list", "0"))
scale = arg("--scale", None)

coll_b = {k: v for k, v in base.items() if len(v) > 1}
coll_a = {k: v for k, v in after.items() if len(v) > 1}
only_b = sorted(set(base) - set(after))
only_a = sorted(set(after) - set(base))
print(f"keys: base {len(base)}, after {len(after)}; collisions base {len(coll_b)}, "
      f"after {len(coll_a)}; one-sided base {len(only_b)}, after {len(only_a)}")

tab = collections.defaultdict(collections.Counter)
diffs = collections.defaultdict(list)
for k in sorted(set(base) & set(after)):
    if k in coll_b or k in coll_a:
        continue
    if scale is not None and str(k[3]) != scale:
        continue
    (surf, lane, tris, err, _), (surf2, lane2, tris2, err2, rest2) = base[k][0], after[k][0]
    if surf == "Plane":
        continue
    cls = "rectangle" if lane == "Curved" else "chart"
    key = (cls, surf)
    t = tab[key]
    t["faces"] += 1
    if tris is not None and tris2 is not None:
        c = "equal" if tris == tris2 else ("greater" if tris2 > tris else "fewer")
    elif tris is not None:
        c = "refused_now"
    elif tris2 is not None:
        c = "meshes_now"
    else:
        c = "both_refuse_alike" if err == err2 else "refusal_changed"
    t[c] += 1
    if c != "equal" and c != "both_refuse_alike":
        diffs[(key, c)].append((k, lane, lane2, tris if tris is not None else err,
                                tris2 if tris2 is not None else f"{err2} at_rest {rest2}"))

cols = ["faces", "equal", "fewer", "greater", "refused_now", "meshes_now",
        "refusal_changed", "both_refuse_alike"]
print("| class | chart | " + " | ".join(cols) + " |")
for key in sorted(tab):
    print(f"| {key[0]} | {key[1]} | " + " | ".join(str(tab[key][c]) for c in cols) + " |")

if nlist:
    for (key, c), ds in sorted(diffs.items()):
        print(f"\n## {key} {c}: {len(ds)}")
        for d in ds[:nlist]:
            print("  ", d)


def by_test(keys):
    return collections.Counter(k[0] for k in keys)


print("\n## collisions (key read twice with different values), every one")
for side, coll in (("base", coll_b), ("after", coll_a)):
    for k, vs in sorted(coll.items()):
        print(f"  {side} {k}: {vs}")
print("\n## one-sided, by test")
for side, keys in (("base only", only_b), ("after only", only_a)):
    for who, n in sorted(by_test(keys).items()):
        print(f"  {side}: {who} ({n} keys)")
