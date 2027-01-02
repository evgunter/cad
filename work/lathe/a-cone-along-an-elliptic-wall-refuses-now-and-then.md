---
id: a-cone-along-an-elliptic-wall-refuses-now-and-then
kind: issue
title: A slender cone that runs along an elliptic wall refuses now and then, away from any touch
status: open
opened: 2026-12-28
priority: P3
cost: M
---

Cut from `an-elliptic-cylinder-has-no-section-with-a-curved-surface` on
2026-12-28. **P3**: every pose is a cone of a few degrees along the wall's axis, at
random placings, and the round twin does it too.

**Away from any touch a cone still refuses now and then**, more on an elliptic wall
than on a round one. Random poses, half-angles 0.02 to 1.5 rad, ratios of the
semi-axes 1 to 40, apexes inside, on and up to 40 widths off the wall; the count is of
those that refuse with every margin over 1e4 ε (the branch's reviews, `lathe/review-d`,
probe `cones`):

| ε | seed | poses | elliptic wall | round twin |
|---|---|---|---|---|
| 1e-9 | 1 | 300 | 0 | 0 |
| 1e-9 | 9 | 1500 | 5 | 0 |
| 1.37e-12 | not stated | 300 | 12 or more | 5 or more |

Before the sweep read a ruling's discriminant off its distance from the axis as well
(`RuledCone::quadratic`) the first row was 14 and 3.

The five at seed 9 all leave undecided where a loop crosses the region's ball
(`RulingRead::CutStraddle`), its margin read a few 1e-8 either side of nothing, and in
one from −3e-7 to 1e-6. In all five a slender cone runs along the wall's axis, to
within 0.7°. Why such a loop's crossing is read so wide is not traced. Metres; `u` is
the way of the first semi-axis, and the ball is the region:

```text
pose 211
  wall o (0.09446763891669596, 0.9315716019674883, 0.2855214705234416)
       axis (0.5712591551954462, -0.698553078347983, -0.4309136506725467)
       u (0.7290709210999182, 0.6730186770668025, -0.12450482852390854)  semi-axes 0.0248546170437117, 0.994184681748468
  cone apex (-22.482197863386773, 28.62054458192557, 17.755478815270937)
       axis (0.5712591551954462, -0.698553078347983, -0.4309136506725467)  half-angle 0.02
  ball (0.29566219713052033, 0.8030418658413117, 0.44151140595407246)  radius 2.006318409343239
pose 394
  wall o (-0.3272118401304151, -0.4878848239887046, -0.39652859915858074)
       axis (-0.9369777735679513, -0.2670991522860391, -0.2252347546177638)
       u (0.2388278261222904, -0.9601600181560088, 0.14509999656910344)  semi-axes 0.2748250964050178, 0.8244752892150534
  cone apex (30.510812272117725, 8.545355168024544, 7.016435651086029)
       axis (-0.9378365432429321, -0.2721718454248126, -0.21537201470060996)  half-angle 0.02
  ball (-0.44865277281054866, -0.28323499055285617, -0.19929253352660325)  radius 3.752717380065582
pose 432
  wall o (0.5828623142198953, -0.3089271492087678, 0.0867785133536468)
       axis (0.029570151703053892, 0.4349939725208246, -0.8999476929237668)
       u (-0.48635319887563855, 0.7928390785273227, 0.3672421020299543)  semi-axes 0.4554551968055486, 0.011386379920138714
  cone apex (0.4048429227563943, -0.3448828804884381, 0.7735533709211613)
       axis (0.029570151703053892, 0.4349939725208246, -0.8999476929237668)  half-angle 0.1
  ball (0.4729326211068474, -0.15637896908148916, 0.041235126626173124)  radius 1.2071081111494646
pose 563
  wall o (0.0695304950102143, -0.7707509357120783, 0.09728579065375709)
       axis (-0.5525919750552287, 0.7695843697388746, -0.3199718846370423)
       u (-0.5391352714573638, -0.6228344928815507, -0.5669306426253359)  semi-axes 0.021249706123338964, 0.8499882449335585
  cone apex (-0.3585895878983, -0.8711686219869503, 0.5951290325793305)
       axis (-0.5525919750552287, 0.7695843697388746, -0.3199718846370423)  half-angle 0.02
  ball (-0.23238324090849727, -0.9179725111257299, 0.5785855987491889)  radius 2.5283736411449365
pose 804
  wall o (-0.06729382601916904, 0.038546573516901016, 0.11568001769538651)
       axis (-0.12285348255606023, 0.7864318723185062, -0.6053362140376672)
       u (-0.978285926618563, -0.19856005759206577, -0.05941842566994962)  semi-axes 0.6986951657829599, 0.08733689572286998
  cone apex (3.2295997667436995, -21.990512947096917, 16.996244918084326)
       axis (-0.12285348255606023, 0.7864318723185062, -0.6053362140376672)  half-angle 0.02
  ball (-0.1622605249457201, 0.07906314119823649, -0.1016191153955706)  radius 3.6191474064580293
```

## Done when

The five answer, or each says for what it refuses.
