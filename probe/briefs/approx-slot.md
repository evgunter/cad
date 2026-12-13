# The unit: an approximating face's certificate sits on its slot

You are the IMPLEMENTER of
`work/boxfinish/an-approximating-faces-certificate-sits-on-its-slot-and-is-read-by-its-support.md`.
- Band and letter: P1, letter H.
- Review tier: a single FULL review on Opus 5.5. The design is settled, by two designers and Ev in `[ev]` PR 9095. The risk is correctness: a certificate read where the support moved is a forged one.

Read the row whole.
- "The final state" is the specification.
- "Notes for the build" names the doors that are known so far.
- Read DESIGN `[surfaces]` and O2 and O5 (`crates/geom-brep/README.md`) as they stand on main (PR 9095 and PR 7182).
- Read the edge-and-locus precedent: `work/sect/a-certificate-is-read-by-its-support` is closed; its build was PR 7193. Use `git show` and the PR body.

**Base.** Cut `boxfinish/approx-slot` from `origin/main`.
- Open a PR against main when the branch builds.
- Mark it ready when you want it gated.

**Binding, by path:**
- `docs/prompts/implementer-discipline.md`, in full.
- `CLAUDE.md`.
- `docs/DESIGN.md` `[unrepresentable]`, `[one-way.places]` and `[failure.taxonomy]`: no plain `assert!` in non-test code.
- `docs/DUAL-DESIGN.md` DL3.

**The foreground rule, both halves:**
- Never arm waiters or background chains for your own builds or tests.
- Launch any job that would outlive a 600 s foreground call `setsid`-detached to a log. Record its PID and poll it in the foreground.
- Never end a turn with a job running. A hosted CI wait is the same case.

**Your working space:**
- Your own `CARGO_TARGET_DIR`, outside the checkout: `/home/user/approx-slot-target`.
- `CARGO_INCREMENTAL=0`.
- Scratch under `/home/user/approx-slot-scratch/`, never the shared session scratchpad.

**Commits:** no Co-Authored-By trailer, no model names anywhere, no email addresses. Push after every coherent commit.

## What the final state has to be

As the row states it:
- `Surface` is geometry in every variant.
- The certificate sits on the face's surface slot (`topo/src/geometry.rs`) as `T::Carries<…>`, so it is empty at a dual by type.
- The slot's cases are private. It has three constructors:
  - one certifies: a spec and a certifier in;
  - one carries a slot under an isometry;
  - one takes a plain surface and refuses the approximating kind.

The finish (`topo::validate`'s approximating-face arm) reads the certificate as O5 says.
- Where the face's support is bit-identical, it reads the slot's certificate.
- Where a door replaced the surface, it derives the certificate.
- A gather reads each member's certificate.
- The comment that states the retired rule ("recomputed … on EVERY call") goes.

These go:
- `SurfaceImage`;
- `ApproxSurface::map_scalar`;
- `OffsetCertificate::rounds` and `carrying_rounds`;
- `topo::transform::map_approx`'s constant certifier, which becomes the carry constructor.

`copy_out`'s `approx_earned` stays: it is the base's earning.

## First: the door census

Send it as one short message before the slot type lands, not as the report.

List every door that puts a `Surface` on a face slot, or copies one from an operand's slot into a new body:
- `topo::replace_face`'s offset mint, `copy_out`, and `transform::map_approx`;
- and the ones neither designer traced: the Boolean's face moves, the `⊔` graft, the Euler face inserts.

For each door, give:
- which constructor it becomes: certify, carry, or plain;
- whether its support is bit-identical to the operand's, which decides whether the finish may read the carried certificate.

If a door fits none of the three constructors, stop on it and say why. That is the stop case.

## Coupled lanes, live now

Read their diffs for the files you touch.
- **`boxfinish/two-doors`** (PR 9104, held for review until about 12-19). It already deletes `ApproxSurface::map_scalar` and re-spells `copy_out`'s crossings as `MapScalar::projected`. It retires the closure-taking `map_scalar` doors and fixes what crosses between scalars.
  - Do not re-spell a crossing.
  - Where you delete what it also deletes, the later lane's merge resolves it.
  - Say in your PR body which hunks will meet.
- **`boxfinish/bare-fields`** (PR 9108, in review). It makes the chart row's certificate and the edge's locus `T::Carries<…>`, and touches `copy_out.rs`.
  - Merge it in when it lands on main; I will tell you.
  - Follow its shape for a carried certificate.

## Tests that close the row

- **Compile-fail pins:**
  - a slot certificate cannot be held at a dual;
  - the plain constructor refuses an approximating surface;
  - no public path builds an approximating slot without a certifier or a carry.
- **A row that goes red if the finish stops reading the slot.**
  - On a bit-identical support, a mutant that re-derives in place of reading, or reads in place of deriving after a replaced surface, turns it red.
  - Say which mutants you ran, and the red rows each turned.
- **A row through each door in the census:** a body that carries an approximating face through that door finishes, and the finish read the certificate the way that door's support says it should.
- **Every existing offset and approximating-face row stays green.** If a pin moves, state it with its cause. A golden that moves is re-baselined, with what moved said in the body.
- **The sweep** (implementer-discipline §5):
  - every reader of an approximating surface's certificate in `geom`, `geom-brep`, `topo` and above;
  - every constructor of `ApproxSurface`;
  - each one marked, with the pattern you swept with and what it could not match.

## Ground

- `geom/src/surfaces/approx.rs` is CONESLOPE's and ONECOPY's.
- The slot and the validator are TOPO's.
- I post the notes on their logs; you file anything you find off the row on the slate that owns its ground.
- The rounding-scale under-claim the carry inherits is already filed: `a-plain-build-carries-certificates-that-claim-less-than-the-record-as-it-stands-earns`. Do not fix it here; cite it.

## The report

ONE message to the orchestrator: session `session_013QoYWYDafoXFXBkoDoWM5w`, through the `send_message` tool of the claude-code-remote MCP server (load it with ToolSearch if it is not listed). At most 120 lines:
- the PR and its head;
- the hosted run, read at the step level;
- the census and what each door became;
- the mutants;
- the sweep;
- deviations, and whether each is better than the brief's letter or owes a row;
- rows filed, and where;
- what you could not check.

Poll the hosted run in the foreground until `gate ok` concludes. Do not end a turn waiting on CI.
