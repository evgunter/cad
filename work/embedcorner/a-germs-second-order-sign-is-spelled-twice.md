---
id: a-germs-second-order-sign-is-spelled-twice
kind: issue
title: Two germs' second-order parting is decided at several sites, with two policies for its first-order residue
status: open
opened: 2026-12-03
priority: P2
cost: M
refs: [tier-3-decides-a-tied-vertex-and-keeps-it-as-a-fact, 8059]
---

## What

Named on PR 8059 (Decided on PR 8059 (Ev, 2026-12-03)). The second-order sign of two tied germs is read
by `geom_brep::tied_germ_turn` (`crates/geom-brep/src/enters.rs:697`)
and by `link::second_order::cusp` (`crates/topo/src/link/second_order.rs:66`).
The latter's doc says it reads the same sign but not through
`tied_germ_turn`, because that decides through `dihedral::decide`, a
levered reading the link's doors keep out (S4), and charges no
first-order residue.

## What is wanted

Decide whether they are one rule with two decision policies, or two
rules:
- If one rule, give the sign one home with the policy a parameter.
- If two rules, say what each accepts that the other does not, in one
  line at each site.

Tier 3's tied-vertex fact
(`tier-3-decides-a-tied-vertex-and-keeps-it-as-a-fact`) is about to
become a third reader of the same sign, so this row is best settled
with it or just before it.


## A third reader (EMBEDCORNER, `embedcorner/tied-vertex`, 2026-12-03)

Tier 3's tied vertex (`crates/topo/src/tied_vertex.rs`, `turn_about`)
reads the sign through `geom_brep::tied_germ_turn`, not through
`link::second_order::cusp`: it is a tier-3 legality decision beside
check 4's `End`, which decides its κ_rel the same way (a sagitta at the
reach, through `dihedral::decide`, no first-order residue charged), and
the link's doors keep that levered reading out (S4). So the two
spellings stand as two policies over one sign: the levered, uncharged
one tier 3 and the booleans decide legality and order with, and the
charged one the link reads a tied point's material with. This row's
question is unchanged; it now has three call sites on the first policy
(`splitting::insert`, `boolean::vtxfac`, `tied_vertex`) and one on the
second.

## Four policies over one reading's Zero and Singular (PR 8097's dual review)

Besides the two spellings of the sign, the callers of
`geom_brep::tied_germ_turn` act on its two non-answers in four ways:

- `splitting/insert.rs` (`curving`, near :183): Zero refuses
  `SectionGermFault::Coincident`, Singular refuses
  `SectionGermFault::Singular`;
- `boolean/vtxfac.rs` (near :1894): Zero reads as no order (`None`),
  Singular refuses `CurvedBooleanUnsupported`;
- `tied_vertex.rs` (`read_tie`, `turn_of`): Zero and Singular refuse
  `TieRefused::Unread` (after the parting's size is decided past the
  band; a size that reads Zero is `HigherOrder`, refused but for two
  lines);
- `validate.rs` (`TieReads::ray_pair`, through `turn_of`): `Unread` and
  `HigherOrder` read the pair at first order.

And `census/self_touch_curved.rs` (`a_cusp_corner_is_read_one_order_down`,
near :326) reads a cusp corner one order down through the link's
spelling. Whichever way the sign gets one home, its Zero and Singular
want one stated policy per kind of reader (a legality decision refuses
both; an order a caller can do without may pass Zero), written at the
home.

## Merged from `the-relative-curvature-sagitta-is-decided-at-four-sites-two-policies-for-the-first-order-residue` (2026-12-24)

From PR 8142's review. Two germs parting one order down along a ray are decided at four
sites: `MATERIAL_CUSP_SIDE`; `tied_vertex_parting` (`tied_vertex.rs`, `read_tie`);
`LINK_SECOND_ORDER` (`link/second_order.rs`); and `SELF_INTERSECTION_SECOND_ORDER`
(`injective.rs`, `curves_off`, `tied_parted`).

Two policies govern the first-order residue. `link/second_order.rs` **charges** it to the
reading (`Reading::charged`). `injective.rs`'s second-order arm **concedes** it: it decides
the slopes equal at the band (`tied_parted`), or takes the rate from tier 3's End fold
(`curving`), and its module docs state the concession. Neither is shown unsound.

So the one home this row asks for is read by all of these sites, and it states one policy
for the residue as well.
