//! A grammar of graphics: layered plot specs that validate, emit
//! Vega-Lite JSON, and render deterministic SVG.
//!
//! ggplot2/Vega-Lite (TRENDING-SCOUT #21) separate *what* a plot means
//! (marks, encodings, scales) from *how* it is drawn. This zero-dependency
//! core keeps that separation and adds the honesty layer: specs are
//! validated with named refusals (a log scale over non-positive data is
//! rejected, not silently clipped), uncertainty is a first-class mark
//! (error band), and the SVG renderer is deterministic — same spec, same
//! bytes, any machine — so figures can be diffed and checksummed.
//!
//! ```
//! use plot_grammar::{Layer, Mark, Plot, Scale};
//! let plot = Plot::new("demo")
//!     .layer(Layer::new(Mark::Point, vec![(0.0, 1.0), (1.0, 3.0), (2.0, 2.0)]))
//!     .x_scale(Scale::Linear);
//! assert!(plot.validate().is_ok());
//! assert!(plot.to_svg(400, 300).contains("<circle"));
//! assert!(plot.to_vega_lite_json().contains("\"mark\":\"point\""));
//! ```
#![forbid(unsafe_code)]

/// Geometric mark for a layer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    /// Scatter points.
    Point,
    /// Polyline through points in order.
    Line,
    /// Vertical bars from y=0 (or axis minimum).
    Bar,
    /// Uncertainty band: points are (x, center), `errors` gives +/- half-width.
    ErrorBand,
}

impl Mark {
    fn vega_name(&self) -> &'static str {
        match self {
            Mark::Point => "point",
            Mark::Line => "line",
            Mark::Bar => "bar",
            Mark::ErrorBand => "errorband",
        }
    }
}

/// Axis scale.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scale {
    /// Linear scale.
    Linear,
    /// Base-10 log scale. Requires strictly positive data on that axis.
    Log10,
}

/// One layer: a mark over (x, y) data, optional error half-widths.
#[derive(Clone, Debug)]
pub struct Layer {
    /// The mark.
    pub mark: Mark,
    /// Data points (x, y).
    pub points: Vec<(f64, f64)>,
    /// Per-point error half-widths (ErrorBand only; same length as points).
    pub errors: Vec<f64>,
    /// Stroke/fill color (CSS color string, passed through escaped).
    pub color: String,
}

impl Layer {
    /// New layer with default color.
    pub fn new(mark: Mark, points: Vec<(f64, f64)>) -> Self {
        Self {
            mark,
            points,
            errors: Vec::new(),
            color: "#3366cc".to_string(),
        }
    }
    /// Attach error half-widths (for [`Mark::ErrorBand`]).
    pub fn with_errors(mut self, errors: Vec<f64>) -> Self {
        self.errors = errors;
        self
    }
    /// Set the layer color.
    pub fn with_color(mut self, color: &str) -> Self {
        self.color = color.to_string();
        self
    }
}

/// Why a spec was refused. Named, so callers can match on the reason
/// instead of parsing a message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SpecError {
    /// No layers.
    EmptyPlot,
    /// A layer has no points.
    EmptyLayer(usize),
    /// Non-finite coordinate in layer.
    NonFinite(usize),
    /// Log scale over non-positive data on the named axis ("x" or "y").
    LogOfNonPositive(&'static str),
    /// ErrorBand layer without matching error half-widths.
    ErrorLengthMismatch(usize),
    /// Negative error half-width.
    NegativeError(usize),
}

/// A layered plot specification.
#[derive(Clone, Debug)]
pub struct Plot {
    /// Plot title.
    pub title: String,
    /// Layers, drawn in order.
    pub layers: Vec<Layer>,
    /// X axis scale.
    pub x_scale: Scale,
    /// Y axis scale.
    pub y_scale: Scale,
    /// X axis label.
    pub x_label: String,
    /// Y axis label.
    pub y_label: String,
}

impl Plot {
    /// New empty plot with linear scales.
    pub fn new(title: &str) -> Self {
        Self {
            title: title.to_string(),
            layers: Vec::new(),
            x_scale: Scale::Linear,
            y_scale: Scale::Linear,
            x_label: String::new(),
            y_label: String::new(),
        }
    }
    /// Add a layer (builder style).
    pub fn layer(mut self, layer: Layer) -> Self {
        self.layers.push(layer);
        self
    }
    /// Set x scale (builder style).
    pub fn x_scale(mut self, scale: Scale) -> Self {
        self.x_scale = scale;
        self
    }
    /// Set y scale (builder style).
    pub fn y_scale(mut self, scale: Scale) -> Self {
        self.y_scale = scale;
        self
    }
    /// Set axis labels (builder style).
    pub fn labels(mut self, x: &str, y: &str) -> Self {
        self.x_label = x.to_string();
        self.y_label = y.to_string();
        self
    }

