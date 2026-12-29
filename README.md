# PI Area Converter

A small desktop app that converts Nepalese land-area measurements into square metres (M²), square feet (Ft²) and tsubo.

- **Ropani system:** Ropani, Ana, Paisa, Dam
- **Bigha system:** Bigha, Kattha, Dhur, Durkhi

The app is written in Rust with [egui/eframe](https://github.com/emilk/egui) and builds as a native desktop application for **Windows** and **macOS** (this is a port of the original C# Windows Forms app).

## Screenshots

| Ropani system (dark) | Bigha system (light) |
| -------------------- | -------------------- |
| ![Ropani system in dark mode](docs/screenshots/ropani-dark.png) | ![Bigha system in light mode](docs/screenshots/bigha-light.png) |
| ![Ropani system in light mode](docs/screenshots/ropani-light.png) | ![Bigha system in dark mode](docs/screenshots/bigha-dark.png) |

## Features

- Live conversion as you type; values are grouped with thousands separators and shown to two decimals.
- Inputs accept numbers only: digits, one decimal point, thousands separators and an optional leading minus; letters, spaces and other characters are ignored.
- Switch between the Ropani and Bigha systems; switching resets the fields and outputs.
- Small **Clear** button to reset the inputs.
- Keyboard navigation that matches the original app:
  - `Enter`, `Space` or `→` moves to the next field.
  - `Backspace` or `←` in an empty field moves to the previous field.
  - Regaining window focus puts the caret back in the first field.
- Toggle between Ropani and Bigha with `Alt+Z` (`⌥Z` on macOS), or reach the segmented control with `Tab`.
- Clear all inputs with `Alt+C` (`⌥C` on macOS).
- Modern fixed-size interface that follows the system light/dark appearance and uses system fonts (SF Pro on macOS, Segoe UI on Windows).
- Anonymous credit line: `from:PI`.

## Development

Requires [Rust](https://rustup.rs) 1.95 or newer.

```sh
cargo run --release    # launch the app
cargo test             # run conversion and formatting tests
```

### Project layout

| Path                          | Purpose                                                                   |
| ----------------------------- | ------------------------------------------------------------------------- |
| `src/lib.rs`                  | Conversion constants, formulas, parsing, number formatting and unit tests |
| `src/app.rs`                  | egui user interface, styling and keyboard handling                        |
| `src/main.rs`                 | Window setup, icon loading and application entry point                    |
| `assets/`                     | Application icons (`icon.ico`, `icon.icns`, `icon.png`)                   |
| `docs/screenshots/`           | Screenshots of the app used in this README                                |
| `scripts/`                    | macOS and Windows packaging scripts                                       |
| `.github/workflows/build.yml` | GitHub Actions CI for macOS/Windows builds and tagged releases            |
| `build.rs`                    | Embeds the icon and version metadata into Windows executables             |

## Building for macOS

Run on a Mac with Xcode Command Line Tools installed:

```sh
./scripts/bundle-macos.sh
```

This builds a release binary and creates:

- `dist/PI Area Converter.app` — ready-to-run app bundle
- `dist/PI-Area-Converter-1.0.0-macOS-arm64.zip` (or `x86_64`) — zipped app bundle

Options:

```sh
./scripts/bundle-macos.sh --universal   # arm64 + x86_64 universal app
./scripts/bundle-macos.sh --dmg         # also create a .dmg disk image
```

For `--universal`, install both targets first:

```sh
rustup target add aarch64-apple-darwin x86_64-apple-darwin
```

The app bundle is ad-hoc signed, which is sufficient for running locally and on Apple Silicon Macs. For distribution to other Macs, sign it with an Apple Developer ID certificate and notarize it; otherwise macOS Gatekeeper will warn on first launch (users can right-click the app and choose **Open**).

## Building for Windows

On Windows, install Rust with the MSVC toolchain and the Visual Studio Build Tools with the **Desktop development with C++** workload. Then run from PowerShell:

```powershell
powershell -ExecutionPolicy Bypass -File scripts\build-windows.ps1
```

This produces:

- `dist\PI Area Converter\PI Area Converter.exe`
- `dist\PI-Area-Converter-1.0.0-Windows-x64.zip`

The Windows executable embeds the application icon and version metadata from `build.rs`. The C runtime is linked statically (see `.cargo/config.toml`), so the `.exe` runs on a clean Windows installation without the Visual C++ Redistributable.

### Cross-compiling for Windows from macOS/Linux

```sh
rustup target add x86_64-pc-windows-msvc
cargo install cargo-xwin
./scripts/build-windows-cross.sh
```

This creates `dist/PI Area Converter/PI Area Converter.exe` and the matching zip. `llvm-rc` or `windres` on `PATH` is needed to embed the icon and version metadata (for example `brew install llvm`; the script finds Homebrew's keg-only LLVM automatically). Without a resource compiler the executable still builds and shows the app's window icon at runtime, but Windows Explorer will show the default executable icon.

## Conversion notes

Conversions follow the Nepal standard customary land-measurement table (Wikipedia: _Nepalese customary units of measurement_):

| Unit                | Square metres | Square feet |
| ------------------- | ------------- | ----------- |
| 1 Ropani (16 Ana)   | 508.74        | 5,476       |
| 1 Ana               | 31.80         | 342.25      |
| 1 Paisa             | 7.95          | 85.56       |
| 1 Dam               | 1.99          | 21.39       |
| 1 Bigha (20 Kattha) | 6,772.63      | 72,900      |
| 1 Kattha (20 Dhur)  | 338.63        | 3,645       |
| 1 Dhur (20 Durkhi)  | 16.93         | 182.25      |
| 1 Durkhi (Dhurki)   | 0.85          | 9.11        |

Exact constants used in `src/lib.rs`:

- `1 sq ft = 0.09290304 m²`
- `1 Ropani = 5,476 sq ft = 508.73704704 m²`
- `1 Bigha = 72,900 sq ft = 6,772.631616 m²`
- `1 Kattha = 3,645 sq ft = 338.6315808 m²`
- `1 Dhur = 182.25 sq ft = 16.93157904 m²`
- `1 Durkhi = 1/20 Dhur = 9.1125 sq ft = 0.846578952 m²`
- `1 m² = 0.3025 Tsubo`
