# Mute button → KEY_MICMUTE bridge for EPOS B 20

Bridges the EPOS B20 mute button to a synthetic `KEY_MICMUTE` event on Linux.
The button sends vendor-defined HID reports that the kernel ignores; this
daemon reads them from `/dev/hidraw` and re-emits `KEY_MICMUTE` via `uinput`.

## Requirements

- Rust toolchain (`rustup` / `pacman -S rust`)
- Linux kernel with `uinput` support (standard on all major distros)

## Install

```
make
sudo make install
systemctl --user daemon-reload
systemctl --user enable --now epos-b20-mute.service
```

## Verify

```
evtest   # pick "epos-b20-mute-bridge", press the mute button
```

You should see `KEY_MICMUTE` press/release pairs on each button press.

## Wire up microphone mute

Bind `XF86AudioMicMute` in your compositor or hotkey daemon to:

```
wpctl set-mute @DEFAULT_SOURCE@ toggle
```

## Uninstall

```
systemctl --user disable --now epos-b20-mute.service
sudo make uninstall
```

## Implementation Note
LLM generated.
