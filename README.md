# AMD Driver Ubuntu

[ภาษาไทย](README.th.md)

AMD Driver Ubuntu is a planned control center for AMD GPUs on Ubuntu. It works with the system AMDGPU kernel driver. The first milestone is an independent saturation setting for each supported display on GNOME Wayland.

**Phase 1 prototype.** The initial target is Ubuntu 22.04, GNOME Wayland, and Mutter 42.9. The shared `ubuntu/42.9-0ubuntu9-base` branch of the Mutter fork includes the Display Color C implementation and ScreenVeil capture integration. [Mutter fork](https://github.com/abdulloh404/mutter/tree/ubuntu/42.9-0ubuntu9-base)

![Planned display color path from desktop or CLI through Mutter and DRM/KMS to a monitor](documents/images/display-color-pipeline.svg)

## Phase 1

- Adjust, preview, confirm, and reset saturation per supported monitor.
- Use Mutter's native DRM/KMS atomic path and the CRTC color transformation matrix (CTM).
- Preserve the desktop's calibration and Night Light. Disable saturation for a configuration if the compatible color path cannot be established.
- Build Display Color and ScreenVeil capture from the same source revision into one matching Mutter package set.

The prototype probes one connected AMDGPU output per CRTC and leaves the desktop’s lookup tables in place. Shared or tiled outputs and CRTCs with a CTM managed elsewhere are unavailable. The 0–150% request range is experimental and each adjustment must pass the kernel probe.

The user's `modetest` output shows `CTM`, `DEGAMMA_LUT`, and `GAMMA_LUT` on four CRTCs. Test-only acceptance, real commits, physical output, rollback, and coexistence with ScreenVeil capture still need verification in a Wayland session.

## Build

The desktop app and CLI use Rust 1.92 or later and GTK 4.6. On Ubuntu 22.04 the GTK development package is `libgtk-4-dev`.

```sh
make build
```

Install the Ubuntu Mutter build dependencies and use `make mutter-build` to compile the Mutter integration. Meson downloads the pinned commit from `abdulloh404/mutter`. The build exports it to a fresh directory under `target/` and applies the Ubuntu quilt series. [Pinned revision in mutter.wrap](mutter/subprojects/mutter.wrap)

```sh
make mutter-build
```

### Build packages for Display P1

Build the desktop and CLI and a matched Mutter package set in one command.

```sh
make build MUTTER_PACKAGE=1
```

The build writes four matching `.deb` files under `target/mutter-packages/` and prints their directory. Use `mutter`, `mutter-common`, `libmutter-10-0`, and `gir1.2-mutter-10` from the same build. Run `make mutter-package` to build just the four Mutter packages.

Run `make mutter-install` to build and install the four Mutter packages together using APT. Then sign out and sign in again to load the new Mutter version in your Wayland session. Keep a known-good set of all four packages available from a text console before installing, so you can restore it if GNOME fails to start. [ScreenVeil package recovery procedure](https://github.com/abdulloh404/screen-veil/blob/2d14f185f8151ad1e936ebf8ec50e5ef0b5f0aca/mutter/README.md#back-up-and-restore-ubuntu-packages)

Run `make install` to build and install the desktop app and CLI for the current user. The binaries go to `~/.local/bin` and the **AMD Driver Ubuntu** launcher goes to `$XDG_DATA_HOME/applications` (default `~/.local/share/applications`).

After signing in to a Wayland session with a compatible Display Color Mutter build, run `make run` to open the desktop app or `target/debug/amd-driverctl list`. The CLI also supports `preview MONITOR PERCENT` with interactive confirmation and `reset MONITOR`. Use the current monitor ID returned by `list`.

The service stores confirmed preferences in `$XDG_CONFIG_HOME/amd-driver-ubuntu/display-color.ini`. To disable the service and automatic reapplication for the next GNOME session, create the file `disable-display-color` in the same directory before signing in. If `XDG_CONFIG_HOME` is unset, the directory is under `~/.config`.

## Design documents

- [Phase 1 design, evidence, validation, and rollback](documents/phase-1-display-color.md)
- [Control center architecture](documents/architecture.md), with future module boundaries for GPU monitoring, GPU tuning, fan control, and gaming profiles
