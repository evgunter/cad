//! **Monomorphisation anchors.** Each entry instantiates a verb door at a
//! scalar editor-core calls it with, here, so that under shared generics
//! (opt-level 0/1, `build.rs`) editor-core links this crate's copy instead
//! of code-generating the door's whole callee tree again. The set is the
//! four doors that carry editor-core's upstream code at every scalar it
//! instantiates them with, and `scripts/check-mono-anchors.py` (ci.yml's
//! test job) is red when editor-core's library defines one of the four at
//! a scalar this list misses. A door outside the four is not checked. The
//! unit-test build leaves the module out, since nothing downstream links
//! it.

use geom_core::{Dual, Interval, Sym};
use topo::{AtRestBody, OverBase, Placed};

use crate::verb::{Blend, Boolean, Extrude, Split};

type P<F> = Placed<'static, F>;
type DualFinished = OverBase<Dual<f64>, AtRestBody<f64>>;

#[used]
static ANCHORS: [&dyn Sync; 20] = [
    &(Boolean::run_pair::<AtRestBody<Sym<f64>>>
        as fn(&Boolean, P<AtRestBody<Sym<f64>>>, P<AtRestBody<Sym<f64>>>, _, _) -> _),
    &(Boolean::run_pair::<AtRestBody<Sym<Interval>>>
        as fn(&Boolean, P<AtRestBody<Sym<Interval>>>, P<AtRestBody<Sym<Interval>>>, _, _) -> _),
    &(Boolean::run_pair::<DualFinished>
        as fn(&Boolean, P<DualFinished>, P<DualFinished>, _, _) -> _),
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