    /// Validate the spec. Rendering an invalid spec still works
    /// (best-effort) but validation is where the refusals live:
    /// log-of-non-positive, empty layers, non-finite data, and
    /// error-band shape errors are all caught here by name.
    pub fn validate(&self) -> Result<(), SpecError> {
        if self.layers.is_empty() {
            return Err(SpecError::EmptyPlot);
        }
        for (i, layer) in self.layers.iter().enumerate() {
            if layer.points.is_empty() {
                return Err(SpecError::EmptyLayer(i));
            }
            if layer
                .points
                .iter()
                .any(|(x, y)| !x.is_finite() || !y.is_finite())
            {
                return Err(SpecError::NonFinite(i));
            }
            if self.x_scale == Scale::Log10 && layer.points.iter().any(|(x, _)| *x <= 0.0) {
                return Err(SpecError::LogOfNonPositive("x"));
            }
            if self.y_scale == Scale::Log10 && layer.points.iter().any(|(_, y)| *y <= 0.0) {
                return Err(SpecError::LogOfNonPositive("y"));
            }
            if layer.mark == Mark::ErrorBand {
                if layer.errors.len() != layer.points.len() {
                    return Err(SpecError::ErrorLengthMismatch(i));
                }
                if layer.errors.iter().any(|e| *e < 0.0 || !e.is_finite()) {
                    return Err(SpecError::NegativeError(i));
                }
            }
        }
        Ok(())
    }

    fn domain(&self) -> (f64, f64, f64, f64) {
        let (mut x0, mut x1, mut y0, mut y1) = (
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::INFINITY,
            f64::NEG_INFINITY,
        );
        for layer in &self.layers {
            for (i, (x, y)) in layer.points.iter().enumerate() {
                x0 = x0.min(*x);
                x1 = x1.max(*x);
                let e = layer.errors.get(i).copied().unwrap_or(0.0);
                y0 = y0.min(y - e);
                y1 = y1.max(y + e);
            }
        }
        if x0 == x1 {
            x1 = x0 + 1.0;
        }
        if y0 == y1 {
            y1 = y0 + 1.0;
        }
        (x0, x1, y0, y1)
    }

    /// Emit a Vega-Lite v5 JSON spec (layered). Data is inlined as
    /// `values`. This is an export format for the Vega ecosystem, not a
    /// claim of full Vega-Lite coverage: marks/scales/labels only.
    pub fn to_vega_lite_json(&self) -> String {
        let mut layers = String::new();
        for (i, layer) in self.layers.iter().enumerate() {
            if i > 0 {
                layers.push(',');
            }
            let mut values = String::new();
            for (j, (x, y)) in layer.points.iter().enumerate() {
                if j > 0 {
                    values.push(',');
                }
                match layer.errors.get(j) {
                    Some(e) => values.push_str(&format!(
                        "{{\"x\":{},\"y\":{},\"y0\":{},\"y1\":{}}}",
                        fmt_num(*x),
                        fmt_num(*y),
                        fmt_num(y - e),
                        fmt_num(y + e)
                    )),
                    None => {
                        values.push_str(&format!("{{\"x\":{},\"y\":{}}}", fmt_num(*x), fmt_num(*y)))
                    }
                }
            }
            let y_enc = if layer.mark == Mark::ErrorBand {
                "\"y\":{\"field\":\"y0\",\"type\":\"quantitative\"},\"y2\":{\"field\":\"y1\"}"
                    .to_string()
            } else {
                format!(
                    "\"y\":{{\"field\":\"y\",\"type\":\"quantitative\",\"scale\":{{\"type\":\"{}\"}}}}",
                    if self.y_scale == Scale::Log10 { "log" } else { "linear" }
                )
            };
            layers.push_str(&format!(
                "{{\"mark\":\"{}\",\"data\":{{\"values\":[{}]}},\"encoding\":{{\"x\":{{\"field\":\"x\",\"type\":\"quantitative\",\"scale\":{{\"type\":\"{}\"}}}} ,{}}}}}",
                layer.mark.vega_name(),
                values,
                if self.x_scale == Scale::Log10 { "log" } else { "linear" },
                y_enc
            ));
        }
        format!(
            "{{\"$schema\":\"https://vega.github.io/schema/vega-lite/v5.json\",\"title\":\"{}\",\"layer\":[{}]}}",
            escape_json(&self.title),
            layers
        )
    }

