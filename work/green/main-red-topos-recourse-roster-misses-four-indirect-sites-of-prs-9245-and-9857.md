---
id: main-red-topos-recourse-roster-misses-four-indirect-sites-of-prs-9245-and-9857
kind: issue
title: main is red (slow set): topo's recourse_roster does not list four indirect decide sites that PRs 9245 and 9857 brought
status: open
opened: 2026-12-23
priority: P2
cost: C
---

`recourse_roster::every_decided_name_has_its_door_and_every_site_is_read`
(topo) is red on a merge of main at 42d102825aa into PR 9817, which touches
none of the files it names:

```text
an indirect site not listed: injective/crossing_search_rows.rs: a_notched_plate_over_a_family_ends_at_its_verdict: plate
an indirect site not listed: pcurves/decision.rs: decide_plain_joint_from: chart
an indirect site not listed: pcurves/fitted_arm_rows.rs: a_fit_arriving_at_a_joint_is_charged_its_allowance: chart
an indirect site not listed: pcurves/fitted_arm_rows.rs: joint_gap_reads: chart
```

The first came with PR 9857 and the other three with PR 9245. Each wants its
line in `crates/topo/tests/recourse_roster.rs`, with the names it hands on.
The row is in the slow set, so neither PR ran it
(`a-src-change-that-moves-a-decide-site-skips-its-crates-recourse-roster`).
