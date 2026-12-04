# Patched dependencies

## wgpu-hal

`wgpu-hal` 30.0.2 as published on crates.io, with
[gfx-rs/wgpu#10264](https://github.com/gfx-rs/wgpu/pull/10264) applied to
`src/vulkan/descriptor.rs` (line endings converted to LF first). Without it the
Vulkan backend hits `unreachable!()` when a Mali driver returns
`VK_ERROR_OUT_OF_POOL_MEMORY`, crashing the Android app
([gfx-rs/wgpu#10263](https://github.com/gfx-rs/wgpu/issues/10263)).

Remove this directory and the `[patch.crates-io]` entry in `Cargo.toml` once
Bevy depends on a wgpu-hal release that includes the fix.
