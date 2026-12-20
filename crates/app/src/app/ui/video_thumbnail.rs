use super::super::*;

/// Render a video poster frame with the associated player icon overlaid in the
/// bottom-right corner, matching Windows Explorer's video thumbnails.
///
/// Larger thumbnails (grid view) add Explorer's light filmstrip frame with
/// sprocket holes on both sides; small list-view thumbnails stay compact.
pub(crate) fn video_thumbnail_visual(
    thumbnail: Arc<RenderImage>,
    app_icon: Option<Arc<RenderImage>>,
    size: f32,
) -> gpui::AnyElement {
    let overlay_size = (size * 0.32).clamp(8.0, 30.0);
    let inset = (size * 0.035).max(1.0).min(4.0);

    let icon_overlay = move |root: gpui::Div| {
        root.when_some(app_icon, |this, icon| {
            this.child(
                div()
                    .absolute()
                    .right(px(inset))
                    .bottom(px(inset))
                    .w(px(overlay_size))
                    .h(px(overlay_size))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(img(icon).size_full().object_fit(ObjectFit::Contain)),
            )
        })
    };

    if size < 36.0 {
        return icon_overlay(
            div()
                .relative()
                .w(px(size))
                .h(px(size))
                .flex_shrink_0()
                .child(
                    div()
                        .w_full()
                        .h_full()
                        .rounded(px(3.))
                        .overflow_hidden()
                        .child(img(thumbnail).size_full().object_fit(ObjectFit::Cover)),
                ),
        )
        .into_any_element();
    }

    let frame_radius = (size * 0.055).clamp(3.0, 6.0);
    let side = (size * 0.13).max(5.0);
    let pad = (size * 0.08).max(3.0);
    let hole_w = (side * 0.58).max(2.0);
    let hole_h = (hole_w * 1.15).max(2.0);
    let hole_radius = (hole_w * 0.28).clamp(1.0, 2.5);
    let hole_color = gpui::rgba(0x18181CFF);

    let holes = |hole_w: f32, hole_h: f32, radius: f32, color: gpui::Rgba| {
        (0..4).map(move |_| {
            div()
                .w(px(hole_w))
                .h(px(hole_h))
                .rounded(px(radius))
                .bg(color)
        })
    };

    let strip = |left: bool| {
        let mut base = div()
            .absolute()
            .top(px(pad))
            .bottom(px(pad))
            .w(px(side))
            .flex()
            .flex_col()
            .items_center()
            .justify_between()
            .children(holes(hole_w, hole_h, hole_radius, hole_color));
        if left {
            base = base.left_0();
        } else {
            base = base.right_0();
        }
        base
    };

    let frame = div()
        .absolute()
        .top_0()
        .left_0()
        .w(px(size))
        .h(px(size))
        .rounded(px(frame_radius))
        .overflow_hidden()
        .bg(gpui::rgba(0xF4F4F6FF))
        .child(strip(true))
        .child(strip(false))
        .child(
            div()
                .absolute()
                .top(px(pad))
                .left(px(side))
                .w(px((size - side * 2.0).max(1.0)))
                .h(px((size - pad * 2.0).max(1.0)))
                .rounded(px(1.5))
                .overflow_hidden()
                .child(img(thumbnail).size_full().object_fit(ObjectFit::Cover)),
        );

    icon_overlay(
        div()
            .relative()
            .w(px(size))
            .h(px(size))
            .flex_shrink_0()
            .child(frame),
    )
    .into_any_element()
}
