//! Where the field is on the screen: a centre in field metres and a scale
//! in pixels a metre, over a canvas rectangle in screen points. Plain maths,
//! so it is tested without a window.
//!
//! Field coordinates have y growing down, as the screen does (the
//! simulator's forward is `(cos θ, −sin θ)`), so no axis is flipped.

// Nothing here reaches the segment, so the standard maths will do
// (clippy.toml).
#![expect(clippy::disallowed_methods, reason = "drawing only")]

/// The most the view closes in, in screen points a metre. An XS scout
/// (3 m radius) is then 240 points across.
pub const MAX_SCALE: f64 = 40.0;
/// The least, as a fraction of the scale that fits the whole field.
pub const MIN_FIT_FRACTION: f64 = 0.5;
/// The fitted field leaves this fraction of the canvas as a margin.
const FIT_MARGIN: f64 = 0.03;

/// A screen-space rectangle: top-left corner and size, in points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Canvas {
    pub origin: [f64; 2],
    pub size: [f64; 2],
}

impl Canvas {
    pub fn new(origin: [f64; 2], size: [f64; 2]) -> Self {
        Self { origin, size }
    }

    fn centre(&self) -> [f64; 2] {
        [
            self.origin[0] + self.size[0] / 2.0,
            self.origin[1] + self.size[1] / 2.0,
        ]
    }
}

/// The view onto the field.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Viewport {
    /// The field point at the centre of the canvas, metres.
    pub centre: [f64; 2],
    /// Screen points a metre.
    pub scale: f64,
    pub canvas: Canvas,
    /// The field's size, metres: it bounds how far out the view can go.
    pub field: [f64; 2],
}

/// The scale at which a `field` (metres) fits the canvas with a margin.
pub fn fit_scale(field: [f64; 2], canvas: Canvas) -> f64 {
    let usable = 1.0 - 2.0 * FIT_MARGIN;
    let sx = canvas.size[0] * usable / field[0].max(1.0);
    let sy = canvas.size[1] * usable / field[1].max(1.0);
    sx.min(sy).max(1e-6)
}

impl Viewport {
    /// The whole field, centred and fitted.
    pub fn fit(field: [f64; 2], canvas: Canvas) -> Self {
        Self {
            centre: [field[0] / 2.0, field[1] / 2.0],
            scale: fit_scale(field, canvas),
            canvas,
            field,
        }
    }

    /// Centred on the midpoint of `a` and `b` (metres), close enough that
    /// both sit inside the canvas with `margin` metres to spare, and no
    /// further out than `at_least` points a metre.
    pub fn framing(
        field: [f64; 2],
        canvas: Canvas,
        a: [f64; 2],
        b: [f64; 2],
        margin: f64,
        at_least: f64,
    ) -> Self {
        let span_x = (a[0] - b[0]).abs() + 2.0 * margin;
        let span_y = (a[1] - b[1]).abs() + 2.0 * margin;
        let scale = (canvas.size[0] / span_x)
            .min(canvas.size[1] / span_y)
            .max(at_least);
        let mut v = Self {
            centre: [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0],
            scale,
            canvas,
            field,
        };
        v.scale = v.clamped(scale);
        v
    }

    /// The scales the view may take on this canvas.
    pub fn scale_range(&self) -> (f64, f64) {
        let lo = fit_scale(self.field, self.canvas) * MIN_FIT_FRACTION;
        (lo, MAX_SCALE.max(lo))
    }

    fn clamped(&self, scale: f64) -> f64 {
        let (lo, hi) = self.scale_range();
        scale.clamp(lo, hi)
    }

    /// A field point (metres) on the screen (points).
    pub fn to_screen(self, p: [f64; 2]) -> [f64; 2] {
        let c = self.canvas.centre();
        [
            c[0] + (p[0] - self.centre[0]) * self.scale,
            c[1] + (p[1] - self.centre[1]) * self.scale,
        ]
    }

    /// A screen point (points) on the field (metres).
    pub fn to_field(self, s: [f64; 2]) -> [f64; 2] {
        let c = self.canvas.centre();
        [
            self.centre[0] + (s[0] - c[0]) / self.scale,
            self.centre[1] + (s[1] - c[1]) / self.scale,
        ]
    }

    /// A length in metres, in points.
    pub fn length(&self, metres: f64) -> f64 {
        metres * self.scale
    }

    /// Moves the view with a drag of `delta` points: the field follows the
    /// pointer. The centre stays on the field.
    pub fn pan(&mut self, delta: [f64; 2]) {
        self.centre[0] = (self.centre[0] - delta[0] / self.scale).clamp(0.0, self.field[0]);
        self.centre[1] = (self.centre[1] - delta[1] / self.scale).clamp(0.0, self.field[1]);
    }

    /// Zooms by `factor` about the screen point `at`: the field point under
    /// it stays under it (unless the scale or the field's edge stops it).
    pub fn zoom_about(&mut self, at: [f64; 2], factor: f64) {
        let held = self.to_field(at);
        self.scale = self.clamped(self.scale * factor);
        let c = self.canvas.centre();
        self.centre = [
            (held[0] - (at[0] - c[0]) / self.scale).clamp(0.0, self.field[0]),
            (held[1] - (at[1] - c[1]) / self.scale).clamp(0.0, self.field[1]),
        ];
    }

