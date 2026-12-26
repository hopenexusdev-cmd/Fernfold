# Fernfold · native Windows design studio

Fernfold lets you draw a shape, edit the curve, then copy the SVG that describes it. You can also assemble sections with real HTML controls and export the entire page. The default editor, input handling, drawing, project model and code generator are written in Rust. The native build uses Windows APIs, DirectWrite and GDI+ and runs without JavaScript, Node, WebView2 or a local server.

## Build and run

Use Windows x64, the Rust MSVC toolchain, Windows build tools and a writable workspace. The build script expects the locked Cargo dependencies to be cached locally. A fresh development machine can populate the cache with `cargo fetch --locked`.

Run `./build.ps1` in PowerShell. It runs the native tests, builds the release binary and checks a hidden test window. Launch `Studio-Test/Fernfold-Native.exe`. The script leaves any existing Studio installation alone. You can also run `cargo run --release --locked` directly.

## Responsive sections

Select **Board** and click **New responsive example** in the inspector to try six editable cards. The example uses three columns at 1200 px, two at 768 px and one at 390 px. Each card has its own grid, SVG illustration, text and checkbox.

1. Select a board or section and choose **Auto grid**. A board uses the W field as the maximum page width. A section can use a grid even when its parent uses free placement.
2. Choose **Min column**, **Gap** and **Padding** in CSS pixels. Fernfold fits as many columns as the available width allows. The tallest item determines each row's height. Hidden items take no space. With the defaults, a second column fits at 616 px and a third at 912 px.
3. Choose **Desktop**, **Tablet**, **Phone** or click the pixel field to try any width from 160 to 8192 px. Tablet and phone open at a readable width. Scroll to see the rest or click **Fit** for the whole page. Changing the preview leaves the project and undo history alone.
4. Drag a grid item onto a sibling to reorder it. You can also use **Earlier**, **Later** or the arrow keys. **Order** replaces the resize handles for grid items. Controls keep an editable height, drawings preserve their aspect ratio, and nested grids grow with their contents.
5. Open **Full page** to see the generated CSS Grid rules. Use **Asset** to reuse a section on another page. **Selection** includes a grid item's placement rules for its parent. Check the result at your target width using **Browser**.

### Free sections inside a grid

Use **Free** to position items manually. Inside a grid, the section offers two choices.

- **Scale to fit** scales the design, its corner radii, text, drawings and controls together. New free sections use this setting. Set the base width and height for the composition. The generated wrapper uses CSS container units and typed division in `scale(calc(100cqw / 520px))` for a 520 px base. Both **Selection** and **Asset** include the wrapper. Use a browser that supports this expression. Check the smallest target width for legibility and usable tap targets.
- **Fixed content** keeps the children at their original sizes. Older projects retain this behavior. Narrow cells may clip them. Use **Auto grid** on the section if the children should reflow independently.

Save a native project to preserve free positions, hidden layers and locks. Exported HTML contains only the active layout.

### Paragraphs

Insert **Text** and double-click it. Use Shift+Enter to start a line, Enter to commit and Escape to cancel. In the inspector choose color, bold, font size, **Wrap text**, alignment and line height. The font is Segoe UI. Font size changes scale the line height. Wrapped text grows from its minimum height, and the next grid row moves down. Free placement keeps other objects where you put them. Check for overlap when text grows. **One line** retains the original fixed-height treatment for older designs.

Windows measures the text at the design width in CSS pixels before zooming. HTML uses `white-space:pre-wrap` and `overflow-wrap:anywhere`. The project saves the text and typography settings. Measured lines are cached in memory and recomputed when the available width, text, weight or font size changes.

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

No Fernfold runtime, scripts or application-specific project metadata are required for these outputs. Native drawing and SVG generation share the same cubic control points. The Windows canvas uses system drawing APIs. Font metrics, native controls and antialiasing can differ from browser rendering. Auto grid exports responsive CSS. Free placement uses fixed pixel coordinates. The host supplies application-specific business logic.

### Shortcuts and project files

- Ctrl+C, Ctrl+X, Ctrl+V and Ctrl+D copy, cut, paste and duplicate layers. Ctrl+Shift+C copies the active code view to the Windows clipboard.
- Ctrl+Z and Ctrl+Y undo and redo. Arrows nudge by one pixel. Shift changes the step to ten. Hold Shift while dragging to constrain movement or preserve the aspect ratio at a corner.
- Space-drag or middle-drag pans. Ctrl+wheel zooms about the pointer. V selects, H pans and F focuses the selection. Ctrl-click reaches underneath.
- Ctrl+S saves a native `.fern` project. Ctrl+Shift+S saves a copy. Ctrl+O opens a project or reference. Ctrl+E exports HTML. Keep the project for lossless editing, including hidden layers and locks.

