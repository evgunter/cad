---
id: the-injectivity-reader-decides-on-a-conic-images-centre-form
kind: issue
title: The injectivity reader decides on a conic chart image restated about its centre
status: open
opened: 2026-12-13
priority: P2
cost: M
---


Filed by `conic/chart-image`, which holds a conic's plane chart image as its height polynomials about the point it stores (`geom_brep::Channel::Along`) and gates the image's centre-form coefficients as a datum door (`clippy.toml`: `geom_brep::Channel::coefficients`, `geom_brep::harmonic_form_of`, `geom_brep::Pcurve::harmonic_form`).

`topo::injective::ChartCurve::harmonic` (`crates/topo/src/injective.rs`, the `#[expect]` naming this row) reads a conic's channel through `Channel::coefficients`: the constant is the channel's height at the conic's centre, derived from the polynomial at the parameter zero (`F(0) − p`), rounded at the semi-axes' scale where the conic is held on its arc. The reader decides on it: its `Trig` image (`Trig::of`), the frame it reads a row in (`in_frame`), and every injectivity verdict after them. This is the same centre-form read the image held before the polynomial, so no verdict moved; for an arc-held section the constant carries `u·a` of rounding the reader does not charge.

To do: read the row's channel as the polynomial states it (its value and jets at a parameter with their bounds), or restate `Trig` about a parameter of the span from the polynomial's jets there, as `pcurve_cache::plane_along_envelope` does for check 4.