    /// The same view on a resized canvas: the centre and scale are kept,
    /// within the new canvas's limits.
    pub fn on_canvas(&self, canvas: Canvas) -> Self {
        let mut v = Self { canvas, ..*self };
        v.scale = v.clamped(self.scale);
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIELD: [f64; 2] = [1400.0, 900.0];

    fn canvas() -> Canvas {
        Canvas::new([0.0, 0.0], [1600.0, 900.0])
    }

    fn close(a: [f64; 2], b: [f64; 2]) -> bool {
        (a[0] - b[0]).abs() < 1e-9 && (a[1] - b[1]).abs() < 1e-9
    }

    #[test]
    fn the_fitted_field_is_centred_and_inside_the_canvas() {
        let v = Viewport::fit(FIELD, canvas());
        // Height limits: 900 × 0.94 / 900.
        assert!((v.scale - 0.94).abs() < 1e-12);
        let tl = v.to_screen([0.0, 0.0]);
        let br = v.to_screen(FIELD);
        assert!(tl[0] > 0.0 && tl[1] > 0.0 && br[0] < 1600.0 && br[1] < 900.0);
        assert!(close(v.to_screen([700.0, 450.0]), [800.0, 450.0]));
        // docs/look.md: a scout's diameter is about 6 × min(w/1400, h/900).
        let scout = v.length(6.0);
        assert!((scout - 6.0 * (1600.0f64 / 1400.0).min(1.0)).abs() < 0.5);
    }

    #[test]
    fn screen_and_field_are_inverse() {
        let mut v = Viewport::fit(FIELD, Canvas::new([10.0, 20.0], [800.0, 600.0]));
        v.zoom_about([300.0, 200.0], 3.0);
        v.pan([40.0, -15.0]);
        for p in [[0.0, 0.0], [123.0, 456.0], [1400.0, 900.0]] {
            assert!(close(v.to_field(v.to_screen(p)), p));
        }
    }

    #[test]
    fn zoom_holds_the_point_under_the_pointer() {
        let mut v = Viewport::fit(FIELD, canvas());
        let at = [500.0, 300.0];
        let before = v.to_field(at);
        v.zoom_about(at, 4.0);
        assert!((v.scale - 3.76).abs() < 1e-12);
        assert!(close(v.to_field(at), before));
    }

    #[test]
    fn zoom_is_bounded_both_ways() {
        let mut v = Viewport::fit(FIELD, canvas());
        for _ in 0..40 {
            v.zoom_about([800.0, 450.0], 2.0);
        }
        assert_eq!(v.scale, MAX_SCALE);
        // Close enough to pick out an XS scout: 240 points across.
        assert!(v.length(6.0) >= 200.0);
        for _ in 0..80 {
            v.zoom_about([800.0, 450.0], 0.5);
        }
        assert!((v.scale - 0.47).abs() < 1e-12);
    }

    #[test]
    fn a_drag_moves_the_field_with_the_pointer_and_stays_on_it() {
        let mut v = Viewport::fit(FIELD, canvas());
        v.zoom_about([800.0, 450.0], 10.0);
        let p = [700.0, 450.0];
        let s = v.to_screen(p);
        v.pan([25.0, -10.0]);
        assert!(close(v.to_screen(p), [s[0] + 25.0, s[1] - 10.0]));
        v.pan([1e7, 1e7]);
        assert!(close(v.centre, [0.0, 0.0]));
    }

    #[test]
    fn framing_holds_both_points_with_the_margin() {
        let v = Viewport::framing(FIELD, canvas(), [600.0, 300.0], [680.0, 340.0], 20.0, 0.0);
        assert!(close(v.centre, [640.0, 320.0]));
        // 120 m wide by 80 m high: height limits, at 900 / 80.
        assert!((v.scale - 900.0 / 80.0).abs() < 1e-9);
        for p in [[580.0, 300.0], [700.0, 340.0]] {
            let s = v.to_screen(p);
            assert!(s[0] >= -1e-9 && s[0] <= 1600.0 + 1e-9);
        }
        // One point alone is still framed, capped at the closest zoom.
        let one = Viewport::framing(FIELD, canvas(), [10.0, 10.0], [10.0, 10.0], 1.0, 0.0);
        assert_eq!(one.scale, MAX_SCALE);
        // A floor on the scale.
        let far = Viewport::framing(FIELD, canvas(), [0.0, 0.0], [1400.0, 900.0], 0.0, 5.0);
        assert_eq!(far.scale, 5.0);
    }

    #[test]
    fn a_resize_keeps_the_view() {
        let mut v = Viewport::fit(FIELD, canvas());
        v.zoom_about([100.0, 100.0], 6.0);
        let w = v.on_canvas(Canvas::new([0.0, 0.0], [1000.0, 700.0]));
        assert_eq!((w.centre, w.scale), (v.centre, v.scale));
    }
}
