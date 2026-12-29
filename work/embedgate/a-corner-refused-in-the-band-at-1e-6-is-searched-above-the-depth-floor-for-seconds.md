---
id: a-corner-refused-in-the-band-at-1e-6-is-searched-above-the-depth-floor-for-seconds
kind: issue
title: At 1e-6 a corner refused in the band is searched for thousands of splits, none past the depth floor
status: open
opened: 2026-12-28
priority: P2
cost: M
---

## Finding

At 1e-6 a pair of faces that has to be refused for a distance within the band is cut thousands of times first, and none of those splits is past the depth floor. So neither the count of splits past the floor nor the order they are taken in (`a-refused-corner-costs-eight-times-more-past-the-depth-floor`) changes the cost.

- **`tongue_rows`' corner 9 ε over its neighbour** (`the_far_corner_a_band_short_is_refused_and_a_band_past_is_embedded`): 6,431 splits and 4.6 s at 1e-6, against 241 and 0.19 s at 1e-9. Its pair budget is 65,536, which is not reached.
- **On the gate, the 48 questions of `record_ties::a_corner_filled_in_the_faces_plane_is_shared_along_both_its_edges_and_only_there`**: 122,983 splits in all, 66 s with the splits past the floor and 71 s with none allowed, with the same answers. There the row's own cap of 4,096 pairs ends the long ones.

At 1e-6 the band is wide enough for cells to reach it well above the depth floor. Where the splits go was not traced.

## Next

Trace which pairs take the 6,431, and whether the refusal the walk ends with was known before them: the asks beside the shared edge may already hold it, and the walk then looks only for a crossing.
