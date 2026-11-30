# Video editing examples

Each folder contains a `project.motion` file and, where needed, source video files. Validate a project with:

```sh
cargo run -p crabmotion-cli -- check <folder>/project.motion
```

- `single-clip`: place one source clip on the timeline and control its level and fades.
- `trimmed-clip`: select a six-second range from a source.
- `title-intro`: add an animated title scene before footage and fade the clip audio in.
- `two-shot-cut`: sequence two clips end to end.
- `crossfade-reel`: cross-dissolve two clips, mix an additional track, and add a rounded PiP overlay.
- `split-screen`: arrange two clips side by side, layer a third clip as PiP, and mix audio with fades and panning.

The examples demonstrate audio tracks and embedded clip audio, static and animated volume, muting, fades, split-screen sizing, anchored overlays, scaling, rounded corners, z-index, blend modes, and cross-dissolves. Media paths are relative to each `project.motion` file.
