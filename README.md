# Charis

> A desktop UI framework for Rust that looks like a modern web app, with no browser inside.

![The showcase app in the dark theme](docs/showcase-dark.png)

## About

Charis is for building desktop apps in Rust that look as polished as Electron or web apps, while
staying native, fast and small. It borrows the good parts of the web (CSS-like styling, flexbox
and grid layout, themes, transitions) and adds what IDE-class apps need: docking panels that
tear out into their own windows, tool windows, command palettes and rebindable shortcuts.

It's for developers writing tools, editors, dashboards and other desktop apps who want a
professional look without shipping a web engine.

## Features

- **Looks good out of the box.** Rounded corners, soft shadows, gradients and smooth
  transitions, with the Inter font bundled so text looks the same on every machine.
- **Themes from a few settings.** Pick an accent color, a gray tint, corner roundness and
  density, and every color and size follows, in light, dark and high-contrast versions. Users
  can change them while the app runs.
- **Fully customizable.** Every widget can be restyled, globally or one at a time, and
  stylesheets reload live while you design.
- **IDE-style panels.** Split panes, drag-and-drop docking with tabs that tear out into their
  own windows, side tool windows, and saved layouts.
- **Menus and commands.** Menu bars (native on macOS), context menus, a command palette, and
  keyboard shortcuts users can rebind, including two-key chords.
- **Custom window chrome.** Frameless windows with your own title bar that still snap, resize
  and maximize like native windows, with Mica on Windows 11.
- **About 30 widgets.** Buttons, text inputs, a large-document editor, checkboxes, sliders,
  tabs, dialogs, tooltips, images, and lists, trees and tables that stay fast with 100,000
  rows.
- **Accessible.** Screen readers (Narrator, NVDA, VoiceOver, Orca), full keyboard navigation,
  input methods for Chinese, Japanese and Korean, high contrast, and reduced motion.
- **Fast.** GPU rendering by default, with a CPU renderer as a fallback. Typical frames take a
  few milliseconds.
- **Testable.** Apps run headless in tests: click, type and drag, then check the result or save
  a screenshot. The screenshots on this page were rendered headlessly by the examples.

| Light theme | Drag-and-drop docking |
|---|---|
| ![The showcase app in the light theme](docs/showcase-light.png) | ![Dragging a tab to a new position](docs/dock-drag.png) |

| Tabs in their own windows | Tool windows |
|---|---|
| ![A tab dragged out into its own window](docs/dock-tear-out.png) | ![Pinned and auto-hide tool windows](docs/tool-windows.png) |

| Command palette | High contrast |
|---|---|
| ![The command palette](docs/command-palette.png) | ![Normal, high contrast dark, and high contrast light](docs/high-contrast.png) |

| Docking compass | Reordering tabs |
|---|---|
| ![The compass of drop targets while dragging a tab](docs/dock-compass.png) | ![Reordering tabs in a tab strip](docs/dock-reorder.png) |

| Menus | A tree with 100,000 files |
|---|---|
| ![A menu bar and a context menu](docs/menus.png) | ![A virtualized tree with a 100,000-file folder](docs/tree.png) |

| Input methods | Style classes |
|---|---|
| ![Japanese input being composed inline in a text area](docs/ime.png) | ![One app restyled four ways with style classes](docs/style-presets.png) |

## Getting started

### Prerequisites

