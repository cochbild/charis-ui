# Changelog

All notable changes to Charis are listed here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project follows
[Semantic Versioning](https://semver.org/) as described in [docs/SEMVER.md](docs/SEMVER.md).

## [Unreleased]

## [0.2.1] - 2026-12-22

A maintenance release. The API does not change, and apps that use Charis do not need it.

### Changed

- `Cargo.lock` no longer has withdrawn versions of async-executor, clipboard-win, owned_ttf_parser
  and pin-project-lite. Run `cargo update` in your app to replace them there. On Linux, do not
  update owned_ttf_parser alone: version 0.25.2 and newer need ab_glyph 0.2.33.
- `deny.toml` configures `cargo deny check advisories`, which must pass before each release.
- The README, which is also the crates.io page, now lists the Cargo features, the state of each
  platform and the steps to upgrade from 0.1. It links to the API reference on docs.rs.

## [0.2.0] - 2026-12-22

This release raises the minimum Rust version and can change some layouts. To upgrade, set
`charis-ui = "0.2"` in your `Cargo.toml`. The Charis API does not change.

### Security

- The `markdown` feature now requires pulldown-cmark 0.13.6 or newer, so every app that uses it
  gets the fixes for RUSTSEC-2026-0414 and 0433. Charis does not turn on the wikilinks option
  that these advisories need.

### Changed

- The minimum Rust version is now 1.92 (was 1.89), because muda needs it.
- The `native-menu` feature uses muda 0.22. It fixes native menus on Windows: items stopped
  working after an app created about 64,500 menus and items, and the app could crash on Windows
  versions before Windows 10 1809.
- Layout uses taffy 0.16, which follows the CSS rules more closely. Most layouts do not change, but
  check boxes that use these features:
  - An absolute box with automatic width now gets only the space that its insets leave.
  - `self_align` now applies to an absolute box with insets on both sides.
  - A percentage height or basis no longer resolves against a size that comes from the content.
  - Maximum sizes, negative margins and automatic margins count differently in content sizes.

### Fixed

- On Windows, a frameless window ignores `native_menu(true)`, so `menubar()` stays visible.
- The `dock` example shows the native menu bar on Windows, opens new files with the other editors,
  and starts with the Project tree open.

## [0.1.1] - 2026-12-22

A maintenance release. The API does not change.

### Changed

- The `gpu` feature uses pollster 1.0.
- `Cargo.lock` has newer versions of serde_json, pulldown-cmark, tokio and objc2. The new
  pulldown-cmark fixes RUSTSEC-2026-0414 and 0433, and the new serde_json fixes
  RUSTSEC-2026-0649, 0650 and 0659.
- **An upgrade to Charis 0.1.1 does not give your app these fixes.** They apply only to builds of
  Charis itself, because Cargo ignores the lockfile of a library. Run `cargo update` in your app
  to get them.
- macOS is future work with no timeline. The 1.0 release needs only Windows and Linux.

## [0.1.0] - 2026-09-28

The first public release. It started as an internal prototype called `rust-ui`. The list below groups what it contains.

### Core

- Declarative `Element` tree with CSS-like styling: flexbox and grid layout (taffy), per-corner
  radii, layered blurred shadows, gradients, opacity, outlines and focus rings.
- Elm-style `App` trait: `update`, `view`, `Cx` for effects, and subscriptions.
- CSS-style transitions for hover, press and focus, and smooth scrolling with overlay
  scrollbars.
- Themes built on OKLCH scales and semantic tokens, with presets (accent, gray tint, density,
  radius, scaling), high contrast, reduced motion, and OS preference detection.
- Style classes (`Theme::style_class`) for restyling any element or built-in widget.
- A hot-reloadable stylesheet layer (`stylesheet` module, `WindowOptions::stylesheet`).
- Components with their own state (`Component`, `stateful`) and memoized subtrees (`lazy`).
- Incremental layout, a text shaping cache, and CPU damage tracking.
- `#[non_exhaustive]` on enums that will grow; see `docs/SEMVER.md`.
- Async tasks (`cx.spawn`, `cx.spawn_blocking`, optional tokio), streams and subscriptions.

### Rendering

- A GPU renderer on wgpu (instanced SDF quads, glyph and image atlases), with automatic fallback
  to a CPU renderer on tiny-skia.
- Text correction (contrast and gamma) that matches between the two renderers.
- Images (PNG, JPEG, SVG through resvg) with object-fit, rounding and tinting.

### Widgets

- About 30 widgets: buttons, text inputs, `text_area` (undo/redo, fast on documents of
  100,000 lines or more), checkboxes, switches,
  sliders, radio groups, number inputs, `pick_list`, `combo_box`, progress bars, tabs, tooltips,
  modals, menus and context menus, markdown, rich selectable text, images.
- Virtualized `virtual_list`, `table` (sortable, resizable columns, selection) and `tree`.

### Windows and panels

- Frameless windows with a custom title bar and window controls; native Windows chrome (snap,
  Snap Layouts, shadow, rounded corners), Mica/Acrylic backdrops, macOS traffic lights and full
  screen, Linux client-side decorations.
- Multiple windows (`App::windows`).
- Resizable, collapsible splits with priorities and remembered sizes.
- Docking (`Dock`, `DockSpace`): tab reordering, splits, maximize, a drop compass, tear-out into
  OS windows and back, panel commands, serde-persisted layouts, and named workspaces
  (`Layouts`).
- JetBrains-style tool windows with pinned and auto-hide modes.
- App menus declared once, shown in-window or as native macOS/Windows menu bars.
- Commands with a rebindable keymap, chords, a command palette and a shortcuts editor.
- Native file dialogs, and a system clipboard for text and images.

### Accessibility and input

- AccessKit integration: roles, names, states and actions for every built-in widget.
- IME composition with inline pre-edit and candidate window placement.
- Keyboard access to every built-in widget.

### Tooling

- `Headless` test harness with PNG screenshots, golden screenshot tests and a GPU parity test.
- An element inspector (F12 in debug builds).
- Frame budget benchmarks (`cargo bench --bench frames`).
- `CHARIS_PROFILE=1` prints the renderer, GPU and backend, and per-frame timings;
  `WGPU_ADAPTER_NAME` picks the GPU adapter.

### Documentation

- The Charis Book (`book/`), whose examples run as doc tests, and docs on every public item.
- Examples, including a widget gallery, and `cargo generate` templates for an IDE shell and a
  settings app (`templates/`).
- A versioning policy, contributing guide, code of conduct, and manual QA checklists
  (`docs/qa/`).
