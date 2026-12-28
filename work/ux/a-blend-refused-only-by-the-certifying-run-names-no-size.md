---
id: a-blend-refused-only-by-the-certifying-run-names-no-size
kind: issue
title: A blend that only the certifying run refuses names no size that builds
status: open
opened: 2026-12-25
priority: P3
---


A blend that is too big for its face says a size that builds in its place,
where the run that refused it searched for one (`EvalOptions::remedies`). The
picture's run does. The certify door's does not: `clearances_at_nominal`
(`crates/pncad/src/analysis.rs`) takes its options from `Stop::options`
(`crates/editor-core/src/eval/mod.rs`), which asks for no search.

**Where a person meets it.** Where the picture's run refuses the blend, its row
has the size, and a clearance over it points there. So what is left is a blend
that builds at `f64`, under a clearance, and that the certifying scalar refuses.
The clearance's row then shows the door's sentence (`Cleared::sentence`,
`crates/viewer/src/nodes.rs`): the blend is too big for its face, though it is
drawn, with no size and nothing that says why there is none. A Rust caller of
the door reads the same sentence. The Python bindings have no such door.

This was read off the code. No document that does it was built.

**What a search would cost there.** It builds up to 24 edges of blends
(`sweep::blend::build::MOST_EDGES`). At `f64` in release the worst of 719
refusals took 416 ms (`a-blend-refusals-search-can-cost-fifty-builds`); at the
certifying scalar it was not measured. A job starts from the one before it, but
a node that failed is evaluated again at every job
(`an_unread_edit_costs_a_failed_cone_its_failed_node`,
`crates/viewer/tests/certify_reads_review.rs`), so the search would be paid at
every edit.

**What a repair has to do**: search once per failed node and not once per job.
Or say in the clearance's row that the blend is drawn and only its
certification was refused, which needs no search.

## Read 2026-12-26 (nothing run)

Can the clearance's row tell today that the blend is drawn and only its
certification was refused? Not from what it is given. In
`clearances_at_nominal` (`crates/pncad/src/analysis.rs`) a requirement that
does not evaluate becomes `ClearanceOutcome::Unanswered { sentence }`: the
node error's words (`kind_spoken`) and nothing of which node failed. `Cleared::sentence`
(`crates/viewer/src/nodes.rs`) clones those words.
So the second repair needs `Unanswered` to carry the failed node. The viewer
could then ask whether that node has a value in the landed `f64` run, and say
so in the row. That is one field and one lookup, with no search. The first
repair still needs a place to keep a search's answer between jobs.