    /// Render deterministic SVG at the given pixel size. Same spec and
    /// size => same bytes (fixed margins, fixed float formatting), so
    /// figures can be checksummed in tests and diffed in review.
    pub fn to_svg(&self, width: u32, height: u32) -> String {
        let (x0, x1, y0, y1) = self.domain();
        let (ml, mr, mt, mb) = (50.0f64, 10.0f64, 30.0f64, 40.0f64);
        let (w, h) = (width as f64, height as f64);
        let tx = |x: f64| -> f64 {
            let t = match self.x_scale {
                Scale::Linear => (x - x0) / (x1 - x0),
                Scale::Log10 => {
                    (x.max(1e-300).log10() - x0.max(1e-300).log10())
                        / (x1.max(1e-300).log10() - x0.max(1e-300).log10())
                }
            };
            ml + t * (w - ml - mr)
        };
        let ty = |y: f64| -> f64 {
            let t = match self.y_scale {
                Scale::Linear => (y - y0) / (y1 - y0),
                Scale::Log10 => {
                    (y.max(1e-300).log10() - y0.max(1e-300).log10())
                        / (y1.max(1e-300).log10() - y0.max(1e-300).log10())
                }
            };
            h - mb - t * (h - mt - mb)
        };
        let mut s = String::new();
        s.push_str(&format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\" viewBox=\"0 0 {width} {height}\">\n"
        ));
        s.push_str(&format!(
            "<rect width=\"{width}\" height=\"{height}\" fill=\"white\"/>\n"
        ));
        s.push_str(&format!(
            "<text x=\"{:.1}\" y=\"18\" font-size=\"13\" text-anchor=\"middle\">{}</text>\n",
            w / 2.0,
            escape_xml(&self.title)
        ));
        // Axes + domain labels (min/max only: honest ticks, no fake precision).
        s.push_str(&format!(
            "<line x1=\"{ml}\" y1=\"{}\" x2=\"{ml}\" y2=\"{mt}\" stroke=\"black\"/>\n",
            h - mb
        ));
        s.push_str(&format!(
            "<line x1=\"{ml}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" stroke=\"black\"/>\n",
            h - mb,
            w - mr,
            h - mb
        ));
        s.push_str(&format!(
            "<text x=\"{ml}\" y=\"{}\" font-size=\"10\">{}</text>\n",
            h - mb + 14.0,
            fmt_num(x0)
        ));
        s.push_str(&format!(
            "<text x=\"{}\" y=\"{}\" font-size=\"10\" text-anchor=\"end\">{}</text>\n",
            w - mr,
            h - mb + 14.0,
            fmt_num(x1)
        ));
        s.push_str(&format!(
            "<text x=\"4\" y=\"{}\" font-size=\"10\">{}</text>\n",
            ty(y1) + 3.0,
            fmt_num(y1)
        ));
        s.push_str(&format!(
            "<text x=\"4\" y=\"{}\" font-size=\"10\">{}</text>\n",
            ty(y0) + 3.0,
            fmt_num(y0)
        ));
        if !self.x_label.is_empty() {
            s.push_str(&format!(
                "<text x=\"{:.1}\" y=\"{}\" font-size=\"11\" text-anchor=\"middle\">{}</text>\n",
                w / 2.0,
                h - 4.0,
                escape_xml(&self.x_label)
            ));
        }
        for layer in &self.layers {
            let color = escape_xml(&layer.color);
            match layer.mark {
                Mark::Point => {
                    for (x, y) in &layer.points {
                        s.push_str(&format!(
                            "<circle cx=\"{:.2}\" cy=\"{:.2}\" r=\"3\" fill=\"{color}\"/>\n",
                            tx(*x),
                            ty(*y)
                        ));
                    }
                }
                Mark::Line => {
                    let pts: Vec<String> = layer
                        .points
                        .iter()
                        .map(|(x, y)| format!("{:.2},{:.2}", tx(*x), ty(*y)))
                        .collect();
                    s.push_str(&format!(
                        "<polyline points=\"{}\" fill=\"none\" stroke=\"{color}\" stroke-width=\"2\"/>\n",
                        pts.join(" ")
                    ));
                }
                Mark::Bar => {
                    let n = layer.points.len().max(1) as f64;
                    let bw = ((w - ml - mr) / n * 0.7).max(1.0);
                    let base = ty(y0.max(0.0).min(y1));
                    for (x, y) in &layer.points {
                        let top = ty(*y);
                        s.push_str(&format!(
                            "<rect x=\"{:.2}\" y=\"{:.2}\" width=\"{bw:.2}\" height=\"{:.2}\" fill=\"{color}\"/>\n",
                            tx(*x) - bw / 2.0,
                            top.min(base),
                            (base - top).abs()
                        ));
                    }
                }
                Mark::ErrorBand => {
                    let mut upper: Vec<String> = Vec::new();
                    let mut lower: Vec<String> = Vec::new();
                    for (i, (x, y)) in layer.points.iter().enumerate() {
                        let e = layer.errors.get(i).copied().unwrap_or(0.0);
                        upper.push(format!("{:.2},{:.2}", tx(*x), ty(y + e)));
                        lower.push(format!("{:.2},{:.2}", tx(*x), ty(y - e)));
                    }
                    lower.reverse();
                    s.push_str(&format!(
                        "<polygon points=\"{} {}\" fill=\"{color}\" fill-opacity=\"0.25\" stroke=\"none\"/>\n",
                        upper.join(" "),
                        lower.join(" ")
                    ));
                    let pts: Vec<String> = layer
                        .points
                        .iter()
                        .map(|(x, y)| format!("{:.2},{:.2}", tx(*x), ty(*y)))
                        .collect();
                    s.push_str(&format!(
                        "<polyline points=\"{}\" fill=\"none\" stroke=\"{color}\" stroke-width=\"2\"/>\n",
                        pts.join(" ")
                    ));
                }
            }
        }
        s.push_str("</svg>\n");
        s
    }
}

