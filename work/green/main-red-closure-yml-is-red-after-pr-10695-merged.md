---
id: main-red-closure-yml-is-red-after-pr-10695-merged
kind: issue
title: main red: closure.yml is red after PR 10695 merged
status: closed
opened: 2026-12-24
priority: P1
closed: 2026-12-25
---


`closure.yml` went red on PR 10695 after it merged (https://github.com/evgunter/cad/actions/runs/51644145508). That
run tests the dependent closure less the crates the PR seeds, outside
`gate ok`, so the gate was green when the PR merged.

A step other than the test run is red (build, wrapper check, doc-tests or classification); read the run.

Done when: each is green on main, or pinned on a row that owns it, and
the cause is traced to PR 10695 or to a merge beside it.

## Closed (2026-12-25): settled on main

Main did not compile `topo` for four minutes on 2026-12-24. CIW's PRs 10695 (`84346e659f8`), 10721 (`53268b575b0`) and 10722 (`475dc3d39dd`), merged between 10:30 and 10:31 PT, made `SectionError::Escalated` carry a `SectionMargin`, and `splitting/wall_runs.rs` still bound it in one arm with `CarryError::Escalated`'s `Indeterminate` (E0308). CIW's PR 10723 (`9d5bc579cf2`), merged at 10:33, reads each door's margin on its own, and main has built since. (GREEN, lane A.)
