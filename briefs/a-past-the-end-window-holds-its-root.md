# Unit brief: a refused end's window holds the root it refuses

**Branch.** Work on `scalar/a-past-the-end-window-holds-its-root`.
- Branch from `origin/scalar/the-composite-states-its-enclosure` at `4f4c808c51a`. That is PR 9147: open, its review is done and it merges soon. Fetch it first, and name the sha you branch from in the PR body.
- Open the PR against 9147's branch. Once 9147 lands, merge `origin/main` in and retarget the PR to `main`. Merge, never rebase.

**Row.** `work/scalar/a-past-the-end-window-is-a-point-that-misses-the-root-inside-the-span.md`, filed on 9147's branch (P1, M).
- Read it in full: it names the site and every reader.
- This unit carries the row. The orchestrator closes it at state-sync, so leave its header alone.

**Discipline.** Read `docs/prompts/implementer-discipline.md` in full; it binds you.
- Never arm waiters or background chains for your own builds or tests.
- Launch any job that outlives a 600 s call `setsid`-detached, then poll it in the foreground.
- Use a private `CARGO_TARGET_DIR` outside the checkout, for example `/home/user/ptw-target`.
- Use a private scratch directory.
- Never kill processes by pattern.

## The defect

`geom_brep::curve_face::composite::walk::past_the_end` answers a refused end as `Meeting::Stretch((end, end), fault)`: a window of one point at the span end.
- Faults: `Escalated`, where the end's `ROOT_ON` or its reach (`spline_composite_end_stretch`) reads in the band's gap; `Unsettled::Tangency` otherwise.
- Review r1 measured three `ulp-start torus` fixtures at ε 2e-13 (a span starting one ulp from a torus crossing) where the exact root stands 2.4 bands inside the span. The window does not hold it.
- `topo` reads refusal windows:
  - `splitting/classify.rs` `window_at_an_end` reads a window whose ends and centre all place at one end as that end's meeting, and drops the refusal;
  - `boolean/face_reading.rs` `window_off_face` drops a window the face does not hold;
  - `boolean/reduce.rs` (about line 6430) reads the window's ends against the span's;
  - `region.rs` (about line 417) reads its centre against the leg.
- So a point window can hide a root silently.

## The contract (build this)

1. **Every refusal window the composite walk reports holds every root of the run it refuses.** For `past_the_end`:
   - the window runs from the end to where the residual is decided on the far side of the band; or, where only a reach is known, it is the end's bracket reach about the end;
   - it is never `(end, end)`.
   - Measure the residual against the exact oracle; do not argue it.
2. **The readers stay right with the wider window.** For each of the four readers, say what it now reads on R1's fixtures and on a row of your own:
   - a root inside the span is read or refused typed, never dropped;
   - a true end meeting is still the end's.
   - Above all, check that `window_at_an_end` still reads a window that genuinely sits at the end as the end's meeting, and no longer swallows one that reaches inside the span.
3. **Sweep the class: a refusal's window narrower than what it refuses.**
   - List every `Meeting::Stretch(window, fault)` and `Unsettled`/`Escalated` window the composite walk builds (`walk.rs`, `cross.rs`, `roots.rs` and their callers), with a one-line disposition each: holds its run, fixed, or why it cannot miss.
   - Say what your pattern could not match, then look there (discipline §5).

## Rows

- R1's `ulp-start torus` fixtures at ε 2e-13. Take them from `scalar/review-composite-r1` @ `4ad67eee61`; grep `ulp`. Assert with an exact oracle that the refusal's window holds the exact root.
- A `topo`-level row through `edge_roots` / `classify`: the crossing 2.4 bands inside is read or refused typed, never dropped.
- A mutant that restores the point window must red both rows. Use an `option_env!("..._MUTANT")` switch, as `walk.rs`'s neighbours do.
- Run the composite's rows at ε 1e-9, 1e-12 and 2e-13, and the topo booleans that read composite windows. Report any refusal that moved, with the exact oracle's verdict on each.

## Report

- Open the PR, not as a draft, with its body in the repo's usual shape: what changed, the sweep's hit list, refusals that moved, rows and mutants, filed rows, deviations.
- Report by `send_message` to `@parent`, as text, leading with the head and the hosted CI result per job. Name a GREEN row for every red that is main's.
- File what you find outside the fence (discipline §6).
- The review tier is a single full review on Fable. Do not ask for one; the orchestrator dispatches it.