fn fmt_num(v: f64) -> String {
    if v == v.trunc() && v.abs() < 1e15 {
        format!("{}", v as i64)
    } else {
        format!("{v:.6}")
    }
}

fn escape_json(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn escape_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn demo() -> Plot {
        Plot::new("y = x^2 <test>")
            .layer(
                Layer::new(
                    Mark::ErrorBand,
                    (0..=10).map(|i| (i as f64, (i * i) as f64)).collect(),
                )
                .with_errors(vec![2.0; 11]),
            )
            .layer(Layer::new(Mark::Point, vec![(0.0, 0.0), (10.0, 100.0)]))
            .labels("x", "y")
    }

    #[test]
    fn svg_deterministic_and_escaped() {
        let a = demo().to_svg(640, 480);
        let b = demo().to_svg(640, 480);
        assert_eq!(a, b);
        assert!(a.contains("&lt;test&gt;"));
        assert!(a.contains("<polygon"));
        assert!(a.contains("<circle"));
    }

    #[test]
    fn vega_json_shape() {
        let j = demo().to_vega_lite_json();
        assert!(j.contains("\"mark\":\"errorband\""));
        assert!(j.contains("\"y2\""));
        assert!(j.contains("vega-lite/v5"));
    }

    #[test]
    fn log_scale_refusal_is_named() {
        let plot = Plot::new("bad")
            .layer(Layer::new(Mark::Point, vec![(0.0, 1.0), (1.0, 2.0)]))
            .x_scale(Scale::Log10);
        assert_eq!(plot.validate(), Err(SpecError::LogOfNonPositive("x")));
        let ok = Plot::new("ok")
            .layer(Layer::new(Mark::Point, vec![(0.1, 1.0), (10.0, 2.0)]))
            .x_scale(Scale::Log10);
        assert!(ok.validate().is_ok());
    }

    #[test]
    fn error_band_shape_checked() {
        let plot = Plot::new("bad").layer(
            Layer::new(Mark::ErrorBand, vec![(0.0, 1.0), (1.0, 2.0)]).with_errors(vec![0.5]),
        );
        assert_eq!(plot.validate(), Err(SpecError::ErrorLengthMismatch(0)));
    }

    #[test]
    fn empty_and_nonfinite_refused() {
        assert_eq!(Plot::new("e").validate(), Err(SpecError::EmptyPlot));
        let plot = Plot::new("n").layer(Layer::new(Mark::Line, vec![(0.0, f64::NAN)]));
        assert_eq!(plot.validate(), Err(SpecError::NonFinite(0)));
    }
}
