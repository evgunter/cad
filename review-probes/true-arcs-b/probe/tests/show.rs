//! Prints the refusals of named documents in full.
#![allow(clippy::all)]
mod common;
use common::*;

fn show(name: &str, a: &[Prism<f64>], b: &[Prism<f64>], ops: &[usize]) {
    let (Some(sa), Some(sb)) = (solid::<f64>(a), solid::<f64>(b)) else {
        println!("{name}: an operand refuses");
        return;
    };
    for &k in ops {
        match operate(k, &sa, &sb) {
            Err(why) => println!("{name} {}: {why:?}\n    {why}\n    standing {:?}", OPS[k].0, why.refusal()),
            Ok(_) => println!("{name} {}: builds", OPS[k].0),
        }
    }
}

#[test]
fn show_some() {
    let least = touching(0, (0.0, 0.0), 4.0, 6.0, 3.0);
    show("along-z", &least, &touching(2, (-1.0, 2.0), 3.0, 6.0, 3.0), &[0, 3]);
    show("inv28", &least, &[px(&[(5.0, 3.0), (3.0, 2.0), (6.0, 2.0)], (2.0, 4.0))], &[3]);
    show("inv78", &least, &[px(&[(5.0, 3.0), (6.0, 2.0), (6.0, 4.0)], (4.0, 5.0))], &[5]);
    show("inv94", &least, &[px(&[(5.0, 3.0), (6.0, 1.0), (5.0, 4.0)], (3.0, 4.0))], &[3]);
    let late = vec![
        px(&rect((4.0, 6.0), (3.0, 4.0)), (4.0, 5.0)),
        px(&[(3.0, 2.0), (5.0, 2.0), (5.0, 3.0)], (4.0, 5.0)),
        px(&[(5.0, 3.0), (5.5, 2.0), (6.0, 2.5)], (4.0, 5.0)),
        px(&[(1.0, 0.0), (6.0, 0.0), (6.0, 4.0)], (3.0, 4.0)),
    ];
    show("late16", &late, &[px(&rect((3.0, 7.0), (1.0, 3.0)), (3.0, 4.0))], &[0, 1, 2, 3, 4, 5]);
    show("late42", &late, &[px(&rect((3.0, 6.0), (1.0, 3.0)), (2.0, 4.0))], &[1]);
    // the third prism of "three"
    let two = solid::<f64>(&least).unwrap();
    let third = build::<f64>(&px(&[(5.0, 3.0), (6.0, 1.0), (7.0, 2.0)], (4.0, 5.0)));
    match topo::union(&two, &third, tol()) {
        Err(why) => println!("three: {why:?}\n   {why}"),
        Ok(_) => println!("three builds"),
    }
}
