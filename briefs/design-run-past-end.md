# EMBEDCHART — design problem: reading a chart row past its end at a corner

**You are a designer.** Read `docs/prompts/designer.md` in full first.
It binds you, including its report format (`## For Ev`, `## For the
orchestrator`, ≤150 lines). Then read:
- `CLAUDE.md`;
- `docs/DESIGN.md` (certification, intervals, the pcurve/chart model);
- `work/embedchart/program.md`;
- the row
  `work/embedchart/curved-presentation-reads-plane-and-cylinder-images-only.md`,
  whole body, including its "Decided" section;
- PR evgunter/cad 8050's body (`gh api repos/evgunter/cad/pulls/8050
  --jq .body`) and its diff at
  `6186177aa7bf5a084f20482ae1bad1b3b9e36e19`. The question arises
  there, so read the tree at that head.

## What needs deciding

The injectivity certificate (`crates/topo/src/injective.rs`) presents
a curved face at a corner of its boundary. A curved edge meets another
edge at a vertex. To present the cell around the vertex,
`present_curved` reads the curve **through** the vertex, running it on
past its end (`through_of`'s extension), so that the presented region
can hold the vertex. A curve with a closed form (harmonic, spiric,
focal) is defined past its end. A projected or NURBS chart row (a
`Pcurve` whose `extends_past_span` is false) is not. PR 8050 refuses
such a run, reading the cell `Structural`. That is what still refuses
both cone cavities: a cone face's corner where a projected spline row
(the cone's hyperbola) meets a rim. The record is
`measure/embedchart-chart-image/after/wedge-past.txt` on
`origin/embedchart/chart-image-measure`.

Decide **whether and how a corner may be read where the curve's row
ends at the vertex and has no definition beyond it**. The answer must
leave every corner shape either read, with a soundness argument, or
refused for a stated reason. Say what it costs and what it certifies.

## Why it is not obvious

- **The ratified record is silent here.** The design decided on the
  carrier row reads a closed edge's join, and the next arc of one
  curve across the lift's joints. It says nothing of a continuation
  into nowhere.
- **The certificate's arguments need more than the curve inside the
  cell.** `present_corner`'s "one run through the vertex", the graph
  separator and `leaves_line` each read some extent of the curve
  beyond the vertex. Find out exactly what each needs, and whether a
  formal extension (any curve agreeing with the row up to the vertex)
  can supply it soundly, given that the face's boundary ends there.
- **Readings already exist that do not run the curve on.** A run
  along the other edge only, or a reading by the other edge's line,
  are examples. Whether they cover these corners is part of the
  question.
- **The trace's probe extended the spline's end span polynomial past
  its domain.** That is one data point, not a proposal.

Where to look:
- `injective.rs`: `present_curved`, `through_of`, `present_corner`,
  `graph_of`, `leaves_line`, `ChartCurve`, `Form::Row`;
- `crates/geom-brep/src/pcurve_cache/` (`rate.rs`,
  `extends_past_span`);
- `measure/embedchart-trace-curved-presentation.md` on
  `origin/embedchart/trace-curved-presentation`.

## Mechanics

You run alone in a cloud session. Read, grep, and if it helps, build
and run probes on a throwaway branch `embedchart/design-rpe-<your
letter>` (your dispatch gives the letter), based on
`6186177aa7bf5a084f20482ae1bad1b3b9e36e19`. Use the dev profile at
opt-level 1 for the `all` test crates; release builds run out of
memory here.

Never end your turn with a build of yours running. Commits carry no
Co-Authored-By trailer, and your report does not name your model. Do
not open a PR or comment on GitHub. Your final message is your report.
