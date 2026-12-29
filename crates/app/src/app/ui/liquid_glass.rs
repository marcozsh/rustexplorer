use super::super::*;

/// Fixed width of the slider tracks inside the Settings page section.
const GLASS_SLIDER_TRACK_WIDTH: f32 = 506.0;
const GLASS_SLIDER_THUMB_WIDTH: f32 = 14.0;

impl FinderView {
    pub(crate) fn render_glass_slider(
        &self,
        id: &'static str,
        slider: GlassSlider,
        label: String,
        value_text: String,
        theme: &ArchDarkTheme,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let fraction = self.glass_slider_fraction(slider).clamp(0.0, 1.0);
        let thumb_left = fraction * (GLASS_SLIDER_TRACK_WIDTH - GLASS_SLIDER_THUMB_WIDTH);
        let slot = self.liquid_color_slot.min(3);
        let color = self.liquid_glass_settings.colors[slot];
        let track_bg: gpui::Background = match slider {
            GlassSlider::Red => {
                let low = ((color[1] as u32) << 16) | ((color[2] as u32) << 8);
                let high = 0xff0000 | low;
                gpui::linear_gradient(
                    90.,
                    gpui::linear_color_stop(gpui::rgb(low), 0.0),
                    gpui::linear_color_stop(gpui::rgb(high), 1.0),
                )
            }
            GlassSlider::Green => {
                let low = ((color[0] as u32) << 16) | ((color[2] as u32) << 8);
                let high = low | 0x00ff00;
                gpui::linear_gradient(
                    90.,
                    gpui::linear_color_stop(gpui::rgb(low), 0.0),
                    gpui::linear_color_stop(gpui::rgb(high), 1.0),
                )
            }
            GlassSlider::Blue => {
                let low = ((color[0] as u32) << 16) | ((color[1] as u32) << 8);
                let high = low | 0x0000ff;
                gpui::linear_gradient(
                    90.,
                    gpui::linear_color_stop(gpui::rgb(low), 0.0),
                    gpui::linear_color_stop(gpui::rgb(high), 1.0),
                )
            }
            GlassSlider::Intensity => gpui::linear_gradient(
                90.,
                gpui::linear_color_stop(gpui::rgba(0xffffff22), 0.0),
                gpui::linear_color_stop(gpui::rgba(0xffffffdd), 1.0),
            ),
        };
        let bounds_slot = std::rc::Rc::clone(&self.glass_slider_track_bounds[slider.index()]);
        let canvas_slot = std::rc::Rc::clone(&bounds_slot);
        let drag_slot = bounds_slot;
        div()
            .flex()
            .items_center()
            .gap_2()
            .child(
                div()
                    .w(px(100.))
                    .flex_shrink_0()
                    .text_xs()
                    .text_color(theme.text_secondary)
                    .child(label),
            )
            .child(
                div()
                    .id(gpui::ElementId::Name(id.into()))
                    .relative()
                    .w(px(GLASS_SLIDER_TRACK_WIDTH))
                    .h(px(22.))
                    .flex_shrink_0()
                    .cursor_pointer()
                    .on_mouse_down(
                        gpui::MouseButton::Left,
                        cx.listener(move |this, event: &gpui::MouseDownEvent, window, cx| {
                            window.focus(&this.focus_handle);
                            cx.stop_propagation();
                            this.begin_glass_slider_drag(slider, event.position, &drag_slot, cx);
                        }),
                    )
                    .on_mouse_down(gpui::MouseButton::Right, |_, _, cx| {
                        cx.stop_propagation();
                    })
                    .child(
                        div()
                            .absolute()
                            .left_0()
                            .right_0()
                            .top(px(8.))
                            .h(px(6.))
                            .rounded(px(3.))
                            .bg(track_bg),
                    )
                    .child(
                        div()
                            .absolute()
                            .top(px(2.))
                            .left(px(thumb_left))
                            .w(px(GLASS_SLIDER_THUMB_WIDTH))
                            .h(px(18.))
                            .rounded(px(9.))
                            .bg(theme.chrome_text)
                            .border_1()
                            .border_color(theme.accent_bright),
                    )
                    .child(
                        gpui::canvas(
                            move |bounds, _window, _cx| {
                                *canvas_slot.borrow_mut() = Some(bounds);
                            },
                            |_bounds, _state, _window, _cx| {},
                        )
                        .absolute()
                        .top_0()
                        .left_0()
                        .w_full()
                        .h_full(),
                    ),
            )
            .child(
                div()
                    .w(px(42.))
                    .flex_shrink_0()
                    .text_xs()
                    .text_color(theme.text_secondary)
                    .child(value_text),
            )
            .into_any_element()
    }

