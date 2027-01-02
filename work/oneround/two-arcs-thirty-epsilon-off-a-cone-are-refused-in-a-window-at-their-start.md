---
id: two-arcs-thirty-epsilon-off-a-cone-are-refused-in-a-window-at-their-start
kind: issue
title: Two arcs that stay over thirty ε off a cone are refused on the extreme rung, in a short window at their start
status: open
opened: 2027-01-02
priority: P3
cost: M
---

**Two circles that all but lie on a cone are refused, though the arc stays 33 and 50 ε off it at the nearest.** Each is refused on `EdgeFacePose::Extreme`, in a window of 0.01 and 0.03 rad at the arc's start, at ε 1.37e-12. Found in PR 12548 among 2,400 draws at slopes 1 and 2. The meter that PR removes is not their reason, and with it they were refused too. At slopes 6 to 4,500, no refusal of 12,000 is of this kind.

Each cone stands on its apex. Distances are `implicit_residual` over the arc, in ε.

- slope 1, −205 to −50, rung margin −1.26e-11: apex `[0.09903564329431136, -0.6065730178842776, 0.4483512994578984]`, axis `[-0.9584074334656228, -0.2852030970349827, -0.010695088568692501]`, centre `[0.07366158514759064, -0.6141238357463868, 0.4480681445179946]`, normal `[-0.9584074353429346, -0.28520309062632315, -0.010695091237189919]`, u `[0.11536085081353158, -0.3528427218806067, -0.928543961110869]`, radius `0.026475230743333578`, arc `(-0.6190441090296868, 1.4952123311673098)`, window `(-0.6190441090296868, -0.5884038418742513)`.
- slope 2, −205 to −33, rung margin 1.15e-11: apex `[-0.826191295740839, 0.8256424751429852, -0.7487652645067695]`, axis `[-0.8584859788339362, 0.44146290634168533, -0.26098338351299427]`, centre `[-0.8970969578127069, 0.8621045961631157, -0.770320886909456]`, normal `[-0.8584859791755634, 0.44146290630697355, -0.26098338244795327]`, u `[0.4120686986171465, 0.8967431558914778, 0.16140353150338463]`, radius `0.165187699443871`, arc `(-0.7161683248384255, 0.878745216599429)`, window `(-0.7161683248384255, -0.7038090655057593)`.

**Not known**: why the rung reads a margin of 9 ε in a window where the residual is 33 ε or more. The second margin has the other sign from the residual, so it may be a run's far end and not this arc's.

**Done when** each pose is answered as clear of the cone, or the reading that refuses it is shown to be owed, and both are rows.
