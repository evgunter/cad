# The unit: a record crosses between scalars by one of two doors, and no certificate crosses

You are the IMPLEMENTER of
`work/boxfinish/a-scalar-crossing-has-three-spellings-and-method-syntax-picks-the-one-that-carries.md`
(P1, letter H; review tier DUAL, a concurrent pair: it retires a door
every geometry family has and decides what may cross between number
types for everything built after it). Read the row whole; its section
"The answer" is the agreed final state (two designers, four rounds;
not a question to re-open). The designers' reports are on
`boxfinish/briefs` under `probe/briefs/fork-crossing/` (`A-3.md`,
`B-3.md`, then `A-5.md`, `B-5.md`), and the last agreed state, with
both designers' sections, is the body of PR 9095. That PR's ONE
decision (where an approximating surface's certificate lives) is at Ev
and is NOT this unit; everything under its heading "Not for decision"
is.

**Base.** Cut `boxfinish/two-doors` from `origin/main` (it holds the
body-scalar map, PR 8523). Open a PR against main when the branch
builds; mark it ready when you want it gated.

Binding, by path: `docs/prompts/implementer-discipline.md` (in full),
`CLAUDE.md`, `docs/DESIGN.md` `[unrepresentable]`, `[one-way]`,
`[one-way.places]` and `[failure.taxonomy]` (no plain `assert!` in
non-test code), `docs/DUAL-DESIGN.md` DL1 to DL6, and
`docs/prompts/designer.md` §3 ("a signature is a claim": one sentence
per type a signature admits; a type with no sentence is excluded by
the bound). Foreground rule, both halves: never arm waiters or
background chains for your own builds or tests, and launch any job
that would outlive a 600 s foreground call `setsid`-detached to a log,
record its PID and poll it in the foreground; never end a turn with a
job running, and a hosted CI wait is the same case. Your own
`CARGO_TARGET_DIR` outside the checkout (`/home/user/two-doors-target`),
`CARGO_INCREMENTAL=0`, scratch under `/home/user/two-doors-scratch/`,
never the shared session scratchpad. No Co-Authored-By trailer, no
model names anywhere, no email addresses. Push after every coherent
commit.

## What the final state has to be

Today three spellings move a record between scalars: the inherent
`X::map_scalar(lift)` on each geometry family (a closure-shaped door:
the caller passes the map), `geom_core::value_view::OverScalar::map`
behind `Real::view` and each family's `value_view()`, and
`geom_core::scalar_map::MapScalar::crossed_to`, the copy-out's map.
After this unit:

- **Two operations, one door each, the map fixed by the door's type
  and never passed in.**
  - The **projection** `T → T::Value` (a dual to its base): what every
    stored record derives (`MapScalar`). The derive loses its lift
    parameter.
  - The **inclusion** of stored `f64` geometry at `Interval`: geometry
    only, over a sealed list of targets.
- **No certificate crosses a scalar.** A certificate is earned at its
  target. The same-scalar carries (a move by an isometry, a remap of
  ids) are not crossings: each is named for what it is and stays at
  one scalar by its signature.
- **The closure-taking `map_scalar` doors are gone**, on every family.
  `OverScalar` / `value_view` become the projection's spelling or
  retire: one spelling of the projection in the tree.
- **No door embeds `f64` geometry into a dual** (DL5.2). The two
  import sites are at concrete `Interval`. `sweep::skin::minted` and
  `rigid_motion::squared_as_stated` are debts of
  `work/boxfinish/f64-data-left-lifted-when-the-built-at-t-unit-closed.md`:
  do not give them a door; say on that row what they call after this
  unit.
- **Owed with it** (the row's last section): remove
  `impl<X: HoldsNoScalar> HoldsNoScalar for &X` and re-make the
  compile-fail pin with a fixture that needs no impl outside tests;
  `RigidMotion::map_scalar` goes with the closure doors, which closes
  `work/boxfinish/rigid-motion-map-scalar-carries-a-mirror-as-a-rigid-motion.md`
  and lets the gather's handedness guard go (say what the guard's rows
  become).
- **The storing door's proof types** (PR pending from
  `boxfinish/storing-door`, which lands with private dual-to-base
  views): once the map is fixed by the door's type they derive the
  projection and the hand-written views go. If that PR is not on main
  when you reach this, leave the views and say so on its row.

**Not this unit, and do not pre-empt it:** where an approximating
surface's certificate lives (PR 9095). Until Ev answers, the
projection drops it as the map does today (`SurfaceImage::Approx`),
and the inherent `Surface::map_scalar` that carried it goes with the
other closure doors. Where a same-scalar carry needs the certificate
kept (a move), keep it by the carry's own name, not by a crossing.
Shape nothing so that only one answer to PR 9095 fits.

**Coupled lanes, live now.** `boxfinish/bare-fields`
(`a-chart-rows-certificate-and-an-edges-locus-are-held-bare-at-a-dual`)
makes a row's certificate, its support and an edge's locus
`T::Carries<…>`, which forces what your projection does to them: it
lands first; merge it when I send its head. `boxfinish/storing-door`
and `boxfinish/piece-sort` call the copy-out. Say in your PR body what
each would have to change.

## An opening note first (under 40 lines), then carry on

1. **The census.** Every call of a closure-taking `map_scalar`, of
   `OverScalar::map` / `value_view()` and of `crossed_to`, in `crates/`,
   `demos/`, `tools/` and `benches/` (the roots outside the workspace
   included: `scripts/doc-gate.sh --print-roots`), classed as:
   projection; inclusion at `Interval`; a same-scalar carry (name it);
   test-only; a debt (name its row); other. Counts per class and the
   members of every class but the first two. Say what pattern you
   swept with and what it could not match (a method reached through a
   trait object, a macro, a generic `T::map_scalar`), and check that
   gap.
2. **The two signatures**, with one sentence per scalar pair each
   admits, and how a pair with no sentence fails to compile.
3. **What "other" holds.** Anything that is neither door nor a named
   carry is a finding: send it before deciding it.
4. **Your cut**: the commits in order, and which one retires the
   closure doors (the tree must build at every commit you push).

I answer the note; do not wait for the answer to build what the note
does not put in question.

## Tests that close the row

- A compile-fail pin per excluded pair: a certificate type has no
  projection and no inclusion; `f64` geometry has no door into a dual;
  a record cannot be crossed by a caller's closure.
- The copy-out's existing rows (PR 8523's) green and unchanged in what
  they assert; a pin that moves is stated with its cause, never
  restored.
- A row per same-scalar carry you name, showing it keeps what a
  crossing drops (and cannot change scalar).
- Differential on the dual corpus and the tour: no stored number and no
  verdict moves. If one does, that is a finding to report with its
  cause.
- The grep receipts: no `fn map_scalar` taking a lift or a closure
  outside the derive; one spelling of the projection.

## The report

ONE message to the orchestrator (session
`session_013QoYWYDafoXFXBkoDoWM5w`, the `send_message` tool of the
claude-code-remote MCP server; load it with ToolSearch if it is not
listed), ≤150 lines: the PR and its head; the hosted run read at the
step level; the census as landed; every deviation from this brief and
whether it is better than the brief's letter or owes a row; the sweep
and its blind spot; rows filed and where; what you could not check.
Poll the hosted run in the foreground until `gate ok` concludes; do
not end a turn waiting on CI.
