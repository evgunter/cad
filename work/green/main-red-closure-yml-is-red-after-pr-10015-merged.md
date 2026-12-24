---
id: main-red-closure-yml-is-red-after-pr-10015-merged
kind: issue
title: main red: closure.yml is red after PR 10015 merged
status: closed
opened: 2026-12-24
priority: P1
closed: 2026-12-24
---


`closure.yml` went red on PR 10015 after it merged (https://github.com/evgunter/cad/actions/runs/51494755086). That
run tests the dependent closure less the crates the PR seeds, outside
`gate ok`, so the gate was green when the PR merged.

A step other than the test run is red (build, wrapper check, doc-tests or classification); read the run.

Done when: each is green on main, or pinned on a row that owns it, and
the cause is traced to PR 10015 or to a merge beside it.

## Closed (2026-12-24)

The red step is the build: `geom-brep` stopped compiling at
`crates/geom-brep/src/ssi/enclose.rs:2410` (`cell` not in scope), which
broke main beside PR 10015 rather than because of it. PR 10330
(`coincide/main-builds-again`, commit `31aa5bcce2`) made `jet_carried` and
the jet read inside a cell share one reader, and main builds again. A PR
gate on main after it (PR 10312 at `6520317f88`) built and ran green.
