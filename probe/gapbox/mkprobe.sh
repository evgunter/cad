W=$1; mkdir -p $W/crates/sweep/probes; cp /tmp/touch2.rs $W/crates/sweep/probes/touching.rs
grep -q zz_touching $W/crates/sweep/Cargo.toml || printf '\n[[test]]\nname = "zz_touching"\npath = "probes/touching.rs"\nrequired-features = []\n' >> $W/crates/sweep/Cargo.toml
