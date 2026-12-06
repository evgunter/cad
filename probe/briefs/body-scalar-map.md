# The unit: a body's stored numbers map to the base scalar by one total map

You are the IMPLEMENTER of
`work/boxfinish/a-bodys-stored-numbers-map-to-the-base-scalar-by-one-total-map.md`
(P1, letter H; review tier DUAL: every record type grows the map and
everything after it stands on its totality). Read the row first; it is
the specification. Then its parent,
`work/boxfinish/a-replay-finish-admits-a-body-the-builds-own-finish-refuses.md`
(sections "Decided" and "The cut"), and the design it serves:
`docs/DUAL-DESIGN.md` DL1 to DL3 as merged by PR 8350 ("At each finish
the body's base values are copied out as a body at the base scalar, by
the one scalar map every stored record derives. No certificate is
copied from the dual body: each is earned at the base…"). You are
building that map and nothing that calls it: no door changes behaviour
in this unit.

Evidence to read before the tree (all on `boxfinish/briefs`, beside
this file): `M27-report.md` (what maps today: `map_scalar` / the sealed
`Lift` in `crates/geom-core/src/lift.rs` on the curve and surface
families, `Real::view` in `value_view.rs` on five families, and nothing
for `Body`, `EdgeCurve`, `PcurveCache`, any certificate; the four
fields `Debug` elides); `fork-replay-finish/build-cut-opus.md` and
`build-cut-fable.md` (the two designers' cuts: your unit is their
first, and each names its main risk); the probe's instruments on
`boxfinish/probe-3` (`probe/m27/`, and its M23a comparison of dual
bodies against the record, which you can reuse).

Binding, by path: `docs/prompts/implementer-discipline.md` (read it in
full), `CLAUDE.md`. Foreground rule, both halves: never arm waiters or
background chains for your own builds or tests, and launch any job that
would outlive a 600 s foreground call `setsid`-detached to a log,
record its PID and poll it in the foreground; never end a turn with a
job running. Your own `CARGO_TARGET_DIR` outside the checkout
(`/home/user/body-map-target`), `CARGO_INCREMENTAL=0`, scratch files
under `/home/user/body-map-scratch/`. No Co-Authored-By trailer, no
model names anywhere. Branch `boxfinish/body-scalar-map` from
`origin/main`; push as you go (two later units stack on this branch as
soon as the mechanism exists, so push the mechanism early and keep the
branch building); PR against `main` when the map is whole.

## What the final state has to be

- One map from a body at scalar `T` to the body at `T::Value`, total
  over every record a body stores, in each record's defining crate.
  **Totality is held by the compiler**: a scalar field added to a
  mapped record does not compile until it is mapped or dropped by name.
  A derive does that; so does an impl that destructures exhaustively
  with no `..`. Which, and why, is yours (a proc-macro crate is allowed
  if you want one: `memories/review-and-dependency-policy.md`,
  Dependencies). Whatever you choose, it should be the general form of
  what `map_scalar` and `Lift` already do for curves and surfaces, not
  a second mechanism beside them: say in your plan how the existing
  ones relate to yours (absorbed, reused, or left and why).
- **No certificate-kind value crosses**, by type: an edge's
  certificate, turn, reading and locus; a pcurve cache's certificate;
  an approximated surface's offset certificate. The mapped edge is
  minted and uncertified at the base, and re-earns each of those
  through the base scalar's own attach, as at any finish. Settle, by
  reading, whether an SSI certificate is ever stored on a body, and say
  so.
- Signature claims (`docs/prompts/designer.md` §3, "a signature is a
  claim"): one sentence per scalar the map admits. At `f64` and the
  other base scalars it is the identity or does not exist; at a dual it
  is the value channel; at `Sym` say what `Value` is and whether a body
  at `Sym` is ever mapped. Exclude by the bound what has no sentence.

## Before you write the whole map: an opening note to me

Do these first, send ONE note (under 40 lines), then carry on without
waiting unless a result says the cut is wrong:
1. The mechanism on `EdgeCurve` and `PcurveCache` alone, and a TYPED
   comparison (field by field, including the fields `Debug` elides) of
   a dual build's mapped records against the plain build's, over the
   corpus the probe's M23a ran. The risk both designers name: the
   re-minted base edge is not the plain build's edge (its reading,
   locus and certificate are made again at the base; if mint plus
   certify does not reproduce them bit for bit, every later comparison
   is noise).
2. Identity by pointer: grep `Arc::ptr_eq` and `Arc::as_ptr` (and any
   address comparison) across geom-brep, topo and editor-core. A
   field-by-field copy loses sharing; anything that reads identity
   would then misbehave silently. Say whether shared row supports
   (`RowSupport`, `SharedRow`, a carrier shared between edges) stay
   shared through your map or are duplicated, in memory and in
   identity.
3. Three corpus bodies (a box, a Boolean's result, a blended body)
   mapped from a `Dual64` build to `f64` and put through the `f64`
   finish: do the copies pass, and do they equal the plain build's
   finished bodies bit for bit?
4. A count: finishes per build over the corpus, inner finishes
   included (a Boolean finishes its pieces; there is a
   `finishes_on_this_thread` counter), and the copy-out's time per
   finish on those three bodies. The cost bound Ev was told priced the
   outer gate only.
5. Your plan: the mechanism, the type list (the probe's 25 and
   whatever it missed), how the existing `map_scalar` / `Lift` /
   `Real::view` relate to it.

## Rows the unit owes

- The typed comparison of item 1 as a suite row over a corpus small
  enough for the fast set (and the wide one in the slow set): a dual
  build's mapped body equals the plain build's body, every stored
  number, bit for bit.
- A compile-fail pin: a mapped record with an unmapped scalar field
  does not compile; a certificate type has no map.
- A row red if a certificate-kind field survives the map (name the
  mutant).
- The mapped body gated at the base equals the plain build's finished
  body on item 3's three.
- Name the mutant each row is red under.

Sweep (implementer-discipline §5): every type holding a `T` that a body
reaches, by whatever walk you trust, with what the walk could not match
(a `T` behind a trait object, an `Arc`, a generic parameter
instantiated elsewhere, editor-core's node values), then a second pass
at that gap. The hit list with its disposition goes in the PR body.

What you find outside the unit is filed (§6), not fixed, unless it is
small and in a file you are in.

## Report

The opening note above; then ONE report when the PR is open and its
checks have run: head sha, the mechanism in five lines, the type list
with mapped / dropped per field class, the comparison's counts, the
measurements of item 4 re-taken on the whole map, rows and mutants,
what ran and what did not, rows filed. First line of each message:
your estimate of the time left. Tell me the moment the mechanism is
pushed and usable by a stacked lane (one line).
