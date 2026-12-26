---
id: a-kiss-inside-a-housing-refuses-at-the-housings-cap
kind: issue
title: a line contact kissing inside a housing it does not touch refuses FaceClearance at the housing's coplanar cap
status: closed
opened: 2026-12-14
closed: 2026-12-25
priority: P2
cost: M
---


Found by the third review of PR 8994 (`a-blend-names-a-line-contact-as-its-site`). Probe `p11_a_kiss_inside_a_housing` on `band/line-contact-rereview3-9d2d7d`, `crates/sweep/tests/rr3_probes.rs`.

**What refuses.** Two rods kissing inside a housing they don't touch refuse `BlendError::FaceClearance` at the housing's z-cap, which is coplanar with the rods' caps. The margin is −1.2e-8, the face-box sweep pad. Two housings show it: a block with a bore the rods sit in clear of its wall, and a U bracket open on one side. The same kiss bare, or beside a block, builds.

Two rods kissing inside a bore they each rest on show it too, on the body as the union left it: the kiss refuses at the housing. Once a bore contact is filleted, the kiss builds, so the refusal blocks one order, not the layout. The known-false refusal is pinned, as a known defect, by `two_rods_in_one_bore_build_their_bore_contacts_in_either_order` (`crates/sweep/tests/a_line_contact_fuses_its_caps_whatever_rings_they_hold.rs:232`).

**Why.** Likely the same reading as `work/band/a-contacts-foot-past-its-support-reports-the-box-pad-as-its-margin.md`. The band's window along the line is widened by twice the pad past its ends (`crates/sweep/src/blend/reach.rs`, `straight_reach`, the slab). A face lying in the cap's plane, as the housing's cap does, has cells inside that slab, so its least bound is the pad. The housing's cap meets the band nowhere but in that plane.

**What it would take.** Screen a face coplanar with a contact's cap as the cap itself is screened: the band ends there, and a face in that plane touches its end section, not its interior.

## Closed

By BYPIECE's PR 11151. A blend acts on an assembly piece by piece, so a housing
that is a solid of its own refuses nothing. A band that adds material reads the
housing's cap against the band's own end plane, which it lies in, so nothing is
said of it either. `two_rods_in_one_bore_build_their_bore_contacts_in_either_order`
pins that the kiss builds and says nothing.