    /// Layered static liquid backdrop (procedural color field + soft glass
    /// glows) rendered behind the UI only while Liquid Glass mode is enabled.
    pub(crate) fn render_liquid_glass_background(
        &mut self,
        window: &Window,
    ) -> Option<gpui::AnyElement> {
        if self.window_effect != WindowEffect::LiquidGlass {
            return None;
        }
        let dark = self.resolved_theme == ResolvedTheme::Dark;
        let colors = self.liquid_glass_settings.colors;
        let needs_backdrop = self
            .liquid_glass_backdrop
            .as_ref()
            .map_or(true, |(theme, _)| *theme != self.resolved_theme);
        if needs_backdrop {
            let image = crate::liquid_glass::backdrop_image(dark, colors);
            if let Some((_, old)) = self
                .liquid_glass_backdrop
                .replace((self.resolved_theme, image))
            {
                self.pending_drop_images.push(old);
            }
        }
        let glow_colors = [colors[0], colors[1], colors[2]];
        let needs_glows = self
            .liquid_glass_glows
            .as_ref()
            .map_or(true, |(cached, _)| *cached != glow_colors);
        if needs_glows {
            let glows = glow_colors
                .iter()
                .map(|color| crate::liquid_glass::glow_image(*color))
                .collect::<Vec<_>>();
            if let Some((_, old)) = self.liquid_glass_glows.replace((glow_colors, glows)) {
                self.pending_drop_images.extend(old);
            }
        }
        let backdrop = self.liquid_glass_backdrop.as_ref()?.1.clone();
        let glows = self.liquid_glass_glows.as_ref()?.1.clone();
        let viewport = window.viewport_size();
        let width = viewport.width / px(1.);
        let height = viewport.height / px(1.);
        let glow_size = (width.max(height) * 0.60).clamp(360.0, 760.0);
        let positions = [
            (
                width * 0.66 - glow_size * 0.5,
                height * 0.22 - glow_size * 0.35,
            ),
            (
                width * 0.234 - glow_size * 0.5,
                height * 0.64 - glow_size * 0.4,
            ),
            (
                width * 0.581 - glow_size * 0.5,
                height * 0.516 - glow_size * 0.4,
            ),
        ];
        let intensity = (self.liquid_glass_settings.intensity / 100.0).clamp(0.0, 1.0);
        let backdrop_opacity = if dark { intensity } else { intensity * 0.64 };
        let glow_opacity = if dark {
            intensity * 0.61
        } else {
            intensity * 0.42
        };
        let mut layer = div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .overflow_hidden()
            .child(
                img(backdrop)
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .object_fit(ObjectFit::Cover)
                    .opacity(backdrop_opacity),
            );
        for (index, glow) in glows.into_iter().enumerate() {
            let (x, y) = positions[index];
            layer = layer.child(
                img(glow)
                    .absolute()
                    .left(px(x))
                    .top(px(y))
                    .w(px(glow_size))
                    .h(px(glow_size))
                    .opacity(glow_opacity),
            );
        }
        // Soft glass sheen near the top edge.
        layer = layer.child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .right_0()
                .h(px((height * 0.42).max(120.0)))
                .bg(gpui::linear_gradient(
                    180.,
                    gpui::linear_color_stop(gpui::rgba(0xffffff26), 0.0),
                    gpui::linear_color_stop(gpui::rgba(0xffffff00), 1.0),
                )),
        );
        Some(layer.into_any_element())
    }
}
