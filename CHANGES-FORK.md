# Changes in this fork

This is an unofficial fork of [GPUI](https://github.com/zed-industries/gpui), made
from the tag `v0.3.0`. The Apache License 2.0 asks that changed files say so; each
file listed under "Changed" carries a one-line notice.

## Changed

| File | What and why |
|---|---|
| `crates/gpui/src/scene.rs` | New `PaintGlass` primitive and `Glass` batch, so glass is ordered and clipped like other primitives. Glass splits a layer, so it covers only what was painted before it. A test. |
| `crates/gpui/src/window.rs` | `Window::paint_glass`, so a drawer can be handed items to draw. `Window::with_text_transformation`, so text can be scaled along with glass that grows, without laying it out again. |
| `crates/gpui/src/bounds_tree.rs` | A test lists the new primitive kind. |
| `crates/gpui_renderer_d3d11/src/gpui_renderer_d3d11.rs` | Adds the `glass` module and exports its types. |
| `crates/gpui_renderer_d3d11/src/directx_renderer.rs` | Draws `Glass` batches through a `GlassDrawer`. Opaque quads that belong above glass are drawn after it, because glass shows what is under it. |
| `crates/gpui_renderer_wgpu/src/wgpu_renderer.rs` | Skips `Glass` batches, which only the Direct3D 11 renderer draws. |
| `crates/gpui_platform_apple/src/metal_renderer.rs` | The same. |
| `Cargo.toml` | Adds `crates/gpui_liquid_glass` to the workspace. |
| `Cargo.lock` | The entry of the new crate. No new dependency. |
| `README.md` | A section about the fork above GPUI's own. |

`Cargo.toml`, `Cargo.lock` and `README.md` carry no notice at their top; this file
is their notice.

## Added

| Path | What |
|---|---|
| `crates/gpui_renderer_d3d11/src/glass.rs` | Where a glass drawer plugs into the renderer. |
| `crates/gpui_liquid_glass/` | The glass panels, their shaders and an example. |
| `CHANGES-FORK.md` | This file. |
