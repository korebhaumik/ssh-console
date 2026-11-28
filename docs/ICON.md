# Console application icon

The icon refines the user's supplied neon wireframe cube, terminal prompt and
green status light. It was created with the built-in imagegen tool, then exported
as a 1024×1024 RGBA master in `assets/icon.png`. Transparent outer margins are
preserved for macOS Dock and Finder presentation.

`scripts/build-icon.sh` uses macOS sips and iconutil to generate 16, 32, 64,
128, 256, 512 and 1024px representations in `assets/Console.icns`.
`scripts/build-macos.sh` regenerates this asset before copying it into the app.
The existing `CFBundleIconFile=Console` bundle setting selects it; the raster is
not embedded in the Rust executable or loaded into the application's UI memory.

## Imagegen refinement prompt

```text
Use case: style-transfer.
Asset type: production macOS desktop application icon for Console, an SSH terminal and Docker app.
Input image: edit target, the user's neon green/cyan wireframe cube and terminal prompt image.
Primary request: refine this exact visual identity into a beautifully finished, crisp, high-resolution square app icon, 1024x1024. Retain the isometric wireframe cube as the central subject, the luminous green >_ terminal prompt on its left face, and one small green online-status dot at the upper right.
Composition: a single dark graphite macOS rounded-square tile, centered with generous transparent outer margins (tile approximately 84% of the full canvas width). Cube centered within the tile, occupying about 70% of tile width; balanced optical alignment and consistent precise geometry. Place status dot inside the tile with comfortable margin.
Style: clean premium technical icon, dark navy/graphite subtly shaded background, precision cyan-to-emerald strokes, clear restrained glow around sharp luminous cores. Stronger exterior cube edges; faint secondary rear edges. Prompt bold and immediately legible at small Dock sizes; moderate thick strokes, not hairlines. Polished but simple, no excessive bloom, no grain, no unnecessary embellishments.
Constraints: preserve recognizable cube + terminal + status dot identity and green/cyan palette. True transparent exterior outside rounded tile, no white or solid-color canvas behind tile. No lettering beyond >_, no wordmark, no additional symbols, no mockup, no platform/device, no cast shadow outside the tile.
```
