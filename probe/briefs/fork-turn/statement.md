# A design question: what turned at a node, between two runs

You are a DESIGNER lane for the BOXFINISH program of `evgunter/cad` (a
B-rep CAD kernel in Rust). Read `docs/prompts/designer.md` in full
before anything else: it is binding, and it says what your report is.
You are a delegated lane, not an orchestrator
(`memories/orchestration-model.md` is not about you). You write no
code and open no PR. Everything below is the orchestrator's statement
of the problem, a hypothesis to check against the tree.

## The problem

The kernel replays a document and keeps, per node, a record of what
the node decided, in order. A decision has a role: a **choice** steers
what is built; a **check** is asked of what was built and steers
nothing. Between decisions a record also holds marks (which candidates
a reader handed on), and a node can fail part-way, leaving a record
that stops.

Three places in `crates/editor-core` are handed two runs' records of
one node and answer "what turned here":

- **The subdivision drive** (`src/drive.rs`: `difference`, `turn_at`,
  `Turn`, `FlipEvidence`). A leaf of a parameter box that does not
  decide as the witness did is refused, and the refusal names what
  turned. `docs/ERROR-DESIGN.md` E6, the no-flips clause, is the
  ratified text.
- **The resolver** (`src/resolve/vdiff.rs`: `diff_verdicts`,
  `first_turn`, `first_difference`, `path_in`, `FlipSet`,
  `NodeVerdictDelta`; `src/resolve/mod.rs`: `Diagnosis::PredicateFlip`,
  `UpstreamCause::PredicateFlip`, the lanes that run after it). When a
  name the user referred to is gone after an edit, it says why.
- **A test** that holds E6's sentence that a drive's witness and its
  replay on a zero-width box record alike
  (`tests/the_lanes_record_alike_at_the_nominal_interval.rs`), which
  finds a first difference its own way.

They do not agree. The row:
`work/boxfinish/two-engines-name-what-turned-at-a-node-and-disagree-on-a-turned-check.md`.
Cases where they are believed to part today (check each):

- every choice agrees and one check is answered with the other sign;
- a check turns, and later in the record a choice turns;
- the decisions agree and a mark differs;
- one record ends where the other goes on;
- the node failed in one run, after a decision that turned, or after
  none. Since PR 8455 a failed node keeps its record (`record_in`);
  `path_in` still returns none for it.

One more, which no reader can answer from what a record holds: one run
logs `[p+, p−, …]` and the other `[p−, …]` because a filter skipped a
same-named decision. A decision is (predicate, sign, role) with no
subject, so this reads as `p` answered `+` against `−` at one index
(the last paragraph of
`work/boxfinish/the-two-lanes-decision-logs-differ-at-one-point-with-the-build-the-same.md`).

## What needs deciding, and why now

What the tree should hold as the answer to "what turned at this node,
between these two runs", and what each of its readers should say in
each of the cases above. An implementer is making the three read one
engine and has stopped at this: the readers want different things
named in at least the second case, and it is not clear whether that is
two questions, one question answered wrongly somewhere, or a record
that does not hold what the question needs.

The decision is about the final state of the code and of what a user
or a caller is told (a refused leaf's evidence; the reason given for a
vanished name). It is not about which reading is cheaper to reach from
today's.

## Where to look

The files above; `docs/ERROR-DESIGN.md` E6 in full and E10 (what an
assertion reports); the resolver's design page
(`crates/editor-core/README.md` and the doc comments of `Diagnosis`
and of the lanes in `resolve/mod.rs`); `NodeRecord`, `Verdict` and
`VerdictVector` (`certifying_vector`); PR 8455's body for what a
refusal now carries. Check the provenance of any ratified sentence you
lean on or would change (`git log --all -S'<short phrase>' -- <file>`;
the checkout is shallow, so `git fetch --unshallow origin` first).

## The report

Per `docs/prompts/designer.md` §5: `## For Ev` and `## For the
orchestrator`, 150 lines at most in total, unsigned: do not name
yourself, your model or any lane. Send it as ONE message with the
`send_message` tool of the claude-code-remote MCP server
(`session_id: session_013QoYWYDafoXFXBkoDoWM5w`; load the tool with
ToolSearch if it is not listed). First, within ten minutes: one line
with your estimate of the time to the report. You will not see any
other designer's report until all are in; you may be sent them
afterwards and asked what moved you.
