# Crabmotion 🦀🎬

**Crabmotion** is a native, code-driven motion graphics and video editing engine written from scratch in pure Rust.

It replaces heavy, non-deterministic browser runtimes (Chromium, Puppeteer, WebViews) with a high-performance, deterministic evaluation pipeline designed for speed, reproducible exports, and real-time live preview.

---

## ✨ Features

- ⚡ **100% Rust Core:** Zero Electron, zero Chromium runtime overhead. Instant startup and minimal memory footprint.
- ⏱️ **Deterministic Time-Indexed Frame Evaluation:**
  $$\text{Frame}(t) = \text{Evaluate}(\text{TimelineIR}, t)$$
  Every frame is a pure, immutable function of timestamp $t$. Jump, scrub, or render any arbitrary slice of time without simulating prior frames.
- 📐 **Integrated Flexbox Layout:** Powered by `taffy` to compute responsive boxes, text hierarchies, padding, and gaps.
- 🔤 **Fast Glyphs & Typography:** Font rasterization via `fontdue` with fallback bitmap fonts baked directly into the binary.
- 🖥️ **Adaptive Live Preview (`watch`):**
  - Instant file hot-reloading with playhead position lock.
  - Interactive letterboxed / pillarboxed display that scales fluidly with tiled window managers (e.g., Pop!_OS, i3, Sway).
  - Diagnostic error retention (preserves the last valid frame on compiler errors while pointing to the exact line and column).
- 🎥 **FFmpeg Stream Pipeline:** Direct RGBA pipe into an FFmpeg child process for high-speed hardware/software video encoding (`.mp4`, `.webm`, `.mov`).
- 🎨 **VSCode Language Extension:** First-class syntax highlighting, code blocks, and custom crab file badges for `.motion` source files.

---

## 🏗️ Architecture

```text
       examples/demo.motion
                │
                ▼
      ┌───────────────────┐
      │ Compiler Frontend │ ─── Tokenizer, Parser, Diagnostics, AST
      │ (crabmotion-compiler)
      └───────────────────┘
                │
                ▼
      ┌───────────────────┐
      │ Timeline Resolver │ ─── Normalize sequence, tracks, springs, easing
      │  (crabmotion-ir)  │
      └───────────────────┘
                │
         Timeline IR @ Time t
                │
       ┌────────┴────────┐
       ▼                 ▼
┌──────────────┐  ┌──────────────┐
│ Layout Pass  │  │ Raster Engine│
│   (taffy)    │  │  (fontdue)   │
└──────────────┘  └──────────────┘
       │                 │
       └────────┬────────┘
                ▼
    ┌───────────────────────┐
    │ Compositor / Renderer │
    │  (crabmotion-render)  │
    └───────────────────────┘
          │           │
          ▼           ▼
   ┌─────────────┐ ┌───────────────┐
   │ Live Window │ │  FFmpeg Pipe  │
   │  (minifb)   │ │ (Video Export)│
   └─────────────┘ └───────────────┘
```

### Workspace Crates

| Crate | Purpose |
| :--- | :--- |
| `crates/crabmotion-cli` | CLI entry point (`check`, `info`, `render`, `watch`). |
| `crates/crabmotion-compiler` | Lexer, parser, AST definition, and terminal diagnostic spans. |
| `crates/crabmotion-ir` | Resolved timeline, scene graph, spring dynamics solvers, and easing curves. |
| `crates/crabmotion-layout` | Taffy layout engine bridge for Flexbox resolution. |
| `crates/crabmotion-render` | Software rasterizer, font rendering, PPM exporter, and FFmpeg raw video pipe. |
| `crates/crabmotion-preview` | Live visual preview surface with responsive letterboxing and hot-reload. |

---

## 🚀 Quick Start

### 1. Prerequisites

- **Rust toolchain** (1.75+ recommended):
  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  ```
- **FFmpeg** (for video exports):
  ```bash
  sudo apt install ffmpeg   # Ubuntu / Pop!_OS / Debian
  ```

### 2. Build

```bash
# Build workspace in release mode
cargo build --release
```

---

## 💻 CLI Usage

All commands can be invoked using `cargo run -p crabmotion-cli -- <command>` or via the compiled binary `./target/release/crabmotion`.

### 1. Validate Syntax (`check`)
Checks `.motion` files for syntax errors with line/column pointers:
```bash
cargo run -p crabmotion-cli -- check examples/demo.motion
```

### 2. Inspect Timeline IR (`info`)
Displays scene resolution, duration, FPS, and resolved track intervals:
```bash
cargo run -p crabmotion-cli -- info examples/demo.motion
```

### 3. Live Visual Preview & Hot Reload (`watch`)
Opens an interactive, resizable preview window that automatically fits any window dimension or tiling layout while preserving video aspect ratio:
```bash
cargo run --release -p crabmotion-cli -- watch examples/demo.motion
```

#### Window Controls:
- **`[Space]`**: Play / Pause playback.
- **`[Left]` / `[Right]`**: Step backward/forward 1 frame (pauses and scrubs).
- **`[R]`**: Rewind playhead to `0.0s`.
- **`[Esc]`**: Exit preview window.
- **Hot-Reload**: Edit and save `demo.motion` in your editor; the preview instantly updates without resetting your scrub position.

### 4. Render to Video (`render`)
Renders the scene directly into an MP4 video file via the built-in FFmpeg pipe:
```bash
cargo run --release -p crabmotion-cli -- render examples/demo.motion -o output.mp4
```

Or render into an image frame sequence (`.ppm`):
```bash
cargo run --release -p crabmotion-cli -- render examples/demo.motion -o dist/frames/
```

---

## 📝 Syntax Example (`.motion`)

```motion
project {
    resolution: 1280x720
    fps: 30
    background: #0d0f18
}

// Scene 1: Animated Header Card
box {
    duration: 2.5s
    direction: column
    align_items: center
    justify_content: center
    gap: 24px
    padding: 60px
    background: #1e2238
    radius: 16px
    opacity: spring(from: 0.0, to: 1.0, stiffness: 220, damping: 18)

    text("CRABMOTION") {
        font_family: "Inter"
        font_weight: bold
        font_size: 48px
        color: #ffffff
    }

    text("Code-First Native Video Engine") {
        font_family: "Inter"
        font_weight: regular
        font_size: 24px
        color: #7b88a8
    }
}

// Transition overlapping previous scene by 0.5s
transition cross_dissolve(duration: 0.5s)

// Scene 2: Secondary Content
box {
    duration: 3.0s
    direction: column
    padding: 40px
    background: #232742
    opacity: 1.0

    text("Zero Chromium overhead. 100% Rust.") {
        font_family: "Inter"
        font_size: 24px
        color: #61afef
    }
}
```

---

## 🔌 VSCode Extension

Crabmotion includes a bundled syntax highlighting and language extension located in `editors/vscode/crabmotion`.

### Install in 1 Command (Ubuntu / Linux)

```bash
# Link extension directly to your VSCode profile
ln -s "$(pwd)/editors/vscode/crabmotion" ~/.vscode/extensions/crabmotion
```

Reload VSCode (`Ctrl + Shift + P` -> `Developer: Reload Window`), and `.motion` files will immediately receive syntax coloring and custom crab file badges.

---

## 📄 License

Distributed under the MIT License.
