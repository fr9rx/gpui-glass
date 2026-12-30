//! Liquid glass panels for GPUI, drawn on the graphics chip with Direct3D 11.
//!
//! A panel blurs and bends what has been painted before it, splits the colours at
//! its edge, catches light on its rim and casts a shadow. Call [`install`] before
//! the first window opens, then [`paint_panel`] while painting, for example from a
//! `canvas` element. This crate is empty on systems other than Windows.
#![cfg(target_os = "windows")]
#![deny(missing_docs)]

mod drawer;
mod gpu;

use std::sync::Arc;

use gpui::{Bounds, Pixels, Window, point, px, size};

pub use drawer::{Stats, stats};

/// Makes glass available to every window. Call it before opening one.
pub fn install() {
    gpui_renderer_d3d11::install_glass_drawer(drawer::create);
}

/// How a glass panel looks.
///
/// Start from one of the ready-made styles and change the fields you need. Lengths
/// are in logical pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PanelStyle {
    /// The radius of the rounded corners, at most half of the shorter side.
    pub corner_radius: f32,
    /// How far the background behind the panel is blurred.
    pub blur: f32,
    /// How solid the whole panel is, from 0 to 1. A panel at 0 is not painted.
    pub opacity: f32,
    /// Multiplies every length of the style. It does not resize the panel: to grow
    /// a panel, scale its bounds too. A panel at 0 is not painted.
    pub scale: f32,
    /// The colour mixed into the glass as red, green, blue and strength, each
    /// from 0 to 1.
    pub tint: [f32; 4],
    /// The width of the rounded edge that bends the background.
    pub bevel: f32,
    /// How far the edge moves what is seen through it.
    pub bend: f32,
    /// How far the edge splits colours apart, from 0 to 1.
    pub spread: f32,
    /// How much light the rim catches, where 1 is the usual amount.
    pub shine: f32,
    /// How dark the shadow under the panel is, from 0 to 1.
    pub shadow: f32,
    /// The angle the panel is turned by around its middle, in radians.
    pub turn: f32,
}

impl PanelStyle {
    /// The glass of an ordinary panel, solid enough for text.
    pub fn new(corner_radius: f32, blur: f32) -> Self {
        Self {
            corner_radius,
            blur,
            opacity: 1.0,
            scale: 1.0,
            tint: [0.13, 0.15, 0.20, 0.30],
            bevel: 30.0,
            bend: 66.0,
            spread: 0.10,
            shine: 1.0,
            shadow: 0.42,
            turn: 0.0,
        }
    }

    /// Almost clear glass, thick as a lens, which bends what is behind it a lot.
    pub fn lens(corner_radius: f32) -> Self {
        Self {
            tint: [0.75, 0.85, 1.0, 0.05],
            bevel: corner_radius * 1.05,
            bend: corner_radius * 2.1,
            spread: 0.22,
            shine: 1.25,
            shadow: 0.45,
            ..Self::new(corner_radius, 0.8)
        }
    }

    /// A box that lies on another panel and holds text: a little lighter than what
    /// it lies on, with no shadow, so that boxes side by side can be drawn together.
    pub fn card(corner_radius: f32) -> Self {
        Self {
            tint: [0.80, 0.87, 1.0, 0.06],
            bevel: 16.0,
            bend: 30.0,
            shine: 0.75,
            shadow: 0.0,
            ..Self::new(corner_radius, 5.0)
        }
    }

    /// Dark, calm glass for under a list or a text field.
    pub fn well(corner_radius: f32) -> Self {
        Self {
            tint: [0.045, 0.05, 0.065, 0.46],
            bevel: 11.0,
            bend: 20.0,
            shine: 0.55,
            shadow: 0.0,
            ..Self::new(corner_radius, 8.0)
        }
    }

    /// A small control in a colour of its own.
    pub fn control(corner_radius: f32, tint: [f32; 4]) -> Self {
        Self {
            tint,
            bevel: 10.0,
            bend: 16.0,
            spread: 0.14,
            shadow: 0.0,
            ..Self::new(corner_radius, 2.5)
        }
    }

    /// The same glass at another opacity.
    pub fn opacity(self, opacity: f32) -> Self {
        Self { opacity, ..self }
    }
}

/// Paints a glass panel that blurs and bends what has been painted so far. What is
/// painted later covers it.
///
/// The shadow reaches outside `bounds`, so a parent that clips will cut it off.
/// Panics outside of the paint phase, like the other painting methods of `Window`
/// in debug builds. [`install`] must have been called, or the frame fails to draw.
pub fn paint_panel(window: &mut Window, bounds: Bounds<Pixels>, style: PanelStyle) {
    if style.opacity <= 0.0 || style.scale <= 0.0 {
        return;
    }
    let unit = window.scale_factor();
    let panel = drawer::PanelItem {
        rect: [
            bounds.origin.x.into(),
            bounds.origin.y.into(),
            bounds.size.width.into(),
            bounds.size.height.into(),
        ]
        .map(|value: f32| value * unit),
        style,
        unit,
    };
    let mut reach = if style.shadow > 0.0 {
        Bounds {
            origin: bounds.origin - point(px(60.0), px(46.0)),
            size: bounds.size + size(px(120.0), px(120.0)),
        }
    } else {
        bounds
    };
    if style.turn != 0.0 {
        let more = style.turn.sin().abs() / 2.0;
        let more = point(bounds.size.height * more, bounds.size.width * more);
        reach.origin = reach.origin - more;
        reach.size = reach.size + size(more.x * 2.0, more.y * 2.0);
    }
    window.paint_glass(reach, Arc::new(panel));
}
