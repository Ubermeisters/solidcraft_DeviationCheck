# Surface Deviation Check for SolidCraft

See how closely a CAD model matches a 3D scan. The plugin colors the surface by distance, gives you clear percentages, and shows where there is no reference data to check against.

![Scan of a steering knuckle colored by its distance to the rebuilt model, with the results panel](docs/images/map-scan.png)

New here? Follow the [step-by-step tutorial](docs/TUTORIAL.md).

## Compatibility

| | |
|---|---|
| **SolidCraft** | 0.70.0 or newer, desktop app. Tested on 0.70.0 and 0.71.0 |
| **Windows** | Tested on Windows 10 |
| **macOS and Linux** | Not tested |
| **SolidCraft in the browser** | Not supported |

## What it does

| The scan (reference) | The rebuilt model (test item) |
|---|---|
| ![Scan mesh](docs/images/scan.png) | ![CAD model](docs/images/model.png) |

| Color the scan: what is missing? | Color the model: where is it off? |
|---|---|
| ![Scan colored by deviation](docs/images/map-scan.png) | ![Model colored by deviation, with magenta where there is no reference data](docs/images/map-model.png) |

These pictures use a very tight tolerance of ±0.02 mm and color limits of ±0.15 mm, to show the full color range. At the default ±0.25 mm, 94.5% of the same scan is within tolerance.

- Compares any two sets of bodies: meshes, solids or both.
- Colors either side, the scan or the model.
- Marks areas with no reference data, instead of reporting a false error.
- Your own tolerance, limits and colors, remembered between sessions.
- Change the colors, tolerance or limits later without measuring again.
- Never edits your bodies. It only hides them while the map is showing, and you can unhide them at any time.

## Install

1. In SolidCraft, open **Preferences > Plugins** and press **Install from URL…**
2. Enter `Ubermeisters/solidcraft_DeviationCheck` and press **Review package**.
3. For the **results** folder, choose an empty folder you will keep, for example `Documents\Deviation results`.
4. Press **Install**.

Or download `deviation-check.zip` from the [latest release](https://github.com/Ubermeisters/solidcraft_DeviationCheck/releases/latest) and use **Install plugin…** instead.

### What it asks permission for

| Permission | Why |
|---|---|
| Files, and one folder you choose | SolidCraft hands bodies to the plugin as files, and the finished map is loaded from files. It can only reach the folder you choose |
| Up to 3 GB of memory and a high compute limit | Large scans have millions of triangles. A scan of 5 million used about 1 GB |

It does not use the internet.

## Using it

1. **Inspect > Surface Deviation**. Pick the **Reference** (usually the scan) and the **Test item** (usually the model), then press **Measure**.
2. When it asks **Ready. Show the map?**, press **Apply**.
3. Read the results in the panel. **Colors…** changes the tolerance, limits and colors. **Unhide bodies** and **Hide bodies** switch your parts on and off. **Clear map, unhide bodies** puts everything back.

**Inspect > Show Last Map** brings back the last result without measuring again.

### Reading the colors

| Color | Meaning |
|---|---|
| Green | Within tolerance |
| Yellow to red | Plus: the reference is outside the test item, so the test item is missing material |
| Dark red | Above the upper limit |
| Cyan to blue | Minus: the test item has extra material |
| Navy | Below the lower limit |
| Magenta | No reference data here, so this area is unchecked. Only when the test item is colored |

These are the defaults. Every color can be changed, either from the list or with your own color code.

## Limits

- Large scans take time. A 5 million triangle scan took about 3 minutes on a fast desktop PC, mostly while SolidCraft exports the bodies. Showing the map took about 2 seconds.
- Solids are measured through a fine mesh, so curved faces carry a small meshing error.
- On thin parts, a hole in the scan can show as a deviation instead of magenta, because the nearest scan data is the far side of the part.
- Results do not update by themselves. If a body changes, measure again.
- The map is added to your design as point clouds. Clear it before saving if you do not want to keep it.
- The results folder holds only the last measurement. A large scan needs up to about 600 MB of free space while measuring, and about 100 MB afterwards.
- This is not certified inspection software.

## Building

You need Rust with the `wasm32-unknown-unknown` target, [wasm-tools](https://github.com/bytecodealliance/wasm-tools), Python 3 and `solidcraft-cli`.

```
sh plugin-src/build.sh
```

This writes the plugin to `deviation-check/`. Zip the contents of that folder to install it. `plugin-src/try.py` runs the plugin without opening the app.

The measuring engine is `plugin-src/src/engine.rs` and does not depend on SolidCraft. The dialogs, files and panel are in `plugin-src/src/plugin.rs`.

## Also for Rhino

There is a [version for Rhino 9](https://github.com/Ubermeisters/rhino_DeviationCheck).

## License

MIT. See [LICENSE](LICENSE), and [THIRD-PARTY.md](THIRD-PARTY.md) for the code it builds on. This plugin is independently written and is not affiliated with SolidCraft.
