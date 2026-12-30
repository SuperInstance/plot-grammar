# plot-grammar

A grammar of graphics with validation, Vega-Lite export and deterministic
SVG, zero dependencies. ggplot2/Vega-Lite (TRENDING-SCOUT #21) got the
separation right: a plot is marks + encodings + scales, layered. Rust's
plotting crates mostly fuse spec and renderer. This core keeps the spec
as data, validates it with named refusals, treats uncertainty as a
first-class mark, and renders byte-deterministic SVG you can checksum.

Published on crates.io as `plot-grammar` 0.1.0 — API docs at <https://docs.rs/plot-grammar>.

## Thesis

Figures in papers and agent reports should be diffable artifacts, not
screenshots. A spec that validates (log scale over non-positive data is
refused by name, not clipped in silence), exports to the Vega ecosystem,
and renders identical bytes on any machine is a figure you can put under
version control and test.

## Quick start

```rust
use plot_grammar::{Layer, Mark, Plot, Scale};
let plot = Plot::new("demo")
    .layer(Layer::new(Mark::Point, vec![(0.0, 1.0), (1.0, 3.0)]))
    .x_scale(Scale::Linear)
    .labels("x", "y");
assert!(plot.validate().is_ok());
let svg = plot.to_svg(640, 480);
let vega = plot.to_vega_lite_json();
```

Marks: `Point`, `Line`, `Bar`, `ErrorBand` (center line + translucent
band from per-point half-widths — uncertainty is not an afterthought
annotation). Scales: linear and log10 per axis.

## Measured worked example

`cargo run --example proving` renders a signal with a growing error
band; `docs/PROVING-GROUND.md` captures byte counts and the SVG FNV-1a
fingerprint, identical on ProArt/Thor. Honest limitation, visible in
the output: axis ticks are domain min/max only — no pretty-tick
algorithm, no legend, no faceting. The grammar is the product; the
renderer is deliberately minimal.

## When NOT to use this (near-miss routing)

- Publication-grade figures with legends/facets/themes: export the
  Vega-Lite JSON and render there, or use a full plotting crate.
- Interactive plots: this is static SVG + spec export, no events.
- 3-D, maps, images: out of scope by design.

## Goes with

`sensitivity-uq` / `entropy-estimators` (where the error band comes
from), `shapley-explain` (bar layers of attributions), `bayesopt-core`
(acquisition curves with uncertainty), any proving-ground example that
currently prints numbers a figure would say better.

## Limitations

Four marks, two scales, min/max ticks, no legend/faceting/annotations,
inline data only in Vega export.

## Help improve

Pretty ticks (Wilkinson), legend generation from layer names, faceting
as spec composition, and a text-measurement-free layout pass. Most
valuable: a Vega-Lite spec this exporter emits that Vega rejects —
round-trip failures teach the exporter its real contract.

## References

Wilkinson, *The Grammar of Graphics* (2005); Wickham, *A Layered
Grammar of Graphics* (2010); Satyanarayan et al., Vega-Lite (2017).
License: MIT.
