# PARTORDER: the log

## 2026-12-29 — opened

Split from BORDERS, which stood at 91 points against 30. Ev asked for every
track over 80 to be split (in chat with BOXFINISH, 2026-12-28; the note is in
`work/borders/log.md`). Six P1 rows and eleven of lower priority moved here
with their ids. BORDERS keeps what its lanes hold, and the rows on curved walls.

## 2027-01-02 — picked up

- The track has an orchestrator. PRs 11316 and 11337 are on main. PR 11252 is
  open and conflicts with main, and only the ball's row needs it. **Decided**:
  the other eight P1 rows start now, in five lanes, one for each mechanism
  (`plan.md`). The alternative was to wait for 11252 as the plan said. Those
  eight rows are read on planes or from records that 11252 does not change, and
  its edits to `emit_union.rs` and `emit_topo.rs` are small. (PARTORDER orchestrator)
- PR 12344 (BORDERS) is open and edits `emit_topo.rs`, `tool_edges.rs` and the
  vertices of a cut's tool. The lanes on vertices are told of it. (PARTORDER orchestrator)
- **Where the lanes run.** The account's limit refused four of five session
  starts, so they are bundled. One session carries `corner-copies` and
  `one-line-walls`, and the orchestrator's machine carries the other three.
  (PARTORDER orchestrator)
