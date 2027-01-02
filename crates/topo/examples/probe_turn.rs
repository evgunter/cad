fn main() {
    let which = std::env::args().nth(1).unwrap_or_default();
    use topo::turning_probe as p;
    for (name, f) in [("line", p::probe_degrees_on_a_line as fn()), ("spline", p::probe_degrees_on_a_spline), ("mixed", p::probe_mixed), ("round", p::probe_cylinder), ("folds", p::probe_folds), ("narrow", p::probe_narrow)] {
        if which.is_empty() || which == name { f(); }
    }
}
