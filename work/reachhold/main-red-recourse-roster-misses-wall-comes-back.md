---
id: main-red-recourse-roster-misses-wall-comes-back
kind: issue
title: Main red (slow set): topo's recourse roster finds census.rs's wall_comes_back decides a forwarded name and is not listed (since PR 10042)
status: open
opened: 2026-12-23
priority: P1
cost: E
---

`topo::all recourse_roster::every_decided_name_has_its_door_and_every_site_is_read`
is red on a tree that merges main at PR 10042 (`9d9e85326b`):

```
an indirect site not listed: census.rs: wall_comes_back: name
```

It is the only violation the test prints. `census::wall_comes_back`
(`crates/topo/src/census.rs`), which that PR added, decides under a name
it is handed, and `INDIRECT` in `crates/topo/tests/recourse_roster.rs`
does not list it. The row is in the slow set, so PR 10042's gate did not
run it.

Found by NEWVERBS's `draft-kernel` lane, whose tree does not change
`census.rs`. Read on that merged tree, and not on a clean checkout of
main.

## Done when

The site is listed with what carries its name, and the names it is handed
are read where they are written.
