//! **Whether two flat faces are one carrier is asked over the faces, so how
//! long they are beside how far they lean does not enter**
//! (`geom_brep::carrier_eq::pair_door_reading_over`). Every pair here leans
//! about its long side, and no point of either face stands off the other's
//! plane by the band's zero, where a ball round both faces reads it past that.

#![allow(clippy::expect_used, clippy::panic)]

use geom_core::{Band, Point3, Tol};
use topo::boolean::{PairVerdict, carrier_pair_decided};
use topo::readback::vertex_point;
use topo::test_support::{brick, finished, mapped_cube, prism, volume_at};
use topo::{Body, BooleanResult, FaceKey};

/// The face of `body` whose corners all stand within 0.1 of `x`.
fn side_at(body: &Body<f64>, x: f64) -> FaceKey {
    let mut sides = body.faces().map(|(key, _)| key).filter(|&key| {
        body.half_edges()
            .filter(|(_, h)| {
                body.get_loop(h.parent_loop)
                    .is_some_and(|of| of.face == key)
            })
            .all(|(_, h)| {
                let at = vertex_point(body, h.start).expect("a vertex");
                (at.x - x).abs() < 0.1
            })
    });
    let side = sides.next().expect("a side stands there");
    assert!(sides.next().is_none(), "one side stands at {x}");
    side
}

/// **Two blocks side by side, their touching sides 0.5 wide and leaning
/// 0.9 zeros apart over that**, are one carrier at every height, either way;
/// leaning 20 zeros they are two at every height.
#[test]
fn the_sides_of_two_leaning_blocks_are_one_carrier_however_tall() {
    let tol = Tol::witness();
    let band = Band::linear(tol).expect("the witness band");
    for height in [0.5, 2.0, 4.0, 6.0, 8.0, 20.0, 200.0] {
        for lean in [0.0, 0.9, -0.9, 20.0, -20.0] {
            let d = lean * band.zero();
            let near = [(1.0, 1.0), (1.5, 1.0), (1.5, 1.5), (1.0, 1.5)];
            let far = [(1.5, 1.0), (2.0, 1.0), (2.0, 1.5), (1.5 - d, 1.5)];
            let [near, far] = [&near, &far]
                .map(|section| finished("a block", prism::<f64>(section, height, tol).body, tol));
            let door =
                carrier_pair_decided(&near, side_at(&near, 1.5), &far, side_at(&far, 1.5), band);
            let one = matches!(&door, Ok(Ok(PairVerdict::One(v))) if !v.aligned());
            let two = matches!(&door, Ok(Ok(PairVerdict::Apart(_))));
            assert!(
                if lean.abs() < 1.0 { one } else { two },
                "{height} tall, leaning {lean} zeros: {door:?}"
            );
        }
    }
}

/// **A unit block beside a plate ten long, rolled about their common side by
/// a turn that no point of it feels**, joins to it as the level one does.
#[test]
fn a_block_rolled_within_the_band_beside_a_long_plate_joins_it() {
    let tol = Tol::witness();
    let zero = Band::linear(tol).expect("the witness band").zero();
    let plate = brick::<f64>((0.0, 10.0), (0.0, 1.0), (0.0, 1.0), tol);
    let plate = finished("the plate", plate, tol);
    for k in [0.0, 0.2, -0.2, 0.4, -0.4] {
        let turn = k * zero;
        let block = mapped_cube(
            move |u, v, w| Point3::new(10.0 + u, v - turn * (w - 1.0), w + turn * v),
            tol,
        );
        let block = finished("the block", block, tol);
        for out in [
            topo::union(&plate, &block, tol),
            topo::union(&block, &plate, tol),
        ] {
            let Ok(BooleanResult::Body(out)) = out else {
                panic!("rolled {k} zeros: joins: {out:?}");
            };
            let volume = volume_at("the join", &out.body, tol, 1e-6).volume;
            assert!((volume - 11.0).abs() < 2.0 * zero + 1e-9, "{k}: {volume}");
            assert_eq!(out.body.faces().count(), 6, "rolled {k} zeros");
        }
    }
}

/// **A block 100 long whose top has a ridge along its middle**, 0.2 zeros
/// high over half a width of 1: its two tops are one carrier, and a body at
/// rest holds them as one face. At 0.6 zeros the far edge of one stands 1.2
/// zeros off the other's plane, and it is at rest with two.
#[test]
fn a_ridge_within_the_band_over_both_its_sides_is_no_edge_at_rest() {
    let tol = Tol::witness();
    let zero = Band::linear(tol).expect("the witness band").zero();
    for (ridge, at_rest) in [(0.2, false), (0.6, true)] {
        let section = [
            (0.0, 0.0),
            (2.0, 0.0),
            (2.0, 1.0),
            (1.0, 1.0 + ridge * zero),
            (0.0, 1.0),
        ];
        let body = prism::<f64>(&section, 100.0, tol).body;
        let read = topo::validate_geometric(&body, tol);
        assert_eq!(read.is_ok(), at_rest, "{ridge} zeros: {read:?}");
        if let Err(why) = read {
            let said = format!("{why:?}");
            assert!(said.contains("MergeableFacesAtRest"), "{said}");
        }
    }
}
