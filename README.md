# Fernfold · native Windows design studio

Fernfold lets you draw a shape, edit the curve, then copy the SVG that describes it. You can also assemble sections with real HTML controls and export the entire page. The default editor, input handling, drawing, project model and code generator are written in Rust. The native build uses Windows APIs and GDI+ and runs without JavaScript, Node, WebView2 or a local server.

## Build and run

Use Windows x64, the Rust MSVC toolchain, Windows build tools and a writable workspace. The build script expects the locked Cargo dependencies to be cached locally. A fresh development machine can populate the cache with `cargo fetch --locked`.

Run `./build.ps1` in PowerShell. It runs the native tests, builds the release binary and checks a hidden test window. Launch `Studio-Test/Fernfold-Native.exe`. The script leaves any existing Studio installation alone. You can also run `cargo run --release --locked` directly.

## From a stroke to a web asset

1. Start with **New** for a blank board. Click **Pen** and drag a stroke. Select **Smooth** to introduce curved segments. Use **Points** to edit the blue anchors and orange Bézier handles. Click a midpoint to subdivide a segment without changing its curve. Double-click an anchor to remove it. Pick a fill to close the path or **Clear fill** for an open stroke.
2. Drag **Box**, **Ellipse** or **Section** onto the board. **Corners** edits an individual corner of a rectangle. Hold Shift to adjust all four. Use **Points** to carve the outline. For complex curves use Pen.
3. Select **Section** and insert children. Use the left panel for nested layers and the right panel for size, placement and stacking. **Focus** zooms to the selection. Escape returns to the previous view. Scroll either panel to reveal more tools.
4. Double-click text or use the inspector. Give related radio inputs the same field name. Separate dropdown choices with `|`. Enter a button link beginning with `https://`, `/` or `#`. Buttons without links need an action in the host app.
5. Use **Check** for potential clipping and missing control bindings. **Preview** hides the editor panels. **Browser** writes the current HTML to the local recovery directory and opens the file using the Windows HTML association. Test actual behavior there.

### Live code

The code panel updates as you edit. Its **Copy** and **Save** actions use the current view. Scroll over the code to inspect longer output. **Export HTML** always writes the full document.

| View | Output |
| --- | --- |
| Selection | The selected layer with its coordinates relative to its parent. Insert it inside a positioned container. |
| Asset | A standalone SVG with a viewBox, or a section or control with its outer position reset. Nested elements keep their local positions. |
| Full page | Standalone HTML with inline CSS and SVG in paint order. Hidden layers are omitted. |

No Fernfold runtime, scripts or application-specific project metadata are required for these outputs. Native drawing and SVG generation share the same cubic control points. The Windows canvas uses system drawing APIs. Font metrics, native controls and antialiasing can differ from browser rendering. Layout uses fixed CSS pixel dimensions. A responsive SVG scales independently, while responsive page layout and app-specific business logic must be supplied by the host.

### Shortcuts and project files

- Ctrl+C, Ctrl+X, Ctrl+V and Ctrl+D copy, cut, paste and duplicate layers. Ctrl+Shift+C copies the active code view to the Windows clipboard.
- Ctrl+Z and Ctrl+Y undo and redo. Arrows nudge by one pixel. Shift changes the step to ten. Hold Shift while dragging to constrain movement or preserve the aspect ratio at a corner.
- Space-drag or middle-drag pans. Ctrl+wheel zooms about the pointer. V selects, H pans and F focuses the selection. Ctrl-click reaches underneath.
- Ctrl+S saves a native `.fern` project. Ctrl+Shift+S saves a copy. Ctrl+O opens a project or reference. Ctrl+E exports HTML. Keep the project for lossless editing, including hidden layers and locks.

Recovery is stored beside the executable in `NativeWorkspace/recovery.fern`. Edits schedule recovery after 650 ms of inactivity. History keeps up to 160 inverse operations with a 32 MiB estimated data budget. Native files and imports are limited to 24 MiB, 20,000 layers below the board, 32 nesting levels and 4,096 path anchors or pen samples. Local files are unencrypted.

### Import and compatibility

The native editor reads its own project files, a subset of HTML with inline layout and native SVG shapes, and Android UI Automator XML with bounds. Foreign pages are editable approximations. External stylesheets, scripts, image assets, arbitrary SVG and browser layout rules are outside the native importer. Use trusted files and retain the originals.

For existing `.canvas` projects, screen libraries or browser-based CSS editing, use `./build.ps1 -Compatibility` and run `Studio-Test/Fernfold-Compatibility.exe`. This optional editor uses Wry, Tao, JavaScript and WebView2. See the [compatibility guide](docs/Compatibility.md). Its Workspace is separate from native recovery.

### Verification

Run `./build.ps1 -BrowserTests` with Node, Playwright and Edge installed to render the exported HTML, re-open the design, compare path coordinates and test copied controls in another form. The optional test harness is separate from the application. Run `cargo clippy --release --locked --bin fernfold --tests -- -D warnings` to lint the native editor.

`Fernfold-Native.exe --self-test` writes disposable fixtures, screenshots and `native-report.json` under NativeWorkspace. This exercises a hidden window, simulated input messages, undo and recovery. The benchmark measures offscreen drawing at 1440 × 900 with 1,000 layers and live code. Its 600 drag samples measure model updates, repaints and code rendering. They exclude monitor refresh, the Windows compositor and physical input latency.

## Personal use and commercial licensing

Fernfold is source-available for individuals working on personal, noncommercial projects. You can study, modify and share copies for free under the [Fernfold Personal Use License](LICENSE). Commercial use, including paid client work and internal business projects, requires a separate paid written license in advance. Other organizational use also needs permission.

For commercial terms, open a licensing inquiry in this repository without posting confidential details. Wait for a signed agreement and follow its payment terms before commercial use. See [Contributing](CONTRIBUTING.md) and [Third-party notices](THIRD_PARTY_NOTICES.md).
