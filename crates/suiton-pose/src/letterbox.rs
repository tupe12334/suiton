//! Centred letterbox between an image and the model input canvas.

/// RTMPose input width in pixels.
pub const INPUT_WIDTH: u32 = 192;
/// RTMPose input height in pixels.
pub const INPUT_HEIGHT: u32 = 256;

/// Geometry of an image scaled into a canvas, centred, with black padding.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Letterbox {
    canvas_w: f32,
    canvas_h: f32,
    scale: f32,
    offset_x: f32,
    offset_y: f32,
    content_w: f32,
    content_h: f32,
}

impl Letterbox {
    /// Fits the image inside the canvas. `zoom` below 1 leaves a margin around the image.
    pub fn new(width: u32, height: u32, canvas_w: u32, canvas_h: u32, zoom: f32) -> Self {
        let (w, h) = (width as f32, height as f32);
        let (cw, ch) = (canvas_w as f32, canvas_h as f32);
        let scale = (cw / w).min(ch / h) * zoom;
        let (content_w, content_h) = (w * scale, h * scale);
        Self {
            canvas_w: cw,
            canvas_h: ch,
            scale,
            offset_x: (cw - content_w) / 2.0,
            offset_y: (ch - content_h) / 2.0,
            content_w,
            content_h,
        }
    }

    /// Maps a canvas position, each axis in 0..1 of the canvas, to an image position in 0..1.
    pub fn canvas_to_image_norm(&self, x: f32, y: f32) -> (f32, f32) {
        (
            (x * self.canvas_w - self.offset_x) / self.content_w,
            (y * self.canvas_h - self.offset_y) / self.content_h,
        )
    }

    /// Renders the RGBA image onto the canvas as RGB floats in 0..255. Padding is 0.
    pub fn render(&self, rgba: &[u8], width: u32, height: u32) -> Vec<f32> {
        let (cw, ch) = (self.canvas_w as usize, self.canvas_h as usize);
        let (w, h) = (width as usize, height as usize);
        let mut out = vec![0.0f32; cw * ch * 3];
        for cy in 0..ch {
            let fy = cy as f32 + 0.5;
            if fy < self.offset_y || fy > self.offset_y + self.content_h {
                continue;
            }
            let sy = ((fy - self.offset_y) / self.scale - 0.5).clamp(0.0, (h - 1) as f32);
            let (y0, ty) = (sy.floor() as usize, sy - sy.floor());
            let y1 = (y0 + 1).min(h - 1);
            for cx in 0..cw {
                let fx = cx as f32 + 0.5;
                if fx < self.offset_x || fx > self.offset_x + self.content_w {
                    continue;
                }
                let sx = ((fx - self.offset_x) / self.scale - 0.5).clamp(0.0, (w - 1) as f32);
                let (x0, tx) = (sx.floor() as usize, sx - sx.floor());
                let x1 = (x0 + 1).min(w - 1);
                let px = |x: usize, y: usize, c: usize| rgba[(y * w + x) * 4 + c] as f32;
                for c in 0..3 {
                    let top = px(x0, y0, c) * (1.0 - tx) + px(x1, y0, c) * tx;
                    let bottom = px(x0, y1, c) * (1.0 - tx) + px(x1, y1, c) * tx;
                    out[(cy * cw + cx) * 3 + c] = top * (1.0 - ty) + bottom * ty;
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }

    #[test]
    fn portrait_image_fills_height_and_is_centred() {
        // 100x400 into 192x256 at zoom 1: scale 0.64, content 64x256, 64 px of side padding.
        let lb = Letterbox::new(100, 400, 192, 256, 1.0);
        let (x, _) = lb.canvas_to_image_norm(64.0 / 192.0, 0.5);
        assert!(close(x, 0.0));
        let (x, y) = lb.canvas_to_image_norm(0.5, 0.5);
        assert!(close(x, 0.5) && close(y, 0.5));
    }

    #[test]
    fn wide_image_fills_width_and_is_padded_top_and_bottom() {
        // 400x200 into 192x256 at zoom 1: scale 0.48, content 192x96, 80 px above and below.
        let lb = Letterbox::new(400, 200, 192, 256, 1.0);
        let (x, y) = lb.canvas_to_image_norm(1.0, 80.0 / 256.0);
        assert!(close(x, 1.0) && close(y, 0.0));
    }

    #[test]
    fn zoom_below_one_shrinks_content_around_centre() {
        // 1.25x padding as in the RTMPose reference: content is 0.8 of the fit size.
        let lb = Letterbox::new(192, 256, 192, 256, 0.8);
        let (x, _) = lb.canvas_to_image_norm(0.0, 0.5);
        assert!(close(x, -0.125));
    }

    #[test]
    fn render_pads_with_zero_and_keeps_colour() {
        let lb = Letterbox::new(4, 2, 8, 8, 1.0);
        let rgba = vec![200u8; 4 * 2 * 4];
        let out = lb.render(&rgba, 4, 2);
        // Canvas row 0 is padding: content is 8x4 starting at row 2.
        assert_eq!(out[0..3], [0.0, 0.0, 0.0]);
        let centre = (4 * 8 + 4) * 3;
        assert!(close(out[centre], 200.0));
    }
}
