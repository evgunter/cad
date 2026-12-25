#![allow(dead_code, unused)]
mod blocks;
mod corpus;
mod fixture;
mod wire;
mod zz_probe;
#[cfg(not(zz_base))]
#[path = "a_ring_through_a_wall_unites_and_names.rs"]
mod a_ring_through_a_wall_unites_and_names;
#[cfg(not(zz_base))]
#[path = "a_split_that_touches_a_rim_is_named.rs"]
mod a_split_that_touches_a_rim_is_named;
#[path = "intent_dprime3_assemble_product_slot.rs"]
mod intent_dprime3_assemble_product_slot;
