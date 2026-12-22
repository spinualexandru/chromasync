# Chromasync

A Rust CLI that generates consistent theme files for desktop apps and editors from a seed color or wallpaper image.

**Seed/Wallpaper > OKLCH Palette > Template Rules > Theme Files**

## Install

```bash
cargo install chromasync
```

Or build from source:

```bash
cargo build --release -p chromasync
```

Chromasync runs on Linux and Windows. Prebuilt binaries for both are attached to
each [release](https://github.com/spinualexandru/chromasync/releases). The paths
below are for Linux; see the
[Windows guide](https://github.com/spinualexandru/chromasync/blob/main/book/src/guides/windows.md)
for the Windows locations and hook differences.

## Usage

```bash
# Generate from a seed color
chromasync generate --seed "#ff6b6b" --template brutalist --mode dark \
  --targets kitty,alacritty,examples/targets/gtk.toml

# Generate from a wallpaper
chromasync wallpaper --image wallpaper.png --template materialish --mode light \
  --targets kitty,examples/targets/css.toml

# Run the default sync profile from ~/.config/chromasync/config.toml
chromasync sync

# Run a named sync profile
chromasync sync work

# Override the saved profile mode for this sync
chromasync sync --mode light

# Install a custom target and record where its artifacts should be written
chromasync target install --target examples/targets/gtk.toml --outdir ~/.config/gtk-4.0

# Preview palette and tokens without writing files
chromasync preview --seed "#4ecdc4" --template minimal --mode light

# Export tokens as JSON
chromasync tokens --seed "#7c3aed" --template terminal --mode dark --format json

# Batch multiple jobs from a manifest
chromasync batch --file jobs.toml
```

Output is written to `./chromasync` by default.

## Sync

Use `chromasync sync` when you want Chromasync to read a saved profile from
`~/.config/chromasync/config.toml` and write each target to its configured
destination. A profile can use a fixed seed, a fixed wallpaper image, or a
command that returns the current wallpaper path:

```toml
[[configs]]
name = "default"
image_fetch_command = "qs -c noctalia-shell ipc call wallpaper get"
template = "materialish"
mode = "auto"
targets = ["kitty"]
chroma = "industrial"

[[targets]]
name = "kitty"
output_dir = "~/.config/kitty"
overwrite = true

[[hooks]]
name = "reload-kitty"
on = "target:kitty:changed"
filters = ["config:default"]
command = "kitty @ load-config"
```

Run it with:

```bash
chromasync sync          # uses the profile named "default"
chromasync sync work     # uses the profile named "work"
chromasync sync --mode light # overrides the profile mode for this run
chromasync sync --no-hooks   # skips [[hooks]] for this run
```

`mode = "auto"` follows the desktop color-scheme when it can be detected, and
falls back to dark mode.

Hooks run under `sh -c` (`cmd` on Windows) after `chromasync sync` has written every artifact, in
config order. `targets:done` and `target:<name>:done` fire on every successful
sync; `targets:changed` and `target:<name>:changed` fire only when an artifact's
content differed and was written (identical files are left untouched), which
makes them the better fit for reload hooks. Hook commands run from the
directory containing `config.toml` and receive `CHROMASYNC_PROFILE`,
`CHROMASYNC_MODE`, `CHROMASYNC_ARTIFACTS` and related variables. Hooks are
checked before anything is written. If any hook fails, the others still run and
`sync` exits with status 3. See the [sync guide](https://github.com/spinualexandru/chromasync/blob/main/book/src/guides/sync.md#hooks)
for details.

## Installing Targets

Built-in targets can be used by name. Declarative target specs, such as the
examples under [`examples/targets/`](examples/targets/), can be installed into
the user config and assigned an output directory:

```bash
chromasync target install \
  --target examples/targets/gtk.toml \
  --outdir ~/.config/gtk-4.0
```

This copies the target TOML into `~/.config/chromasync/targets/` and records a
matching `[[targets]]` entry in `~/.config/chromasync/config.toml`, keeping the
rest of the file, including comments, as it was. Add
`--overwrite` to replace an existing installed target and mark its generated
artifacts as overwrite-safe during generation.

Once installed, the target can be referenced by name:

```bash
chromasync generate --seed "#4ecdc4" --targets gtk
chromasync sync
```

## Built-in Templates & Targets

| Templates                                         | Targets |
| ------------------------------------------------- | ------- |
| `minimal`, `brutalist`, `terminal`, `materialish` | `alacritty`, `chromium`, `claude`, `codex`, `ghostty`, `google-chrome`, `gtk3`, `gtk4`, `helium-browser`, `herdr`, `hyprland`, `hyprland-lua`, `hyprtoolkit`, `kcolorscheme`, `kitty`, `kvantum`, `limine`, `micro`, `neovim`, `qt5`, `qt6`, `steam`, `vim`, `vscode`, `vscode-insiders`, `windows-terminal`, `zed` |

Additional targets (generic GTK, CSS, Waybar, Foot, Editor) are
available as declarative TOML specs under
[`examples/targets/`](examples/targets/).

```bash
chromasync templates   # list available templates
chromasync targets     # list available targets
```

## Documentation

An [mdBook](https://rust-lang.github.io/mdBook/) is included under `book/`:

```bash
mdbook serve --open       # preview locally
```

To regenerate book source from CLI metadata:

```bash
cargo run -p chromasync-docs -- generate
```

## Development

Building from source requires Rust 1.88 or newer.

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace
cargo run -p chromasync-docs -- generate --check
```

## WebAssembly library

Chromasync can also be built as a browser ESM library. It accepts encoded PNG,
JPEG, or WebP bytes and returns JavaScript objects containing extracted colors
and a complete palette:

```bash
wasm-pack build crates/chromasync-wasm \
  --target web \
  --release \
  --out-dir ../../dist/wasm
```

See the [`chromasync-wasm` crate README](https://github.com/spinualexandru/chromasync/tree/main/crates/chromasync-wasm)
for the typed JavaScript API and browser example.

## Contributing

Pull requests from first-time or otherwise unvouched contributors are automatically closed until a maintainer vouches for the author. This is in place to reduce spammy or low-signal PRs.

If you want to contribute and are not yet vouched, open an issue describing the change you want to make or the area you want to work on. A maintainer can then comment `vouch`, `vouch @user`, `lgtm`, or `lgtm @user` on the issue or PR to add you to the trusted contributor list.

Maintainers can also comment `unvouch` or `denounce` to remove trust or explicitly block an account when needed. The trust list lives in `.github/VOUCHED.td`.

See the [Packaging guide](https://github.com/spinualexandru/chromasync/blob/main/book/src/reference/packaging.md) for release and packaging details.
