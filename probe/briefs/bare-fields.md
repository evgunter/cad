# The unit: a certificate field is empty at a dual by its type

You are the IMPLEMENTER of
`work/boxfinish/a-chart-rows-certificate-and-an-edges-locus-are-held-bare-at-a-dual.md`
(P1, letter M; review tier: a single FULL review, since the change is
a type that forces what five call sites do today by convention, and a
missed site is a certificate minted at a dual). Read the row whole: its
section "The final state both designers reached" is the specification
and "Measurement owed before the build" is your first step.

**Base.** Cut `boxfinish/bare-fields` from `origin/main` (it holds the
body-scalar map, PR 8523). Open a PR against main when the branch
builds; mark it ready when you want it gated.

Binding, by path: `docs/prompts/implementer-discipline.md` (in full),
`CLAUDE.md`, `docs/DESIGN.md` `[unrepresentable]`, `[one-way.places]`
and `[failure.taxonomy]` (no plain `assert!` in non-test code),
`docs/DUAL-DESIGN.md` DL3 and DL5. Foreground rule, both halves: never
arm waiters or background chains for your own builds or tests, and
launch any job that would outlive a 600 s foreground call
`setsid`-detached to a log, record its PID and poll it in the
foreground; never end a turn with a job running, and a hosted CI wait
is the same case. Your own `CARGO_TARGET_DIR` outside the checkout
(`/home/user/bare-fields-target`), `CARGO_INCREMENTAL=0`, scratch under
`/home/user/bare-fields-scratch/`, never the shared session scratchpad.
No Co-Authored-By trailer, no model names anywhere, no email
addresses. Push after every coherent commit.

## What the final state has to be

`EdgeCurve::certificate` is already `T::Carries<Certificate<T>>`, and
`Dual`'s `Carries` is `Uncertified`: empty at a dual, by type. Make the
same true of the other certificate-kind fields the row lists:

- `PcurveCache`: the row's `certificate` is `T::Carries<…>`, with its
  `support` inside the same carried value (the support is what the
  certificate is read against and is never held without it). After
  this, `PcurveCache::certify` and `certify_stated_image` cannot mint a
  row certificate at a dual: say whether that is by the field's type
  alone or needs their bound changed, and pin it with a compile-fail
  row.
- `EdgeCurve::locus` is `T::Carries<…>`.
- `EdgeCurve::turn` is a selection, not a bound (DL5.3): it stays,
  renamed off "Certified", unless no door at a dual reads it. Read
  every caller of `EdgeCurve::turn()` reached at a dual and say which.
- The copy-out's handling of these fields (PR 8523,
  `crates/topo/src/copy_out.rs` and the `MapScalar` derive) then drops
  nothing by choice: the dual's side is empty by type and the base
  earns its own. Remove what the type now makes unreachable.
- NOT this unit: the approximating surface's `OffsetCertificate` (PR
  9095, at Ev). Leave it exactly as it is.

**First, the measurement** (send it as a short message before the type
change lands, not as the report): over the dual corpus, how many rows
hold a certificate at a dual, and how many edges hold `Some(turn)` or
`Some(locus)` there. If any row holds a certificate at a dual today,
name the door that minted it: that is a live breach of DL3 and gets
its own line in the PR body.

**Coupled lane, live now.** `boxfinish/two-doors` retires the
closure-taking `map_scalar` doors and fixes what crosses between
scalars; it merges your branch when you land. Keep your diff to the
field types, their constructors and readers, and the copy-out arms; do
not re-spell a crossing.

## Tests that close the row

- Compile-fail pins: a row certificate, a row support and a locus
  cannot be constructed at a dual.
- Every existing row that reads these fields at `f64` and `Interval`
  green and unchanged in what it asserts; a pin that moves is stated
  with its cause.
- The copy-out rows of PR 8523 green.
- The sweep (implementer-discipline §5): every field in `geom`,
  `geom-brep` and `topo` whose type is, or holds, a certificate, each
  marked carried-by-type / geometry / selection / PR 9095's, with the
  pattern you swept with and what it could not match.

## The report

ONE message to the orchestrator (session
`session_013QoYWYDafoXFXBkoDoWM5w`, the `send_message` tool of the
claude-code-remote MCP server; load it with ToolSearch if it is not
listed), ≤120 lines: the PR and its head; the hosted run read at the
step level; the measurement; the class list; deviations and whether
each is better than the brief's letter or owes a row; rows filed and
where; what you could not check. Poll the hosted run in the foreground
until `gate ok` concludes; do not end a turn waiting on CI.