Recovery is stored beside the executable in `NativeWorkspace/recovery.fern`. Edits schedule recovery after 650 ms of inactivity. History keeps up to 160 inverse operations with a 32 MiB estimated data budget. Native files and imports are limited to 24 MiB, 20,000 layers below the board, 32 nesting levels and 4,096 path anchors or pen samples. Local files are unencrypted.

### Import and compatibility

Open a UTF-8 HTML file with a single styled `main` for the page. Use embedded `style` blocks or inline declarations. The importer resolves static tag, class, ID, child and descendant selectors, selector lists, source order, specificity, inline priority and `!important`. It inherits color and supported typography. For example, save the following as an HTML file and resize it in the editor.

```html
<!doctype html>
<style>
  * { margin: 0; box-sizing: border-box; }
  main {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 300px), 1fr));
    width: 100%; max-width: 1080px; gap: 16px; padding: 20px;
    align-items: start; background: #e6f0e8; color: #194a38;
    font: 400 18px 'Segoe UI', sans-serif; line-height: 26px;
  }
  main > p { white-space: pre-wrap; overflow-wrap: anywhere; }
  .title { font-size: 24px; font-weight: bold; line-height: 34px; }
</style>
<main><p class="title">A field guide to woodland plants</p><p>Follow the trail to the stream.</p></main>
```

The native subset covers pixel dimensions and offsets, solid colors, corner radii, normal or bold Segoe UI, line height, left/center/right alignment, uniform grid padding and gap, free sections, common controls and Fernfold SVG shapes. An explicitly sized free section inside a grid is adapted as a scaled composition. A grid uses a minimum height of 80 px, caps padding to one quarter of the available width and allows tracks to shrink below their minimum on narrow screens. Wrapped text uses the imported height as a minimum.

Unsupported declarations, conditional rules, external stylesheets, dynamic selectors and unsupported vector geometry can stop the import with a diagnostic. The import dialog explains conversion limits before replacing the board. Foreign documents are design references. Browser defaults, normal flow, inline markup, body styles and form semantics can change. The importer omits scripts, event handlers, original IDs, resource links, images, media and form values. Keep the original and test the resulting links and controls. Use trusted files. Android UI Automator XML with bounds remains available as a layout reference.

For existing `.canvas` projects, screen libraries or browser-based CSS editing, use `./build.ps1 -Compatibility` and run `Studio-Test/Fernfold-Compatibility.exe`. This optional editor uses Wry, Tao, JavaScript and WebView2. See the [compatibility guide](docs/Compatibility.md). Its Workspace is separate from native recovery.

### Verification

Run `./build.ps1 -BrowserTests` with Node, Playwright and Edge installed to render the exported HTML, re-open the design, compare path coordinates and test copied controls in another form. The test compares the original and converted CSS fixture in Edge at eight widths, including screenshot equality. It checks 440 nested grid boxes across ten widths and compares four paragraphs at thirteen widths on export and reimport. It also inserts a scaled section into a separate form and verifies the submitted field value. These checks cover the supplied fixtures on Windows with Segoe UI. Other fonts, complex scripts, browser engines, rasterization and native control styling can produce different results. The optional test harness is separate from the application. Run `cargo clippy --release --locked --bin fernfold --tests -- -D warnings` to lint the native editor.

`Fernfold-Native.exe --self-test` writes disposable fixtures, screenshots and `native-report.json` under NativeWorkspace. This exercises a hidden window, simulated input messages, undo and recovery. The benchmark measures offscreen drawing at 1440 × 900 with 1,000 layers and live code. Its 600 drag samples measure model updates, repaints and code rendering. Grid reflow timing measures layout calculations alone over 600 width changes. A separate 1,000-paragraph benchmark reports the first layout and the mean of 100 cached layouts. These measurements exclude monitor refresh, the Windows compositor and physical input latency.

## Personal use and commercial licensing

Fernfold is source-available for individuals working on personal, noncommercial projects. You can study, modify and share copies for free under the [Fernfold Personal Use License](LICENSE). Commercial use, including paid client work and internal business projects, requires a separate paid written license in advance. Other organizational use also needs permission.

For commercial terms, open a licensing inquiry in this repository without posting confidential details. Wait for a signed agreement and follow its payment terms before commercial use. See [Contributing](CONTRIBUTING.md) and [Third-party notices](THIRD_PARTY_NOTICES.md).
