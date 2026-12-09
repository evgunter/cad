//! **Monomorphisation anchors.** Each entry instantiates a verb door at a
//! scalar its callers use, here, so that a downstream crate built with
//! shared generics (opt-level 0/1) links this crate's copy instead of
//! code-generating the door's whole callee tree again.

use geom_core::{Dual, Interval, Sym};
use topo::{AtRestBody, Placed, Replay};

use crate::verb::{Blend, Boolean, Extrude, Split};

type P<F> = Placed<'static, F>;

#[used]
static ANCHORS: [&dyn Sync; 20] = [
    &(Boolean::run_pair::<AtRestBody<Sym<f64>>>
        as fn(&Boolean, P<AtRestBody<Sym<f64>>>, P<AtRestBody<Sym<f64>>>, _, _) -> _),
    &(Boolean::run_pair::<AtRestBody<Sym<Interval>>>
        as fn(&Boolean, P<AtRestBody<Sym<Interval>>>, P<AtRestBody<Sym<Interval>>>, _, _) -> _),
    &(Boolean::run_pair::<Replay<Dual<f64>>>
        as fn(&Boolean, P<Replay<Dual<f64>>>, P<Replay<Dual<f64>>>, _, _) -> _),
    &(Boolean::run_pair::<AtRestBody<Interval>>
        as fn(&Boolean, P<AtRestBody<Interval>>, P<AtRestBody<Interval>>, _, _) -> _),
    &(Boolean::run_pair::<AtRestBody<f64>>
        as fn(&Boolean, P<AtRestBody<f64>>, P<AtRestBody<f64>>, _, _) -> _),
    &(Blend::<f64>::run as fn(_, _, _) -> _),
    &(Blend::<Interval>::run as fn(_, _, _) -> _),
    &(Blend::<Dual<f64>>::run as fn(_, _, _) -> _),
    &(Blend::<Sym<f64>>::run as fn(_, _, _) -> _),
    &(Blend::<Sym<Interval>>::run as fn(_, _, _) -> _),
    &(Split::<f64>::run_split as fn(_, _, _) -> _),
    &(Split::<Interval>::run_split as fn(_, _, _) -> _),
    &(Split::<Dual<f64>>::run_split as fn(_, _, _) -> _),
    &(Split::<Sym<f64>>::run_split as fn(_, _, _) -> _),
    &(Split::<Sym<Interval>>::run_split as fn(_, _, _) -> _),
    &(Extrude::<f64>::run_profile as fn(_, _, _) -> _),
    &(Extrude::<Interval>::run_profile as fn(_, _, _) -> _),
    &(Extrude::<Dual<f64>>::run_profile as fn(_, _, _) -> _),
    &(Extrude::<Sym<f64>>::run_profile as fn(_, _, _) -> _),
    &(Extrude::<Sym<Interval>>::run_profile as fn(_, _, _) -> _),
];
