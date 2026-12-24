---
id: a-part-name-in-the-host-is-spelled-in-the-parts-ids
kind: issue
title: A part's name enters the host verbatim, so its node id is the part's, read by host doors as the host's
status: open
priority: P1
opened: 2026-10-23
cost: M
---


D′3 retires `RoleSeg::InPart`: an instance's copy carries its part's
product names verbatim (spec §5′.3, "a copy's names are its
source's"). Every such name's `node` is a node of the PART document,
minted by the part's own counter, so in the host it is either no live
node or, by coincidence of ordinals, an unrelated live one. Host doors
that read `name.node` as a host id now meet part ids:

- `edit.rs` `mint_selection` (the `foreign` skip near `:1579`): a
  selection whose body reaches an instance skips the
  `DeclareNamesMissingNode` liveness check, but where the part's id
  collides with a live host node it runs `check_name_steps` against
  the host's node instead — a wrong check either way.
- `InterfaceCrossing::Mate.outer` (`node.rs` `payload_names`, the
  insert door's liveness check, `Rebind`, DM7 strands, split's
  `PartNameReachesRemainder`): an `outer` naming a face of another
  instance is now a part-id name. A split whose crossing reads an
  instance's face records an `outer` the insert door refuses (or
  accepts against a colliding host node). The tests
  (`edit_instance_crossing_names.rs`, `asm_r2b_assembly.rs`
  `remainder_with_a_neighbour`, `edit_one_predicate.rs`
  `saved_crossing`) now spell their `outer`s on host nodes.
- `Rebind`, `SetAppearance`, `Doc::name_carriers` and the stranded
  reports key on `name.node`; a part name's node is not the instance,
  so deleting the instance strands nothing by name, and a host node
  whose id collides with the part's is reported as its carrier.
- `refactor::inline` rewrites a spliced part's names through a remap
  keyed on part ids; it uses lenient maps (host ids plus the splice's
  `node_map`) because a part name and a host name are both `RecipeNodeId`.

Two readings, for the designers: a part name read in the host is
always a SITED read (its site the instance, as `SitedRef` already
carries for mates), and the host doors check the site, never
`name.node`; or the copy re-keys its part's names into the host (a
`From { read }`-style segment, which the spec retired as `InPart`).
The spec does not settle it.

**A coverage cost, measured.** `refactor::split` skips a crossing
whose outer side is a part's name read in a kept instance's copy
(`crates/editor-core/src/refactor.rs`, the interface record's
`outer.name.node != outer.at` arm). Every block in
`crates/editor-core/tests/rev_fix_xsplit_unreachable.rs` is an
instance, so both its exhaustive sweeps now mint no crossing at all
(`shapes`: 9 accepted cuts, 6 straddling, 0 crossings; `foreign`: 6, 2,
0). The rows still check that split and the member walk agree, with
the skip mirrored, but AQ8's positive side (a welding constraint
that crosses is recorded) has no exhaustive row until this is
settled. The foreign-master adversary is also gone as written:
`in_part(c, …)` and `in_part(a, …)` spell one block part's ids, so
the head resolves to `a`'s member.

## Slate triage (2026-10-28, INTENT)

Moved from `work/intent/` by `git mv`, id and body unchanged: residue of INTENT's D10 build that belongs to REFS's charter (names scoped by their read). INTENT keeps D10's core (G and its riders, the stage-3 umbrellas, the carry, the refactor rows, the roots rename); Ev asked for INTENT's slate to be cut to its charter and its residue handed on (in chat, 2026-10-28).

## The viewer reads part levels by site (VGEOM, `vgeom/step-focus`, PR 7766, 2026-11-25)

The collision this row describes needs no coincidence beyond equal
first edits: a mint chain starts empty in every document
(`Mint::empty`), so a part and a host that open alike mint the same ids
throughout their common prefix (the fixture of
`crates/viewer/tests/focus_highlight.rs`
`a_parts_wall_is_no_wall_of_the_hosts_step_whatever_its_ids` asserts
it). `Doc::part_spelled` and `resolve::part_name` ask the mint log,
which such an id passes.

`marks::step_focus` (`crates/viewer/src/marks.rs`) therefore reads each
carried level of a drawn name at its site: `swept_by` descends the
carries (`names::origin`), and `spelled_at` follows a level's site
through the pass-through edges (`names::verbatim_edge`) to the node that
spelled it, or to an instance first, which makes the level the part's.
That is a third answer to "is this level a part's", beside the two
mint-log ones; the readings above (a sited read, or a re-keying copy)
would give the three one home.

