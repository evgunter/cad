---
id: the-departure-ends-on-one-separators-unread-turn-before-reading-the-rest
kind: issue
title: the departure refuses on one carrier's unread turn, and planes_through reads one face's named edge, before the other separators are read
status: open
opened: 2026-12-06
priority: P3
cost: M
---


## Finding

Filed by `embedchart/plane-torus-turned` (PR 8636) from its §5 sweep. That
PR fixed one instance of a shape: a separator chosen ahead of the others,
whose failure to read the pair apart ended the departure while another
separator on offer was never read (`over_first` in `graph_of`). Two
siblings of the shape remain, **neither with a witness**: both are
hypotheses to trace, not known reds.

- **The carrier arm's unread turn** (`crates/topo/src/injective.rs:13978`,
  `first_order`). Each face's carrier is tried in turn; once one signs
  every piece of the other face, `held_to_turns` reading
  `Held::Unread` returns `Uncertified Departure` at once. The other face's
  carrier, the planes through the shared cell and the graph below are
  not read for that pair. A `Contradicted` turn is a finding and rightly
  final; an unread one only says this carrier certifies nothing.
- **`planes_through`'s named edge** (`injective.rs:15236`, and `about`
  at `:15265`). Where both presentations are sides through the shared
  vertex (`Zero::Through`), only the first face's named edge is read
  (`named_edge(px, …).or_else(|| named_edge(py, …))`). If the two name
  different edges, the plane of the second is never offered.

Swept also, and not this shape: `tied_apart`'s tie at `:1706` (found by
its edges, a structural match, not a heuristic choice); the carrier arm's
loop (`continue`s past a carrier that does not sign); `planes_through`'s
list and the graphs (read with `.any`).

**Telling them apart needs a trace.** An unread turn at `:13978` and a
graph that does not part the pair both end in the same
`Uncertified { arm: Departure }`, naming the same shared cell, so a
refusal at the door does not say which one it was (review A on PR 8636).
A witness for the first sibling is found only by tracing its refusing
cell to the site.

**Done when** each is traced on a witness or argued to have none: a
body whose pair refuses at that site while the separator left unread
would part it.
