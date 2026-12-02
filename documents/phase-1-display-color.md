# Phase 1 · Display color

[Project overview](../README.md) · [ภาษาไทย](phase-1-display-color.th.md)

## Evidence and target

The initial development target is an AMDGPU display on Ubuntu 22.04 with GNOME Wayland, using the `ubuntu/42.9-0ubuntu9-base` branch of the shared Mutter fork. The pinned commit includes the Display Color C implementation, ScreenVeil capture integration, and Ubuntu packaging. [Pinned Mutter revision](../mutter/subprojects/mutter.wrap)

The user's `modetest -M amdgpu -p` excerpts show four sets of CRTC properties for `CTM`, `DEGAMMA_LUT` with `DEGAMMA_LUT_SIZE`, and `GAMMA_LUT` with `GAMMA_LUT_SIZE`. The excerpts give no active monitor mapping or numeric LUT sizes. Test-only acceptance, real commits, physical output, rollback, and coexistence with ScreenVeil capture still need verification in a Wayland session.

## Prototype color path

![Atomic CRTC color path and the reported property evidence](images/display-color-pipeline.svg)

1. The desktop or CLI requests saturation for an active physical display. A versioned session D-Bus API exposes monitor identity, capabilities, preview, confirm, cancel, reset, and effective-state changes. Mutter validates the request and schedules the update through its native atomic backend.
2. Mutter resolves the active connector and its dedicated CRTC, checks the atomic backend and color properties, and validates the exact CRTC update with `DRM_MODE_ATOMIC_TEST_ONLY` without forcing a modeset. The real commit is attempted only after that probe passes.
3. The logical order is `DEGAMMA_LUT` → `CTM` → `GAMMA_LUT`. The saturation transform blends RGB with luminance in the CTM's working color space. At 0% it removes chroma before output correction, and at 100% it adds no transform. The prototype accepts experimental requests up to 150%, subject to the kernel probe. The working space, clipping, and hardware quantization still need validation.
4. Mutter submits the pending preview through its native atomic backend and reports it as active after the real commit returns successfully. It rejects a stale connector or CRTC mapping and leaves the desktop color pipeline active on an unavailable configuration.

### Calibration and Night Light

The prototype changes the CTM and leaves the existing degamma and gamma ramps in place for calibration and Night Light. A CRTC with a CTM owned outside Display Color is unavailable. Reset removes the project's transform and retains the current lookup tables.

Upstream Mutter 42.9 recognizes `GAMMA_LUT` in its native CRTC property table and has an atomic gamma update path. GNOME Settings Daemon 42.2 combines ICC video card calibration curves and Night Light temperature in the gamma ramp. Changes to calibration and Night Light remain part of the runtime validation below. [Mutter 42.9 CRTC properties](https://github.com/GNOME/mutter/blob/42.9/src/backends/native/meta-kms-crtc.c#L373-L401) · [Mutter 42.9 native gamma path](https://github.com/GNOME/mutter/blob/42.9/src/backends/native/meta-crtc-kms.c#L205-L237) · [GNOME settings daemon 42.2 color state](https://github.com/GNOME/gnome-settings-daemon/blob/42.2/plugins/color/gsd-color-state.c#L554-L604)

### Per-monitor state and recovery

- Persist confirmed intent per user and physical monitor. Save a preference only when the EDID identity, connector, and stable GPU device path are available and the identity is unique among connected monitors. A display moved to a different connector requires a new confirmation. Identical EDID data on a replacement display plugged into the same GPU port remains ambiguous. CRTC and blob IDs are runtime handles and may change across topology updates.
- Keep saved intent, a pending preview, and effective state distinct. Scope previews to the client and current compositor configuration, with one active preview per affected CRTC and a compositor-owned confirmation timeout. The CLI preview keeps its session connection open until confirmation or cancellation. Save only after the preview commit completes and the user confirms it. On cancel, timeout, or client exit, restore the last confirmed saturation against the current baseline. With no compatible confirmed setting, restore the baseline. Reset sets the confirmed preference to 100% after the baseline is restored.
- Re-resolve the mapping and re-probe after hotplug, mode changes, suspend/resume, or compositor restart. Reapply saved intent only when the match and probe are valid. Shared-CRTC and tiled displays are unavailable in the prototype. Atomicity is scoped to one DRM device.
- If the real commit is rejected, report failure and leave the saved setting intact. If a rollback fails or completion is uncertain, suspend further edits, report the degraded state, and attempt baseline recovery through Mutter. Provide a way to disable persisted saturation for the next login. Keep offline package recovery available for compositor startup failures.

Mutter tracks which CTM blobs it owns while it runs. After an abrupt compositor exit, a transform can remain active and the next session can report it as externally managed. If the effect survives a new session, reboot the test machine to reset KMS. Use the known-good package set first if the compositor fails to start.

## Validation before release

| Gate | What to demonstrate |
| --- | --- |
| Capability and commit | Record Ubuntu package, kernel, GPU, connector-to-CRTC mapping, mode, color properties and LUT sizes. Record test-only and real commit results separately. Cover unavailable properties, invalid transforms and stale topology. |
| Physical output | Use a known color chart on the physical display and compare baseline, reduced saturation, and approved increases. Check neutral grays, clipping and banding. Use a colorimeter where available for calibrated measurements. A screenshot alone cannot establish a change at scanout. |
| Color preservation | Compare calibration and Night Light with saturation at 100% and at adjusted values. Change the profile and toggle or schedule Night Light during use. Check that reset returns to the current baseline and that repeated previews do not drift. |
| State and recovery | Cover two displays with different values, cloned and tiled configurations, hotplug, mode change, suspend/resume, restart, cancel, timeout, client exit, and commit or rollback failure. Verify recovery without applying a preference to the wrong display. |
| ScreenVeil and presentation | Test a combined package in a Wayland session. Verify local saturation and ScreenVeil's Entire Screen filtering independently and together, including CPU and DMA-BUF capture paths. Record screenshot, shared capture, and direct-scanout behavior as separate observations before making compatibility or performance claims. |

## ScreenVeil coexistence

Display Color uses Mutter's native KMS path. ScreenVeil uses the capture path for window filtering. The pinned fork commit includes both paths with distinct session D-Bus namespaces. The build applies the Ubuntu quilt series and produces one matched set of `mutter`, `mutter-common`, `libmutter-10-0`, and `gir1.2-mutter-10`. Verify both paths in the resulting Wayland session. Before installing, retain the previous known-good set and a matching Ubuntu stock set. Rehearse restoration from a text console before treating the combined packages as ready for use. [ScreenVeil Mutter integration](https://github.com/abdulloh404/screen-veil/blob/2d14f185f8151ad1e936ebf8ec50e5ef0b5f0aca/mutter/README.md)

## References

- [Ubuntu Mutter `42.9-0ubuntu9` source package](https://launchpad.net/ubuntu/+source/mutter/42.9-0ubuntu9)
- [Linux DRM/KMS CRTC color management properties](https://docs.kernel.org/gpu/drm-kms.html#color-management-properties)
- [Linux DRM atomic test-only flag](https://docs.kernel.org/gpu/drm-uapi.html#drm-mode-atomic-test-only)
