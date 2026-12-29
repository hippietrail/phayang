<p align="center">
  <img src="banner.jpg" alt="ພະຍາງ (Phayang) — Lao Syllable & Tone DAG Debugger" width="100%">
</p>

# ພະຍາງ (Phayang)

**Lao Syllable & Tone DAG Debugger** — A Rust + WebAssembly parser and interactive browser visualizer for Lao syllabification and tone rules.

## Features

- **DAG Syllabification & Step Debugger** — Parses unsegmented Lao text into a directed acyclic graph of candidate syllables, with `Run Full` and single-step (`Prev` / `Next`) inspection and a collapsible trace log.
- **Mark-Order Validation** — Toggle between `Super-Strict` (canonical mark ordering only) and `Lenient` modes, with warnings for non-canonical input sequences.
- **4-Way Tile Visualization** — Tiles with Chao tone bars, a clickable legend, and 4 color-coding modes (including Derived Tone).
- **Web Audio Melody Synth & Font Picker** — Synthesizes pitch contours for parsed syllables with live `Pitch`, `Length`, and `Gap` sliders, alongside a local Lao font detector.

## Project Structure

```text
├── src/          # Rust syllabification, tone derivation, and vowel/rhyme matching (vowels.rs)
├── build.sh      # Compiles the Rust crate to WebAssembly
├── index.html    # UI layout and controls
├── style.css     # Dark-mode tile grid and theme styling
└── app.js        # WASM bindings, DAG stepper, font detector, and Web Audio synth
```

## Build & Run

1. **Compile the WASM bundle:**
   ```sh
   ./build.sh
   ```

2. **Serve the directory locally** (browsers block WASM module loading over `file://`):
   ```sh
   python3 -m http.server 8000
   ```

3. Open `index.html` in your browser.
