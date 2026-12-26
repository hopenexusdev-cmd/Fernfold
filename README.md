# Fernfold · HTML design studio for Windows

Build with `build.ps1`, then run `Studio/Canvas.exe` on a Windows PC with WebView2 and a writable Studio folder. This standalone project uses Rust, Tao and Wry. Rust manages document validation, compression, history, recovery and the native window. WebView2 provides the DOM and CSS layout engine. The editor UI and pointer interaction logic are in assets/app.js and assets/index.html. No development server or account is needed.

## Personal use and commercial licensing

Fernfold is source-available for individuals working on personal, noncommercial projects. You can study, modify and share copies for free under the [Fernfold Personal Use License](LICENSE). Commercial use, including paid client work and internal business projects, requires a separate paid written license in advance. Other organizational use also needs permission.

For commercial terms, open a licensing inquiry in this repository without posting confidential details. Wait for a signed agreement and follow its payment terms before commercial use. See [Contributing](CONTRIBUTING.md) and [Third-party notices](THIRD_PARTY_NOTICES.md).

## First design

1. Choose a screen from the upper left. Start with the example or Blank board.
2. Click an individual element or choose it in Layers. Use Parent for its enclosing box. Select a div and use **Use as section** to designate a destination. Drag a layer onto a container in Layers to reparent it.
3. Click Section, then Radio, Checkbox, Button or Input. Select the section again if necessary. Controls added to a section follow its layout. For free placement use the board and drag. A card with a link becomes a section when a control is placed inside it so it no longer navigates.
4. Double-click text or use the Style tab. Select a radio input to set a shared group name. Select a button to change its style. Edit select options one per line. Shift-click for multiple selection. Arrows nudge, Shift + arrows move 10 px. Ctrl+D duplicates the selected element. Delete removes the selection.
5. Drag the handles to resize. Ctrl+wheel changes zoom. Click the percentage to fit. Use 1:1 for actual CSS pixels. Space-drag pans. Snap rounds pointer movement to 8 px. Fixed offsets and widths can overlap at other sizes. Verify each design at the target width.
6. Preview tests basic controls and the preset screen links. Escape returns to editing. Preview input values are temporary. No account changes, scoring, authentication or database operations exist here.
7. Save as a .canvas project for the whole workspace. Ctrl+S saves. Ctrl+Z and Ctrl+Shift+Z undo and redo. Export HTML produces the current static page for handoff. Keep a .canvas copy alongside it. Projects reference the bundled screens by index, so keep this app version with your projects.

## Navigate a page

- **Sections** lists the editable containers and the number of children in each. Search by name, select a section, and choose **Focus** for a close-up. The rest of the page is dimmed. Use **Exit focus** to restore your previous view.
- **Design** controls shape, size and the selected section's layout. Choose Stack, Row or Grid. Change the gap, item alignment or distribution. Click a child in Contents to edit it and use the path below the board to return to its parent.
- **Insert** shows where the next item will go. Use **On board** to leave the current section. The panel buttons on either side of the toolbar free up space. V selects, H pans and Shortcuts lists the other controls.
- **Arrange** controls stacking, alignment, offsets, layer names, locking and visibility. **Style** contains text, colors, borders, shadows and control settings.

## Direct editing

- **Shape** lets you drag square handles to resize. Choose **Corners** and drag a circle inward. Hold Shift to round all four or use Link all corners. For a custom silhouette choose **Free shape**, drag a solid vertex and click or drag a white midpoint to add a cut. Double-click a vertex to remove it. Done returns to resize. Reset shape returns to a rectangle.
- The editor writes real CSS border radii and percentage polygons. A polygon clips the entire element, including children. It leaves the rectangular layout space intact. Use Layers to select a clipped or covered child.
- **Layers** lists frontmost siblings first. Drag to a row edge to place a layer above or below another, or to the middle of a container to move inside. On the board hold Alt while dragging into a different section. The green highlight marks the destination. Choose Parent to reach an enclosing element. Ctrl-click cycles through overlapping elements.
- **Arrange** changes stacking within a parent. Use Bring to front, Forward, Backward or To back. A parent stacking context can constrain a child. Move earlier and Move later change HTML order and can reflow siblings. Lock, hide and rename layers in Properties. Use the layer row controls to unlock or show them.
- **Position** uses X and Y offsets from normal layout. Align to the parent, or Shift-click several elements to align them together. Select at least three for even spacing. Ctrl+C copies into the editor, Ctrl+X cuts and Ctrl+V pastes into a selected section. Escape clears the selection for board paste. Ctrl+D duplicates in place.
- Design mode freezes CSS motion and hover rules. Preview and exported HTML use the original interactions and current edited styles. Compare at the same viewport size and with the same fonts. Other browser engines, native controls, CSS transforms, media queries and font rendering may change the result.

## Sources and limitations

- The standalone build includes an original Fieldwork sample. An optional local screen library is excluded from source control. Keep projects with the build and library used to create them.
- Import supports a single replaceable slot per project. Save before replacing it. HTML works best as a self-contained document with embedded CSS and data images. Scripts and external resources are disabled. Dynamic React logic, remote fonts and linked stylesheets do not transfer. Use trusted, non-sensitive inputs. Design data stays in local files.
- A phone screenshot (PNG, JPEG or WebP) is a locked visual reference. Android UI Automator hierarchy XML uses bounds and standard controls to make editable approximations. It cannot recover Compose source, exact styling or custom painted controls. Password controls omit the supplied text. Other visible text can be sensitive. There is no APK or Kotlin export.
- Maximum import file size 12 MiB. Edited pages together must fit 48 MiB. History is in memory, up to 100 changes or 96 MiB. Last session recovery is Studio/Workspace/recovery.canvas. Opening another document backs up the preceding recovery as before-open.canvas. Keep independent saved versions. The app does not encrypt design files.

## Rebuild and verify

Run build.ps1 from this directory with the app closed. Rust MSVC, Windows build tools and the locked crates are required. Cache the locked dependencies before building offline. The script uses offline Cargo. Run `node tools/test.cjs` and `node tools/editing.cjs` with Node, Playwright and Edge. The visual comparison `node tools/parity.cjs` additionally uses pngjs. Browser tests use disposable, intercepted pages. The comparison checks element geometry and computed styles, reports differing pixels and saves mismatches in .temp. Pixel equality is required for the included example. Set STRICT_PIXELS=1 to require it for optional screen libraries too. The native --self-test runs in a hidden window against a separate smoke file. Results appear in Studio/Workspace/smoke-report.json.

Frameworks reviewed include [egui](https://github.com/emilk/egui), [Wry](https://github.com/tauri-apps/wry) and [Tao](https://github.com/tauri-apps/tao). Wry retains real CSS and browser layout while Tao manages the Windows window and event loop. See docs for framework licence files.
