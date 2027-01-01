---
id: main-red-two-new-nightly-rows-at-47484b3620
kind: issue
title: Two new reds in the 1-1 nightly at 47484b3620
status: open
opened: 2027-01-01
priority: P1
cost: M
---


The 2027-01-01 nightly (run 53094285099, main at 47484b3620) fails 100 tests (108 on 12-31), 2 of them not failing on 12-31. Each is greened per the charter; a fuzz seed (draft_beside's random draft) is held on its owner's row. Both CI alarms are green again.

| test | failed at ε |
|---|---|
| `sweep::all draft_beside::a_random_draft_beside_another_solid_is_the_draft_alone` | least  |
| `topo::all the_fin_crown_winds_as_a_solid::every_poked_crowns_crossing_faces_are_never_read_embedded` | default  |
