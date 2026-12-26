---
id: a-family-of-clearances-is-given-no-rebuild
kind: issue
title: A family of clearances is given no f64 rebuild, so its members refuse where one clearance answers
status: open
opened: 2026-12-25
priority: P2
---

Found while answering the review of PR 10917 (2026-12-25), and so on main too.

A clearance's near pairs are verified on an `f64` rebuild that the run builds
beside itself, and that is handed to an operation as `LaneEnv::witness`
(`crates/editor-core/src/eval/mod.rs`). The members of a family are run under a
`LaneEnv` whose `witness` is `None` (`crates/editor-core/src/eval/members.rs`,
the loop over the members). So each member that needs the rebuild refuses:
`WitnessUnverified { what: "no f64 rebuild stands beside this evaluation" }`.

**Scene.** At `Interval`, over a box: the two blocks of `facing(&[])`
(`crates/editor-core/tests/m10_6_clearance_assertion_interval.rs`) under one
clearance for each `k` of an index of 2, `at least 0.5 + k/100`, with the walls
as its seats. Both members refuse so. That one clearance of the same bound
answers there is read off the code, and not run.

**Repair shape.** Hand the members the run's witness. It must read a side that
is a member's own body. Then a member is held to the rebuild that it
read, as one clearance is.

## Read 2026-12-26 (nothing run)

Still so: the loop in `eval/members.rs` sets `witness: None`, and
`wire_clearance` (`eval/wire.rs`) turns that into the refusal above.

The run's witness is a `Witnessing { results, param }`, built once in
`eval/mod.rs` from the midpoint evaluation, or else the nominal one
(`Results::of(settled_of(ev))`). `op_env.lane.witness` is in scope at the
loop, where `op_env.lane.nominal` and `pass_two` are already read, so
passing it on is no new plumbing. What is missing is the member:
`Witnessing::bodies` is asked with the two seats' node and body index
only, and `wire_clearance` hands it no index values. So a seat that is a
member's own body likely needs those values passed too, or a witness
narrowed per member as the loop does with `overlay.at(&bound)`.

`Witnessing::bodies` already reads a node that is a family, as the body
at `index` among all the bodies the family's read gathers. A member's own
seat, read under the overlay, likely carries an index within that member
instead, so handing over the run's witness unchanged could read another
member's body. That mapping is the part to check first.