- Rust 1.92 or newer (`rustup update`).
- **Windows:** the MSVC toolchain and the Visual Studio Build Tools ("Desktop development with
  C++").
- **Linux:** the X11 and Wayland development libraries, for example on Ubuntu:
  `sudo apt install libxkbcommon-dev libwayland-dev libx11-dev libxcursor-dev libxi-dev libxrandr-dev`.
- **macOS:** the Xcode command-line tools.

### Try the examples

```sh
git clone https://github.com/cochbild/charis-ui.git
cd charis-ui
cargo run --release --example gallery    # every widget, one page each
cargo run --release --example showcase   # the IDE-style app in the screenshots
cargo run --release --example dock       # drag-and-drop docking
```

### Use it in your app

Add it from [crates.io](https://crates.io/crates/charis-ui):

```toml
[dependencies]
charis-ui = "0.2"
```

A complete app is a struct, a message type, and two methods:

```rust
use charis_ui::prelude::*;

struct Counter {
    n: i32,
}

#[derive(Clone)]
enum Msg {
    Inc,
    Dec,
}

impl App for Counter {
    type Msg = Msg;

    fn update(&mut self, msg: Msg, _cx: &mut Cx<Msg>) {
        match msg {
            Msg::Inc => self.n += 1,
            Msg::Dec => self.n -= 1,
        }
    }

    fn view(&self) -> Element<Msg> {
        col().size_full().center().gap(12.0)
            .child(text(self.n.to_string()).font_size(48.0).bold())
            .child(row().gap(8.0)
                .child(button("−").on_click(Msg::Dec))
                .child(primary_button("+").on_click(Msg::Inc)))
    }
}

fn main() {
    charis_ui::run(Counter { n: 0 }, WindowOptions::new("Counter")).unwrap();
}
```

Or start from one of the templates, an IDE-style shell or a settings app (see
[templates](templates/README.md)):

```sh
cargo install cargo-generate   # 0.23 or newer; on Rust older than 1.96, add --version 0.23.5
cargo generate --git https://github.com/cochbild/charis-ui templates/ide-shell --name my-app
```

### Cargo features

All features are on by default except `serde` and `tokio`.

| Feature | What it adds |
|---|---|
| `window` | Real windows. Without it, only the headless runtime is available. |
| `gpu` | The GPU renderer (wgpu). Without it, windows use the CPU renderer. |
| `bundled-fonts` | The Inter font, so text looks the same on every machine. |
| `clipboard` | The system clipboard. |
| `dialogs` | Native file dialogs. |
| `native-menu` | Native menu bars on macOS and, as an option, on Windows. |
| `accessibility` | Screen reader support through AccessKit. |
| `markdown` | The `markdown()` element. |
| `svg`, `jpeg` | SVG images and JPEG decoding. PNG is always available. |
| `serde` | Save and load dock layouts, tool windows, workspaces and keymaps. |
| `tokio` | Run `cx.spawn` futures on tokio. |

### Upgrade from 0.1

1. Set `charis-ui = "0.2"` in your `Cargo.toml`. The Charis API did not change.
2. Update Rust to 1.92 or newer.
3. Run `cargo update` to get the newest versions of the indirect dependencies.
4. Look at your layouts. Some boxes with percentage heights, or absolute boxes with no width, can
   change size. The [changelog](CHANGELOG.md) lists each case.

## Platforms

| Platform | State |
|---|---|
| Windows 11 | The automated tests pass. Manual tests are in progress. |
| Linux (X11 and Wayland) | The automated tests pass on Ubuntu 24.04 in WSL. Manual tests have not started. |
| macOS | The code compiles, but it has not been tested on real hardware. There is no timeline. |

## Documentation

- **[The Charis Book](book/src/introduction.md)** is the guide: the app model, layout, styling,
  theming, widgets, docking, menus, windows, accessibility, testing and performance. To read it
  as a website, run `mdbook serve book`.
- **[The API reference](https://docs.rs/charis-ui)** is on docs.rs. Every public item is documented.
- **More:** [architecture](docs/ARCHITECTURE.md), [performance](docs/PERFORMANCE.md),
  [coming from iced](docs/FROM_ICED.md), the [roadmap](docs/ROADMAP.md), the
  [versioning policy](docs/SEMVER.md) and the [changelog](CHANGELOG.md).

## Status

Charis is a working 0.x framework heading for 1.0, and the API may still change between minor
releases; the [changelog](CHANGELOG.md) lists every change. Screen readers and input methods have
automated tests, but nobody has tested them with the real tools yet. The checklists are in
[docs/qa](docs/qa/), and the [roadmap](docs/ROADMAP.md) has the plan to 1.0.

## Contributing

Contributions are welcome. See [CONTRIBUTING.md](CONTRIBUTING.md) for how to build, test and
submit changes, and [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) for the community standards. For
questions, see [SUPPORT.md](SUPPORT.md). To report a security issue, see
[SECURITY.md](SECURITY.md).

## License

Dual-licensed under [MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE), at your option. The
bundled Inter font is under the SIL Open Font License
([assets/fonts/Inter-LICENSE.txt](assets/fonts/Inter-LICENSE.txt)).

## Contact

**Dale Cochran** — [@cochbild](https://github.com/cochbild)
