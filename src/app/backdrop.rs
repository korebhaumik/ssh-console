//! One in-memory framebuffer capture per modal session; never reads or writes files.
use eframe::egui::{self, ColorImage, Rect, TextureHandle};

#[derive(Debug, PartialEq)]
struct Capture(u64);

#[derive(Default)]
pub(super) struct Backdrop {
    generation: u64,
    requested_at: Option<f64>,
    texture: Option<TextureHandle>,
}

impl Backdrop {
    pub(super) fn clear(&mut self) {
        self.requested_at = None;
        self.texture = None;
    }

    /// Returns false only while capturing the unobstructed workspace. A missing
    /// renderer reply falls back to the normal dim backdrop after 150ms.
    pub(super) fn show(&mut self, ctx: &egui::Context) -> bool {
        let rect = ctx.content_rect();
        let now = ctx.input(|input| input.time);
        if self.requested_at.is_none() {
            self.generation = self.generation.wrapping_add(1);
            self.requested_at = Some(now);
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::new(
                Capture(self.generation),
            )));
        }
        let captured = ctx.input(|input| {
            input.events.iter().find_map(|event| {
                if let egui::Event::Screenshot {
                    user_data, image, ..
                } = event
                    && user_data.data.as_ref()?.downcast_ref::<Capture>()
                        == Some(&Capture(self.generation))
                {
                    Some(image.clone())
                } else {
                    None
                }
            })
        });
        if let Some(image) = captured {
            self.texture = Some(ctx.load_texture(
                "container-backdrop",
                blur(&image, rect.width()),
                egui::TextureOptions::LINEAR,
            ));
        }
        if let Some(texture) = &self.texture {
            // Stretch on resize; never capture the modal into its own backdrop.
            ctx.layer_painter(egui::LayerId::new(
                egui::Order::Middle,
                egui::Id::new("container-backdrop"),
            ))
            .image(
                texture.id(),
                rect,
                Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)),
                egui::Color32::WHITE,
            );
            true
        } else {
            let ready = cfg!(test) || now - self.requested_at.unwrap_or(now) >= 0.15;
            if !ready {
                ctx.request_repaint();
            }
            ready
        }
    }
}

fn blur(source: &ColorImage, logical_width: f32) -> ColorImage {
    // Half logical resolution is enough for a 2px backdrop blur. Bound GPU and
    // CPU work independently of Retina scale and large external monitors.
    let width = ((logical_width * 0.5) as u32).clamp(1, 960);
    let height = ((source.height() as f64 * width as f64 / source.width().max(1) as f64) as u32)
        .clamp(1, 960);
    if source.size.contains(&0) {
        return ColorImage::filled([1, 1], egui::Color32::BLACK);
    }
    // Read the existing framebuffer directly instead of copying a second full
    // Retina-sized RGBA buffer. Triangle filtering and the blur remain identical.
    let image = Framebuffer(source);
    let small =
        image::imageops::resize(&image, width, height, image::imageops::FilterType::Triangle);
    let blurred = image::imageops::blur(
        &small,
        (2.0 * width as f32 / logical_width.max(1.0)).max(0.5),
    );
    ColorImage::from_rgba_unmultiplied([width as usize, height as usize], blurred.as_raw())
}

struct Framebuffer<'a>(&'a ColorImage);
impl image::GenericImageView for Framebuffer<'_> {
    type Pixel = image::Rgba<u8>;
    fn dimensions(&self) -> (u32, u32) {
        (self.0.width() as u32, self.0.height() as u32)
    }
    fn get_pixel(&self, x: u32, y: u32) -> Self::Pixel {
        image::Rgba(self.0[(x as usize, y as usize)].to_array())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn borrowed_framebuffer_preserves_the_previous_blur_pixels() {
        let pixels = (0..96 * 60)
            .map(|i| {
                egui::Color32::from_rgb(
                    (i % 256) as u8,
                    ((i / 7) % 256) as u8,
                    ((i / 13) % 256) as u8,
                )
            })
            .collect();
        let source = ColorImage::new([96, 60], pixels);
        let raw = source
            .pixels
            .iter()
            .flat_map(|pixel| pixel.to_array())
            .collect();
        let original = image::RgbaImage::from_raw(96, 60, raw).unwrap();
        let small =
            image::imageops::resize(&original, 24, 15, image::imageops::FilterType::Triangle);
        let expected = image::imageops::blur(&small, 1.0);
        let actual = blur(&source, 48.0);
        assert_eq!(
            actual,
            ColorImage::from_rgba_unmultiplied([24, 15], expected.as_raw())
        );
    }

    #[test]
    fn backdrop_blurs_at_bounded_logical_resolution() {
        let mut source = ColorImage::filled([2560, 1600], egui::Color32::BLACK);
        for row in source.pixels.chunks_mut(2560) {
            row[1280..].fill(egui::Color32::WHITE);
        }
        let blurred = blur(&source, 1280.0);
        assert_eq!(blurred.size, [640, 400]);
        assert!(blurred[(319, 200)].r() > 0);
        assert!(blurred[(320, 200)].r() < 255);
        assert_eq!(blurred[(0, 200)], egui::Color32::BLACK);
    }

    #[test]
    fn capture_is_cached_across_resize_and_released_on_close() {
        let ctx = egui::Context::default();
        let mut backdrop = Backdrop::default();
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            backdrop.show(ctx);
        });
        let generation = backdrop.generation;
        let input = egui::RawInput {
            events: vec![egui::Event::Screenshot {
                viewport_id: egui::ViewportId::ROOT,
                user_data: egui::UserData::new(Capture(generation)),
                image: std::sync::Arc::new(ColorImage::filled([2, 2], egui::Color32::WHITE)),
            }],
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| {
            assert!(backdrop.show(ctx));
        });
        let texture = backdrop.texture.as_ref().unwrap().id();
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(760.0, 580.0),
            )),
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| {
            assert!(backdrop.show(ctx));
        });
        assert_eq!(backdrop.texture.as_ref().unwrap().id(), texture);
        assert_eq!(backdrop.generation, generation);
        backdrop.clear();
        assert!(backdrop.texture.is_none());
        assert!(backdrop.requested_at.is_none());
    }

    #[test]
    fn closed_modal_rejects_late_captures_from_a_previous_session() {
        let ctx = egui::Context::default();
        let mut backdrop = Backdrop::default();
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            backdrop.show(ctx);
        });
        let previous = backdrop.generation;
        backdrop.clear();
        let input = egui::RawInput {
            events: vec![egui::Event::Screenshot {
                viewport_id: egui::ViewportId::ROOT,
                user_data: egui::UserData::new(Capture(previous)),
                image: std::sync::Arc::new(ColorImage::filled([2, 2], egui::Color32::WHITE)),
            }],
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| {
            backdrop.show(ctx);
        });
        assert!(backdrop.texture.is_none());
        assert_ne!(backdrop.generation, previous);
    }
}
