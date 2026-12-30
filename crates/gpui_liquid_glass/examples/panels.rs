//! Glass panels over sharp, colourful tiles, so that blur and bending can be seen.
//! Drag the panel marked "drag me" around.

#[cfg(target_os = "windows")]
mod panels {
    use gpui::{
        App, Bounds, Context, Div, MouseButton, MouseDownEvent, MouseMoveEvent, Pixels, Point,
        Window, WindowBounds, WindowOptions, canvas, div, fill, hsla, point, prelude::*, px, rgb,
        size,
    };
    use gpui_liquid_glass::{PanelStyle, paint_panel};
    use gpui_platform::application;

    const TILE: f32 = 36.0;

    struct Panels {
        /// Where the draggable panel is.
        dragged: Point<Pixels>,
        /// From the panel's corner to where it was taken hold of, while it is dragged.
        grip: Option<Point<Pixels>>,
    }

    /// A box at a place in the window, filled with glass, with a label on the glass.
    fn glass(x: Pixels, y: Pixels, width: f32, height: f32, style: PanelStyle, label: &str) -> Div {
        let backdrop = canvas(
            |_, _, _| {},
            move |bounds, _, window, _| paint_panel(window, bounds, style),
        );
        div()
            .absolute()
            .left(x)
            .top(y)
            .w(px(width))
            .h(px(height))
            .flex()
            .items_center()
            .justify_center()
            .text_color(rgb(0xffffff))
            .child(backdrop.absolute().top_0().left_0().size_full())
            .child(label.to_string())
    }

    /// Rows of bright tiles with dark gaps between them.
    fn tiles() -> impl IntoElement {
        canvas(
            |_, _, _| {},
            |bounds: Bounds<Pixels>, _, window, _| {
                window.paint_quad(fill(bounds, rgb(0x101218)));
                let columns = (f32::from(bounds.size.width) / TILE) as usize + 1;
                let rows = (f32::from(bounds.size.height) / TILE) as usize + 1;
                for row in 0..rows {
                    for column in 0..columns {
                        let corner = point(px(column as f32 * TILE), px(row as f32 * TILE));
                        let hue = ((column * 3 + row * 5) % 24) as f32 / 24.0;
                        let tile = Bounds::new(
                            bounds.origin + corner,
                            size(px(TILE - 6.0), px(TILE - 6.0)),
                        );
                        window.paint_quad(fill(tile, hsla(hue, 0.85, 0.55, 1.0)));
                    }
                }
            },
        )
        .size_full()
    }

    impl Render for Panels {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let turned = PanelStyle {
                turn: -0.12,
                ..PanelStyle::new(24.0, 6.0)
            };
            let dragged = glass(
                self.dragged.x,
                self.dragged.y,
                180.0,
                180.0,
                PanelStyle::lens(90.0),
                "drag me",
            )
            .id("dragged")
            .cursor_pointer()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, _, _| {
                    this.grip = Some(event.position - this.dragged);
                }),
            );

            div()
                .size_full()
                .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _, cx| {
                    if event.pressed_button != Some(MouseButton::Left) {
                        this.grip = None;
                    } else if let Some(grip) = this.grip {
                        this.dragged = event.position - grip;
                        cx.notify();
                    }
                }))
                .child(tiles())
                .child(glass(
                    px(40.0),
                    px(40.0),
                    300.0,
                    200.0,
                    PanelStyle::new(24.0, 14.0),
                    "new",
                ))
                .child(glass(
                    px(60.0),
                    px(60.0),
                    120.0,
                    60.0,
                    PanelStyle::card(14.0),
                    "card",
                ))
                .child(glass(
                    px(380.0),
                    px(40.0),
                    280.0,
                    120.0,
                    PanelStyle::well(14.0),
                    "well",
                ))
                .child(glass(
                    px(380.0),
                    px(190.0),
                    160.0,
                    44.0,
                    PanelStyle::control(22.0, [0.2, 0.5, 1.0, 0.35]),
                    "control",
                ))
                .child(glass(px(60.0), px(300.0), 280.0, 160.0, turned, "turned"))
                .child(dragged)
        }
    }

    pub fn run() {
        gpui_liquid_glass::install();
        application().run(|cx: &mut App| {
            let bounds = Bounds::centered(None, size(px(720.0), px(520.0)), cx);
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    ..Default::default()
                },
                |_, cx| {
                    cx.new(|_| Panels {
                        dragged: point(px(440.0), px(280.0)),
                        grip: None,
                    })
                },
            )
            .detach_and_log_err(cx);
            cx.activate(true);
        });
    }
}

fn main() {
    #[cfg(target_os = "windows")]
    panels::run();
    #[cfg(not(target_os = "windows"))]
    eprintln!("gpui_liquid_glass works on Windows only");
}
