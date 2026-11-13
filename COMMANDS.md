# Crabmotion Command Reference

A quick-reference guide for building, testing, rendering, and working with Crabmotion.

---

## 1. Building & Compiling

### Build the entire workspace
```bash
cargo build
```

### Build in release mode (high performance rendering)
```bash
cargo build --release
```

### Build a specific crate
```bash
# Build the CLI
cargo build -p crabmotion-cli

# Build the compiler
cargo build -p crabmotion-compiler

# Build the IR evaluator
cargo build -p crabmotion-ir
```

### Fast syntax/type checking without codegen
```bash
cargo check
cargo check --all-targets
```

---

## 2. Testing & Quality Assurance

### Run all workspace unit tests
```bash
cargo test
```

### Run tests for a specific crate
```bash
cargo test -p crabmotion-compiler
cargo test -p crabmotion-ir
```

### Run tests with visible console output
```bash
cargo test -- --nocapture
```

### Linter (Clippy)
```bash
cargo clippy --all-targets --all-features
```

### Format codebase
```bash
cargo fmt --all
```

---

## 3. Crabmotion CLI Operations

You can run commands using `cargo run -p crabmotion-cli -- <command>` or via the compiled binary `./target/release/crabmotion`.

### 1. Validate Syntax (`check`)
Parses `.motion` files and reports syntax errors with line/column pointers:
```bash
cargo run -p crabmotion-cli -- check examples/demo.motion
```

### 2. Inspect Timeline IR (`info`)
Prints duration, resolution, frame count, background, and resolved track intervals:
```bash
cargo run -p crabmotion-cli -- info examples/demo.motion
```

### 3. Render Frames (`render`)
# Render in release mode for 10x faster output
cargo run --release -p crabmotion-cli -- render examples/demo.motion -o dist/demo_frames/
```

### 4. Live Visual Preview & Hot Reload (`watch`)
Opens an interactive, resizable preview window that automatically fits any window dimension or tiling layout while preserving the video aspect ratio (with black letterboxing/pillarboxing):

```bash
# Watch the demo project
cargo run -p crabmotion-cli -- watch examples/demo.motion

# Run in release mode for ultra-smooth 60fps preview
cargo run --release -p crabmotion-cli -- watch examples/demo.motion
```

#### Preview Controls:
- **`[Space]`**: Play / Pause playback.
- **`[Left]` / `[Right]`**: Step backward/forward 1 frame (pauses and scrubs).
- **`[R]`**: Rewind playhead to `0.0s`.
- **`[Esc]`**: Close window.
- **Auto Hot-Reload**: Save any edits in `examples/demo.motion`; the preview window instantly reloads the scene in place without losing your playhead scrub position. If a syntax error is introduced, it retains the last valid frame and logs the diagnostic pointer to the console.
Evaluates the scene deterministically at each time step and writes PPM image frames:
```bash
# Render to default directory (dist/)
cargo run -p crabmotion-cli -- render examples/demo.motion

# Render to a custom output directory
cargo run -p crabmotion-cli -- render examples/demo.motion -o dist/demo_frames/

# Render in release mode for 10x faster output
cargo run --release -p crabmotion-cli -- render examples/demo.motion -o dist/demo_frames/
```

---

## 4. Convert Rendered Frames to Video (FFmpeg)

Once frames are rendered into `dist/demo_frames/`:

### Encode to MP4 (H.264, 30fps)
```bash
ffmpeg -framerate 30 -i dist/demo_frames/frame_%05d.ppm -c:v libx264 -pix_fmt yuv420p output.mp4
```

### Encode to WebM (VP9 with alpha support)
```bash
ffmpeg -framerate 30 -i dist/demo_frames/frame_%05d.ppm -c:v libvpx-vp9 -pix_fmt yuva420p output.webm
```

### Encode to high-framerate 60fps MP4
```bash
ffmpeg -framerate 60 -i dist/demo_frames/frame_%05d.ppm -c:v libx264 -pix_fmt yuv420p output_60fps.mp4
```

---

## 5. Textify & AI Workflow Commands

Keep context small and turnaround times down to 1–2 requests.

### Dump Codebase Signatures (Saves 80–90% tokens)
```bash
# Copy symbol signatures to clipboard
textify sigs -c
```

### Dump Specific Subsystem Group
```bash
# Dump only the compiler subsystem
textify start --group=compiler -c

# Dump only the render subsystem
textify start --group=render -c

# Dump the full codebase
textify start -c
```

### Apply AI Patches Atomically
```bash
# 1. Dry run (preview without modifying files)
textify patch _dev/scripts/patch.xml -n

# 2. Apply patch from file
textify patch _dev/scripts/patch.xml

# Or apply directly from clipboard in 1 click:
textify patch -ci
```
