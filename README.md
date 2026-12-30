# GPUI with liquid glass

This is an **unofficial fork** of [GPUI](https://github.com/zed-industries/gpui). It is not connected to or endorsed by Zed Industries.

It adds the crate `gpui_liquid_glass`: panels of glass that blur and bend what is behind them, split colours at their edge, catch light on their rim and cast a shadow. They can be tinted, scaled and turned. To make room for it, GPUI and its Direct3D 11 renderer got a small hook. [CHANGES-FORK.md](CHANGES-FORK.md) lists every changed file.

The glass works on **Windows with Direct3D 11 only**. Elsewhere the new crate is empty. GPUI 0.3.0 needs **Rust 1.100 or newer** (`rustup update stable`).

```sh
cargo run -p gpui_liquid_glass --example panels
```

## Use it in your project

In your `Cargo.toml`:

```toml
[dependencies]
gpui = "0.3.0"
gpui_platform = "0.3.0"
gpui_liquid_glass = { git = "https://github.com/fr9rx/gpui-glass", branch = "glass" }

# All of them, so that your app gets one copy of each. Patching only some fails
# to build with "mismatched types".
[patch.crates-io]
gpui = { git = "https://github.com/fr9rx/gpui-glass", branch = "glass" }
gpui-macros = { git = "https://github.com/fr9rx/gpui-glass", branch = "glass" }
gpui_derive_refineable = { git = "https://github.com/fr9rx/gpui-glass", branch = "glass" }
gpui_http_client = { git = "https://github.com/fr9rx/gpui-glass", branch = "glass" }
gpui_platform = { git = "https://github.com/fr9rx/gpui-glass", branch = "glass" }
gpui_platform_windows = { git = "https://github.com/fr9rx/gpui-glass", branch = "glass" }
gpui_refineable = { git = "https://github.com/fr9rx/gpui-glass", branch = "glass" }
gpui_renderer_d3d11 = { git = "https://github.com/fr9rx/gpui-glass", branch = "glass" }
gpui_scheduler = { git = "https://github.com/fr9rx/gpui-glass", branch = "glass" }
gpui_shared_string = { git = "https://github.com/fr9rx/gpui-glass", branch = "glass" }
gpui_sum_tree = { git = "https://github.com/fr9rx/gpui-glass", branch = "glass" }
gpui_util = { git = "https://github.com/fr9rx/gpui-glass", branch = "glass" }
```

A window with one glass panel:

```rust
use gpui::{App, Context, Window, WindowOptions, canvas, div, prelude::*, rgb};
use gpui_liquid_glass::{PanelStyle, paint_panel};

struct Hello;

impl Render for Hello {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let panel = canvas(
            |_, _, _| {},
            |bounds, _, window, _| paint_panel(window, bounds, PanelStyle::new(24.0, 8.0)),
        );
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(rgb(0x3366cc))
            .child(panel.w_64().h_40())
    }
}

fn main() {
    gpui_liquid_glass::install();
    gpui_platform::application().run(|cx: &mut App| {
        cx.open_window(WindowOptions::default(), |_, cx| cx.new(|_| Hello))
            .detach_and_log_err(cx);
    });
}
```

## Keeping the fork up to date

`main` is left as upstream has it, and the changes live on `glass`. When upstream releases a new tag, merge it into `glass`:

```sh
git remote add upstream https://github.com/zed-industries/gpui.git   # once
git fetch upstream --tags
git switch glass
git merge v0.4.0   # the new tag
```

Then change the version numbers in your own `Cargo.toml` to match.

---

The rest of this file is GPUI's own README.

# GPUI

[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](https://github.com/zed-industries/gpui/blob/main/LICENSE-APACHE)
[![Crates.io](https://img.shields.io/crates/v/gpui.svg)](https://crates.io/crates/gpui)
[![Downloads](https://img.shields.io/crates/d/gpui.svg)](https://crates.io/crates/gpui)
[![Docs](https://docs.rs/gpui/badge.svg)](https://docs.rs/gpui)
[![Discord](https://img.shields.io/badge/discord-%23gpui-7389D8.svg?logo=discord&logoColor=ffffff)](https://discord.com/invite/zedindustries)

## What is GPUI?

GPUI is a GPU-accelerated UI framework for Rust from the creators of [Zed](https://zed.dev) and [Delta](https://delta.dev). It runs natively on macOS, Windows, Linux, and in the browser via WebAssembly (with experimental iOS support), and is free and open source under Apache-2.0.

## Pre-1.0 Status

GPUI is pre-1.0 and evolves actively alongside Zed and Delta, so releases can include breaking API changes.

**Rust version:** GPUI makes no guarantees about a minimum supported Rust version (MSRV) and tracks the latest stable release (`rustup update stable`).

## Design Goals

* **Fast:** Draws directly on each platform's graphics API (`Metal`, `DirectX 11`, `wgpu`, WebAssembly) at 120fps.
* **Familiar layout & styling:** Flexbox layout alongside spacing, colors, borders, and hover states written as Rust method calls that read like Tailwind classes.
* **Declarative views, explicit state:** Views build element trees from state like React, without a Virtual DOM or hooks: update a plain Rust struct, call `cx.notify()`, and GPUI draws the next frame.
* **Proven in production:** Powers [Zed](https://zed.dev) and [Delta](https://delta.dev) every millisecond across desktop and the web.

## Docs

* **[Get Started Guide](https://gpui.rs/get-started):** Set up your platform toolchain and open your first interactive window.
* **[Documentation](https://gpui.rs/docs/):** Guides on entities, contexts, views and elements, actions, async, accessibility, and testing.
* **[GPUI Rust API Docs (`docs.rs`)](https://docs.rs/gpui):** Searchable reference for every GPUI type, trait, and styling method.
* **[Official Examples](https://github.com/zed-industries/gpui/tree/main/crates/gpui/examples):** Runnable examples covering layout, text input, virtualized lists, custom shaders, menus, and AccessKit (`cargo run -p gpui --example hello_world`).

## Optional Dependency Patches

Some of GPUI's transitive dependencies have bugs that are fixed in forks but not in any release GPUI can use yet. GPUI doesn't apply these fixes itself, because Cargo ignores `[patch]` sections from dependencies. If you need a fix, add the matching entry to your application's root `Cargo.toml`:

```toml
[patch.crates-io]
# Linux: limits idle callbacks to about 10 ms per event-loop dispatch, so a flood
# of them can't starve input and display events. Not in any calloop release.
calloop = { git = "https://github.com/zed-industries/calloop", rev = "3759371fee14c40066d64777e2a36b6ffcc22590" }

# Linux and other EGL users: returns an error instead of panicking when an EGL call
# fails but eglGetError reports EGL_SUCCESS, which some drivers do. Not upstream.
khronos-egl = { git = "https://github.com/zed-industries/khronos-egl", rev = "42214b36347b108fd9630ca6254b96dde59e04fe" }

# Windows with the `screen-capture` feature: fixes monitor names in the screen
# capture source list. Upstream fixed this in windows-capture 2.x
# (NiiightmareXD/windows-capture#148), but scap still depends on 1.x.
windows-capture = { git = "https://github.com/zed-industries/windows-capture.git", rev = "f0d6c1b6691db75461b732f6d5ff56eed002eeb9" }

# Web with the `multithreaded` feature: silences wasm-bindgen's "using deprecated
# parameters for the initialization function" warning that each worker thread
# logs at startup. Threads work the same without it. Not upstream.
wasm_thread = { git = "https://github.com/zed-industries/wasm_thread", rev = "0cf96c7708dfb97ccf3da50347e25edcf75d6937" }
```

## Community

Before contributing or participating in community spaces, please read the **[Zed Code of Conduct](https://zed.dev/code-of-conduct)**.

* **[Discord (`#gpui`)](https://discord.com/invite/zedindustries):** Chat with other builders and the Zed team, ask questions, and share screenshots.
* **[GitHub Discussions](https://github.com/zed-industries/gpui/discussions):** Suggest ideas, ask architectural questions, and share projects.
* **[Showcase & Ecosystem (`gpui.rs`)](https://gpui.rs/community):** Browse apps and community crates built with GPUI, or [add your own to awesome-gpui](https://github.com/zed-industries/awesome-gpui/blob/main/CONTRIBUTING.md).

### Contributing

If you'd like to help improve GPUI, read the **[Contributing Guide](https://github.com/zed-industries/gpui/blob/main/CONTRIBUTING.md)**:

* For bug fixes, docs, and examples, [open an issue](https://github.com/zed-industries/gpui/issues) and link your pull request to it.
* For new core features or architectural changes, start a [GitHub Discussion](https://github.com/zed-industries/gpui/discussions) first to align with maintainers.

## Thanks

GPUI is the work of the team at Zed alongside everyone in the community who has contributed code, platform fixes, bug reports, docs, and ecosystem crates.

## License

GPUI is free, open source, and licensed under **[Apache-2.0](https://github.com/zed-industries/gpui/blob/main/LICENSE-APACHE)**.

Bundled fonts have their own licenses in [assets/fonts](https://github.com/zed-industries/gpui/tree/main/assets/fonts). The [SVG example artwork](https://github.com/zed-industries/gpui/blob/main/crates/gpui/examples/svg/dragon.svg) is from [Wikimedia Commons](https://commons.wikimedia.org/wiki/File:Dragon_clip_art.svg) and is licensed under [CC BY-SA 3.0](https://creativecommons.org/licenses/by-sa/3.0/). The color-channel fixture is adapted from [Lucide Grip](https://lucide.dev/icons/grip); see its [license notice](https://github.com/zed-industries/gpui/blob/main/crates/gpui/examples/image/color.svg.LICENSE).
