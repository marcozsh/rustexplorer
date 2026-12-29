//! Procedural assets for the Liquid Glass window effect.
//!
//! GPUI does not expose custom GPU shaders, so the liquid background is
//! generated on the CPU once and layered under translucent glass surfaces,
//! together with a few soft glow sprites that drift slowly behind the UI.

use std::sync::Arc;

use gpui::RenderImage;

fn to_render_image(rgba: image::RgbaImage) -> Arc<RenderImage> {
    let mut bgra = rgba;
    for pixel in bgra.chunks_exact_mut(4) {
        pixel.swap(0, 2);
    }
    Arc::new(RenderImage::new(vec![image::Frame::new(bgra)]))
}

fn smoothstep(edge0: f32, edge1: f32, value: f32) -> f32 {
    let t = ((value - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn hash(x: f32, y: f32) -> f32 {
    let value = (x * 12.9898 + y * 78.233).sin() * 43758.5453;
    value - value.floor()
}

/// Static flowing-color backdrop used behind all glass surfaces.
/// `dark` selects a deep twilight base, otherwise a luminous pastel one.
/// `palette` holds the four customizable accent colors.
pub(crate) fn backdrop_image(dark: bool, palette: [[u8; 3]; 4]) -> Arc<RenderImage> {
    const WIDTH: u32 = 720;
    const HEIGHT: u32 = 460;
    let mut image = image::RgbaImage::new(WIDTH, HEIGHT);

    let palette: [[f32; 3]; 4] = palette.map(|color| {
        let channels = [
            color[0] as f32 / 255.0,
            color[1] as f32 / 255.0,
            color[2] as f32 / 255.0,
        ];
        if dark {
            channels
        } else {
            // Lift custom colors toward a pastel so light mode stays airy.
            channels.map(|value| value + (1.0 - value) * 0.35)
        }
    });
    let base = if dark {
        [0.018, 0.028, 0.075]
    } else {
        [0.90, 0.94, 1.00]
    };

    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let u = (x as f32 + 0.5) / WIDTH as f32;
            let v = (y as f32 + 0.5) / HEIGHT as f32;
            let ax = (u - 0.5) * 1.58;
            let ay = (v - 0.5) * 1.0;
            let phase = 0.45f32;

            // Domain-warp the coordinates so the color blobs feel liquid.
            let wx = ax + 0.11 * (ay * 3.4 + phase).sin() + 0.045 * (ax * 5.2 - ay * 2.1).cos();
            let wy = ay + 0.095 * (ax * 3.0 - phase).cos() + 0.040 * (ay * 4.4 + ax * 1.6).sin();

            let blob = |cx: f32, cy: f32, rx: f32, ry: f32| -> f32 {
                let dx = (wx - cx) / rx;
                let dy = (wy - cy) / ry;
                (-(dx * dx + dy * dy) * 1.35).exp()
            };
            let b0 = blob(-0.58, -0.22, 0.52, 0.38);
            let b1 = blob(0.46, -0.30, 0.50, 0.40);
            let b2 = blob(0.56, 0.34, 0.55, 0.42);
            let b3 = blob(-0.32, 0.40, 0.52, 0.38);
            let b4 = blob(0.02, 0.02, 1.05, 0.78);
            let weights = [
                b0 * if dark { 1.10 } else { 0.68 },
                b1 * if dark { 0.95 } else { 0.60 },
                b2 * if dark { 1.00 } else { 0.64 },
                b3 * if dark { 0.58 } else { 0.42 },
            ];

            // Subtle broad background wave.
            let wave = 0.5 + 0.5 * (wx * 2.2 + wy * 1.8 + 0.8 * (ay * 2.6).sin()).sin();
            let base_weight = if dark { 0.34 } else { 1.35 };
            let total = base_weight + weights.iter().sum::<f32>();
            let mut color = [0.0f32; 3];
            for channel in 0..3 {
                let mut value = base[channel] * base_weight;
                for index in 0..4 {
                    value += palette[index][channel] * weights[index];
                }
                // Gentle boost from the broad wave keeps empty areas alive.
                value += palette[(channel + 1) % 4][channel] * wave * b4 * 0.10;
                color[channel] = value / total;
            }

            // Bright caustic ribbons, like light bent through moving glass.
            let ribbon_one = (0.5
                + 0.5 * (ax * 4.4 + ay * 3.1 + 1.9 * (ay * 4.0 + phase).sin()).sin())
            .powf(11.0);
            let ribbon_two = (0.5
                + 0.5 * (ax * 7.2 - ay * 5.4 + 2.3 * (ax * 3.0 - phase).cos()).sin())
            .powf(17.0);
            let caustic = ribbon_one * if dark { 0.22 } else { 0.14 }
                + ribbon_two * if dark { 0.13 } else { 0.08 };
            let rim_glow = b4 * if dark { 0.11 } else { 0.08 };
            for channel in 0..3 {
                color[channel] += caustic + rim_glow;
            }

            // Soft diagonal sheen across the surface.
            let sheen = smoothstep(0.05, 0.62, u * 0.72 + v * 0.28)
                * (1.0 - smoothstep(0.55, 1.0, u * 0.72 + v * 0.28));
            let sheen_strength = sheen * if dark { 0.085 } else { 0.12 };
            for channel in 0..3 {
                color[channel] += sheen_strength;
            }

            // Gentle vignette and fine dithering to avoid banding.
            let vignette = 1.0 - 0.20 * ((ax * ax * 0.55 + ay * ay * 0.72).min(1.0));
            let grain = (hash(x as f32, y as f32) - 0.5) * 0.022;
            let r = ((color[0] * vignette + grain).clamp(0.0, 1.0) * 255.0) as u8;
            let g = ((color[1] * vignette + grain).clamp(0.0, 1.0) * 255.0) as u8;
            let b = ((color[2] * vignette + grain).clamp(0.0, 1.0) * 255.0) as u8;
            image.put_pixel(x, y, image::Rgba([r, g, b, 255]));
        }
    }
    to_render_image(image)
}

/// Soft radial glow sprite used for the slowly drifting colored lights.
pub(crate) fn glow_image(rgb: [u8; 3]) -> Arc<RenderImage> {
    const SIZE: u32 = 192;
    let mut image = image::RgbaImage::new(SIZE, SIZE);
    for y in 0..SIZE {
        for x in 0..SIZE {
            let dx = (x as f32 + 0.5) / SIZE as f32 - 0.5;
            let dy = (y as f32 + 0.5) / SIZE as f32 - 0.5;
            let distance = ((dx * dx + dy * dy) * 2.0).sqrt();
            let falloff = (1.0 - distance).clamp(0.0, 1.0);
            let alpha = falloff.powf(2.4) * 0.85;
            image.put_pixel(
                x,
                y,
                image::Rgba([rgb[0], rgb[1], rgb[2], (alpha * 255.0) as u8]),
            );
        }
    }
    to_render_image(image)
}
