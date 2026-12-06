# wgpu-hal 30.0.1, patched for Oxide

Based on crates.io `wgpu-hal` 30.0.1 with changes in `src/gles/egl.rs`,
`src/gles/adapter.rs` and `src/gles/device.rs`.

## Why

On Linux, wgpu-hal only lets the OpenGL (EGL) backend present to a window when
EGL offers a config with `EGL_NATIVE_RENDERABLE`. NVIDIA's proprietary driver
never reports that attribute, so every surface is marked unpresentable, the
adapter fails `is_surface_supported`, and `--graphics-backend opengl` stops with
`Backends(GL): no compatible GPU found`.

## Change

`choose_config` takes a `window_presents` flag. When the EGL display vendor is
`NVIDIA`, a config with `EGL_WINDOW_BIT` counts as presentable, as wgpu already
does for EGL on Windows and Android. Other drivers keep upstream behaviour.

On NVIDIA it also requests a desktop GL 4.5 core context before upstream's 3.3
(falling back to 3.3, then GLES). Mesa upgrades a 3.3 request to its newest core
version, but NVIDIA returns exactly 3.3, so naga targets GLSL 330. wgpu-core's
indirect-validation compute pipelines then fail and `request_device` reports
`Parent device is lost`.

On NVIDIA, `present` also sets the window's draw buffer before its blit. The
context is first made current without a surface, and NVIDIA keeps the resulting
`GL_NONE` draw buffer, so frames are discarded. The buffer is picked from
`GL_DOUBLEBUFFER` (drawing to the front buffer on NVIDIA flickers).

Linux EGL windows request a back buffer and support immediate presentation if
their EGL config allows a zero swap interval. When configuring the surface,
bind it and set the interval to 0 for immediate presentation or 1 for FIFO.
This lets the existing game setting control EGL presentation on configurations
that support both intervals.

## Adreno 305 GLSL ES zero literals

Adreno 305's GLSL ES 3.00 compiler rejects naga's `0u` literal, reporting
`cannot convert from 'const int' to 'uint'` for zero-initialised `uint`
variables and constructor arguments. In `create_shader`, ES shader source now
rewrites the `0u` token to `uint(0)` before compiling. Other unsigned literals
are accepted by the driver, and desktop GL output is unchanged.

## Removing it

Delete this directory and the `[patch.crates-io]` entry in the workspace
`Cargo.toml` once upstream wgpu presents through NVIDIA's EGL on Linux and
handles Linux EGL swap intervals.
