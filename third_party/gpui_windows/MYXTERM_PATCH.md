# gpui_windows (Zed 46375fb), vendored and patched by MyXterm

This directory is **`crates/gpui_windows` of Zed** (Apache-2.0, <https://github.com/zed-industries/zed>, revision
`46375fbf64574f01dc08fd2d2998aa7bbb7f0377`, the same revision as every other GPUI crate in `apps/desktop/Cargo.toml`)
with one MyXterm patch. It replaces the git crate through `[patch."https://github.com/zed-industries/zed"]` in the root
`Cargo.toml`. It is GPUI's Windows backend; it compiles to nothing on macOS and Linux.

## What is here, and how to check it

| file | origin |
|---|---|
| everything except the three below | Zed's `crates/gpui_windows` at the revision above, unmodified, then `myxterm.patch` applied |
| `LICENSE-APACHE` | Zed's root `LICENSE-APACHE` at that revision (upstream's crate directory has a symlink to it) |

The crate is Apache-2.0, except `src/alpha_correction.hlsl`, which upstream adapted from Microsoft Terminal under the MIT
licence (its header names the source; unmodified here).
| `myxterm.patch` | the complete MyXterm change, as a unified diff against upstream |
| `MYXTERM_PATCH.md` | this file |

`scripts/vendor/gpui_windows.sh check` fetches that one directory of Zed at that revision (sparse, depth 1), applies
`myxterm.patch` and compares the result with this directory file by file; it also fails when `apps/desktop/Cargo.toml`
pins GPUI at another revision. CI runs it on every push (`security.yml`). The patch's unit tests run on the Windows CI
runner (`ci-desktop.yml`, "Vendored gpui_windows tests"). Every file the patch touches starts with a "Modified by the
MyXterm project" line (Apache-2.0 section 4(b)).

## The patch

1. **`Cargo.toml`**: the keys upstream inherits from Zed's workspace (`edition`, `publish`, dependency versions and
   features) written out with the values in Zed's root `Cargo.toml` at the same revision; of Zed's workspace lints only
   the rustc one (`unexpected_cfgs = "allow"`) is kept, Zed's clippy settings are not (clippy does not run on this copy); the Zed crates it uses
   (`gpui`, `gpui_util`, `collections`, `scheduler`) and `scap` point at the same git revisions as before. Cargo.lock
   resolves to the same packages as without the patch.
2. **`src/direct_write.rs`: aliased text when Windows font smoothing is off** (issue
   [#277](https://github.com/adramelech/MyXterm/issues/277), BUG-128). Upstream reads only `SPI_GETFONTSMOOTHINGTYPE`
   (ClearType or standard), so with "Smooth edges of screen fonts" switched off it still draws grayscale-antialiased
   glyphs, which look soft next to Xshell, conhost or a browser on the same screen. The patch also reads
   `SPI_GETFONTSMOOTHING`; when it is off, monochrome glyphs are rasterized with `DWRITE_RENDERING_MODE1_ALIASED` and
   grid fitting (1-bit coverage, like GDI's non-antialiased text). This applies to all of the app's text, not only the
   terminal, as it does for other Windows programs. Colour glyphs (emoji) keep their antialiasing, and so does a glyph
   requested as subpixel (ClearType) text, which an aliased analysis cannot produce. With smoothing on, nothing
   changes. The setting is read once at start, as upstream reads the smoothing type. A failed query keeps upstream's
   default. Unit tests (`myxterm_text_smoothing_tests`, Windows CI): the decision, and that a Consolas glyph rasterized
   with smoothing off has only 0 and 255 coverage while with smoothing on it has antialiased edges.

## Re-vendoring

When GPUI's revision changes in `apps/desktop/Cargo.toml`: set `ZED_REV` in `scripts/vendor/gpui_windows.env`, copy the
new upstream `crates/gpui_windows` over this directory (keep the three files above), redo both parts of the patch by
hand (the `Cargo.toml` values come from Zed's root `Cargo.toml` at the new revision), run
`scripts/vendor/gpui_windows.sh diff`, then `check`, and the Windows build and tests in CI. Drop the patch once upstream
honours `SPI_GETFONTSMOOTHING` itself.
