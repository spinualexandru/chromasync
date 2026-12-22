# Windows

Chromasync runs natively on Windows 10 and 11. Install it with
`cargo install chromasync`, or download `chromasync-windows-amd64.exe` or
`chromasync-windows-arm64.exe` from the
[releases page](https://github.com/spinualexandru/chromasync/releases) and
rename it to `chromasync.exe` somewhere on your `PATH`.

The other guides use Linux paths. This page lists what differs.

## Where files live

| Linux | Windows |
| --- | --- |
| `~/.config/chromasync/` | `%APPDATA%\chromasync\chromasync\config\` |
| `~/.local/share/chromasync/` | `%LOCALAPPDATA%\chromasync\chromasync\data\` |

So the sync config is `%APPDATA%\chromasync\chromasync\config\config.toml`, with
`targets\`, `templates\`, and `packs\` next to it.

To keep them elsewhere, set `XDG_CONFIG_HOME` or `XDG_DATA_HOME` to an absolute
path. Chromasync then uses the `chromasync` folder inside it, as on Linux.

## Paths in config files

`/` works as a separator everywhere, and a leading `~/` or `~\` in a target's
`output_dir` expands to your user folder. Environment variables such as
`%APPDATA%` are not expanded. In TOML, write backslashes in single quotes, since
double quotes treat them as escapes:

```toml
[[targets]]
name = "alacritty"
output_dir = '~\AppData\Roaming\alacritty'
overwrite = true
```

## Following the system theme and wallpaper

`mode = "auto"` follows **Settings → Personalization → Colors → Choose your
default app mode**, and uses dark mode if that cannot be read.

This profile uses the current desktop wallpaper:

```toml
[[configs]]
name = "default"
image_fetch_command = '''powershell -NoProfile -Command "[Console]::OutputEncoding = [Text.Encoding]::UTF8; (Get-ItemProperty 'HKCU:\Control Panel\Desktop').WallPaper"'''
template = "materialish"
mode = "auto"
targets = ["alacritty"]
```

Chromasync reads the command's output as UTF-8. Setting `OutputEncoding` as
above keeps paths with non-ASCII characters intact.

## Hooks

Hook commands and `image_fetch_command` run with `cmd /D /S /C` instead of
`sh -c`:

- Refer to variables as `%CHROMASYNC_PROFILE%`, not `$CHROMASYNC_PROFILE`.
- Join commands with `&&` or `&`. `cmd` runs only the first line of a multi-line
  `command`.
- The variables that hold lists, such as `CHROMASYNC_ARTIFACTS`, contain one
  entry per line, which `%...%` cannot handle when there is more than one. Read
  them from PowerShell or a script instead.

```toml
[[hooks]]
name = "list-changes"
on = "targets:changed"
command = '''powershell -NoProfile -Command "$env:CHROMASYNC_CHANGED_ARTIFACTS -split \"`n\" | ForEach-Object { 'changed: ' + $_ }"'''
```

To leave a program running after the hook, use `start`:

```toml
[[hooks]]
name = "start-my-bar"
on = "targets:changed"
command = 'start "" /B my-bar.exe >nul 2>&1'
```

`sync` does not wait for that program, and neither does a caller that captures
Chromasync's output.

## Targets

Every built-in target can be generated on Windows, but those for Linux desktops,
such as Hyprland, GTK, Qt, Kvantum, and KDE, have no use there. Where the
[Targets guide](targets.md) names a Linux directory, use the application's
Windows equivalent, for example:

| Target | Directory |
| --- | --- |
| [`windows-terminal`](targets.md#windows-terminal) | `~/AppData/Local/Microsoft/Windows Terminal/Fragments/chromasync` |
| `alacritty` | `~/AppData/Roaming/alacritty` |
| `neovim` | `~/AppData/Local/nvim/colors` |
| `vim` | `~/vimfiles/colors` |
| `zed` | `~/AppData/Roaming/Zed/themes` |
| `codex` | `~/.codex/themes` |
| `claude` | `~/.claude/themes` |
