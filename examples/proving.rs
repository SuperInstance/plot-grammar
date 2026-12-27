use plot_grammar::{Layer, Mark, Plot, Scale};
fn main() {
    // Fit with uncertainty: measured points + error band + truth line.
    let pts: Vec<(f64, f64)> = (0..=20)
        .map(|i| {
            let x = i as f64 / 2.0;
            (x, (x * 0.8).sin() * 3.0 + x * 0.2)
        })
        .collect();
    let errs: Vec<f64> = (0..=20).map(|i| 0.2 + 0.03 * i as f64).collect();
    let plot = Plot::new("signal with uncertainty")
        .layer(Layer::new(Mark::ErrorBand, pts.clone()).with_errors(errs))
        .layer(Layer::new(Mark::Point, pts).with_color("#cc3333"))
        .labels("time (s)", "amplitude");
    println!("validate_ok={}", plot.validate().is_ok());
    let svg = plot.to_svg(800, 600);
    println!("svg_bytes={}", svg.len());
    println!("svg_circles={}", svg.matches("<circle").count());
    // FNV-1a fingerprint of the SVG bytes.
    let mut h: u64 = 0xcbf29ce484222325;
    for b in svg.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    println!("svg_fnv1a={h:016x}");
    println!("vega_json_bytes={}", plot.to_vega_lite_json().len());
    let bad = Plot::new("bad")
        .layer(Layer::new(Mark::Point, vec![(1.0, 0.0)]))
        .y_scale(Scale::Log10);
    println!("log_refusal={:?}", bad.validate().unwrap_err());
}
