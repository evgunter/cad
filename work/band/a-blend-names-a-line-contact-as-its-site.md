---
id: a-blend-names-a-line-contact-as-its-site
kind: unit
title: A blend names a line contact as its site and fills its void crescents
status: closed
opened: 2026-11-12
priority: P1
cost: H
parent: a-fillet-leaves-the-kiss-of-two-touching-solids-as-it-is-with-no-refusal
refs: [a-finished-body-holds-its-contact-records-at-every-door]
closed: 2026-12-11
pr: 8994
branch: band/line-contact-site
---

Builds the rule Ev approved on PR 6807 (`a-fillet-leaves-the-kiss-of-two-touching-solids-as-it-is-with-no-refusal.md`, "The rule").

**The unit (sweep, blend).**
- One key enum for where two faces meet, `Meet = Edge(EdgeKey) | Contact(topo::Contact)`, carried by `BlendRequest` (`meets`), `blend::Link` (`meet`, `crates/sweep/src/blend/chain.rs`) and the refusal site `BlendSite::Link { meet, crescent }` (`crates/sweep/src/blend/mod.rs`). A contact lowers to one `Link` per void crescent at its line, the crescent's index internal to the lowering and in no request type (BAND orchestrator's ruling, 2026-12-11: a `Link` has one band). Its two supports are the faces that bound that crescent on the contact's two sides. Its direction and ends come from the contact's two END records, the touches of its sides' boundary cells where the line leaves them: the face–face form has no vertex on the line, so a contact link's ends are `LinkEnds::Contact`, each an end record, its point and the cap each side runs into there. The arms, predicates and surgery keep reading `Link`; no parallel contact path.
- A tangent touch's crescents go through the knife arm (`Branch::Knife`, `fillet3_knife_room`, PR 6510); a transverse touch's notches through the rim arms. Every void crescent at the contact fills.
- Each crescent's link has its own ends and is joined to no other link, until something needs a chain of them.
- The surgery merges the band's caps across the two pieces; the piece sort at finish decides the solid count. The record is consumed through the blend's lineage.
- A chamfer at a contact refuses its plane–plane arm, as at every knife.
- An edge request is unchanged (a requested smooth edge on a contact stays the identity).

**Consumers and pins:** two unit tubes kissing (ΔV = 2 × the slit's `valley_fill(r).area` per unit height, one solid, the record consumed); the same tubes bridged elsewhere (one solid losing its self-contact); a rod on a plate, seam on and off the line (edge–face and face–face records, the same result); the `NoRoom` refusal past the room.

**Needs:** the blend door seeing its operand's contact records (`a-finished-body-holds-its-contact-records-at-every-door`, HELDRECORDS).

## Closed

2026-12-11, PR 8994. Built as the bullets above state. A contact lowers to one link per void crescent (`crates/sweep/src/blend/contact.rs`); the carve joins the two pieces and fills both crescents (`crates/sweep/src/blend/open/contact.rs`). Pinned in `crates/sweep/tests/a_blend_names_a_line_contact_as_its_site.rs`: kissing tubes in both seam forms, bridged tubes, a rod on a plate in both seam forms, the knife's `NoRoom` at a contact, and the chamfer's arm refusal there.

What it does not build refuses `ContactUnbuilt`. The transverse touch and oblique caps are `a-transverse-line-contact-and-an-oblique-contact-cap-refuse`. The exact reach for a contact's band is `a-contacts-band-clearance-is-a-box-screen-not-the-reach`. The document's and Python's request is DOCTAIL's `the-document-has-no-request-for-a-line-contact-blend`.
