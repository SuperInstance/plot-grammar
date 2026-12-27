# Proving ground — plot-grammar

Measured 2026-12-27 on ProArt (x86_64) and Thor (aarch64): test suite green and example output identical to printed precision on both.

Command: cargo run --example proving

```
validate_ok=true
svg_bytes=2791
svg_circles=21
svg_fnv1a=7f01dd9971f3b535
vega_json_bytes=2091
log_refusal=LogOfNonPositive("y")
```

Losses and limits are stated in the README limitations section and pinned by tests where they are behaviors (outlier chi2, flat extrapolation, sample-based law checking, rho->1 sampling error, minimal ticks, XY-cut geometry assumptions).