A further option the readings do not list, for Ev and not decided here:
seed `Mint::empty` with the `DocumentId`, so two documents' ids cannot
collide at all. Viability is unknown: ids are persisted (D9) and every
saved document's ids were drawn from the unseeded chain.

## A delete in the host breaks a fillet on a copy (2026-12-23, the second review of PR 10107)

Raised to P1: this loses a person's work, and it takes no rare document.
A part saved as a new file and then holding a copy of the old one is
enough, since the two share every id up to there.

Driven in the app: a host that began as `pin` holds a copy of `pin`, with
a fillet on two of the copy's edges. Selecting the host's own Extrude 1
shows "Delete and 1 dependent feature, stranding 2 names", and both names
are the copy's. After the delete:

- the notice says that Fillet 1 refuses, which is false in that session:
  the feature still reads Ok, and goes on doing so when the file is opened
  again in the same process;
- saved, and opened in a new process, Fillet 1 fails: "this fillet's edge
  0 is stranded: a node not in this document was deleted".

Two causes. `stranded_references` (`crates/editor-core/src/edit.rs`)
compares `carrier.name().node == deleted`. `ResolveError::part_name`
(`crates/editor-core/src/resolve/mod.rs`) asks the mint log, which a
shared id passes, so evaluation takes the copy's name for a deleted node's.
Neither asks where the name is read. The pass in `edit.rs` that matches a
dropped profile step against every carrier's name reads the same way (read,
not run). The red test is `a_deleted_host_feature_strands_no_name_of_a_copys`
on `ux/review-part-version-tests-2`.

PR 10107 places each name that it *says* by the node, variable or sentence
that reads it. Of the two readings above, that is the first, and it is what
a name scoped by its read (DM4) asks for: a door asks where the name is
read, and never whether its id is one the host has minted.

## Sentences that say a part's name without where it was read

`Doc::spelled_at` (`crates/editor-core/src/doc.rs`) answers whose ids a
name is in from where it is read, and only a `SiteSpeaker` says a name: a
`Speaker` told the node (`at`) or the variable (`through`) it was read at,
the enclosing sentence (`here`), or that it was read nowhere (`unread`). A
name nothing places is said by its kind alone, of no node.

The doors that have read nothing yet answer from the mint log
(`Speaker::minted`), which a part's id that this document also minted
passes, so there a part's name can still be said as the host's:

- `Doc::spoken_name`'s callers, the refusals of the edit, split and
  inline, and load doors (`edit.rs`, `refactor.rs`, `persist/check.rs`),
  and `outer` of a crossing that did not verify (`eval/mod.rs`).

These carry no site of their own. Inside a `NodeError` they are said at
the node that failed; anywhere else, in a document that holds a part, they
say "a face" where one that carried its site would say which:

- the clearance errors (`clearance.rs`), the resolve refusals
  (`resolve/mod.rs`), the naming errors (`names/emit.rs`) and
  `SelectRefusal` (`names/geompred.rs`).

A pick's refusal carries the node of each hit (`resolve/hit.rs`) and says
each name there.

## One home for the question (2026-12-24, `ux/copys-names-on-delete`)

`ReadIn` (`crates/editor-core/src/doc.rs`) is where a name is read, and
answers whose the name is, and whose each level it carries is. The rule is
"Whose a name is" in `crates/editor-core/README.md`. `Doc::part_spelled`
is gone. The doors that ask it: a delete's and a reshaping's strands, a
re-point's reach, the edit doors' liveness and step checks, `Rebind`, the
load door, the resolver, the appearance pass, split, inline, the delete by
continuation, the takeover, the words of a name read at a node, and in
the viewer the marks, the node panel, the selection and the datum tool.

What it leaves:

- `Doc::spoken_name` is still given no read (the section above), so a
  refusal can say a copy's face as the host's.
- A boolean over a copy of an assembled part spells the part's read in
  the host's own level, so no reader can tell whose it is
  (`work/refs/a-boolean-over-a-copy-of-an-assembled-part-spells-the-parts-read.md`).
- A part that holds an older version of itself is not refused, and in one
  case of it the rule is wrong (`Doc::spelled_at` says which).
- A split still records no crossing whose outer side is a part's name
  (the coverage cost above).
- The offers beside a vanished name (`resolve/mod.rs`, `merge_offers`,
  `rebind_suggestions`, and the cascade walk's `lookup`) look a name up in
  every table of the run, so one spelled alike in the host and in a copy
  can be offered, or taken for present, from the other. An offer binds
  nothing by itself.
- A name read in a split half or a mirror of an instance's copy is
  refused by split where the cut takes the instance
  (`refactor.rs`, `home`), as before.
