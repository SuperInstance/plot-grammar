# CONTRACT — plot-grammar

- **Does:** layered plot spec (point/line/bar/errorband, linear/log10),
  named validation refusals, Vega-Lite v5 JSON export, deterministic SVG.
- **Guarantees:** same spec+size => identical SVG bytes; log scale over
  non-positive data, empty/non-finite layers, error-band shape errors
  refused by name in validate().
- **Non-guarantees:** minimal renderer (min/max ticks, no legend/facets);
  Vega export covers marks/scales/labels, not full Vega-Lite.
- **Deps:** zero. `#![forbid(unsafe_code)]`.
