# Phase 1 · Display color

[Project overview](../README.md) · [ภาษาไทย](phase-1-display-color.th.md)

## Evidence and target

The initial development target is an AMDGPU display on Ubuntu 22.04 with GNOME Wayland, using the Mutter `42.9-0ubuntu9` source package as the shared baseline with ScreenVeil. The user's `modetest -M amdgpu -p` excerpts show four sets of CRTC properties for `CTM`, `DEGAMMA_LUT` with `DEGAMMA_LUT_SIZE`, and `GAMMA_LUT` with `GAMMA_LUT_SIZE`. This reports property exposure on that machine. The excerpts give no active monitor mapping or numeric LUT sizes. Atomic submission, supported coefficient ranges in hardware, independent behavior across active monitors, and visible color changes are unverified.

## Planned color path

![Planned atomic CRTC color path and the reported property evidence](images/display-color-pipeline.svg)

1. The desktop or CLI requests saturation for an active physical display. A versioned session D-Bus API exposes monitor identity, capabilities, preview, confirm, cancel, reset, and effective-state changes. Mutter validates the request and schedules the update through its native atomic backend.
2. Resolve the active connector and its CRTC or CRTCs in the current configuration, check the atomic backend and color properties, and determine whether the current color state can be preserved. Property discovery alone yields a probe candidate. Use `DRM_MODE_ATOMIC_TEST_ONLY` on the exact proposed CRTC update without forcing a modeset. A passing probe only authorizes attempting the real commit.
3. The logical order is `DEGAMMA_LUT` → `CTM` → `GAMMA_LUT`. The proposed saturation transform blends RGB with luminance in the CTM's working color space. At 0% it removes chroma before output correction, at 100% it adds no transform, and above 100% it increases saturation within a range established by validation. Verify the working space, matrix order, coefficient bounds, DRM S31.32 sign-magnitude encoding, clipping, and hardware quantization before enabling the range.
4. Apply the pending preview through Mutter's normal atomic queue and report it as active only after commit completion. A topology or baseline change between probe and commit invalidates the candidate. Missing capabilities or a rejected configuration disable the feature for that configuration while the existing color pipeline continues to run.

### Calibration and Night Light

Mutter's current desktop color state is the baseline. Keep existing degamma and gamma ramps authoritative, including calibration and Night Light updates. Track the logical baseline independently of the project transform so repeated adjustments never compound. Where a baseline CTM exists, compose only when the stage, working space, and matrix order are known and the combined transform can preserve the desktop behavior. When compatibility is unknown, retain baseline behavior and report saturation as unavailable. Re-evaluate pending requests and active overlays when the active color profile, calibration, or Night Light changes. Reset restores the current desktop baseline, including any baseline CTM, and retains current lookup tables.

Upstream Mutter 42.9 recognizes `GAMMA_LUT` in its native CRTC property table and has an atomic gamma update path. The planned patch adds CTM handling. GNOME Settings Daemon 42.2 combines ICC video card calibration curves and Night Light temperature in the gamma ramp. Verify the integration points against the Ubuntu source and its downstream patches. [Mutter 42.9 CRTC properties](https://github.com/GNOME/mutter/blob/42.9/src/backends/native/meta-kms-crtc.c#L373-L401) · [Mutter 42.9 native gamma path](https://github.com/GNOME/mutter/blob/42.9/src/backends/native/meta-crtc-kms.c#L205-L237) · [GNOME settings daemon 42.2 color state](https://github.com/GNOME/gnome-settings-daemon/blob/42.2/plugins/color/gsd-color-state.c#L554-L604)

### Per-monitor state and recovery

- Persist confirmed intent per user and physical monitor. Use stable EDID identity when unambiguous, with connector and GPU context to disambiguate. Require a fresh selection when a display cannot be matched reliably. CRTC and blob IDs are runtime handles and may change across topology updates.
- Keep saved intent, a pending preview, and effective state distinct. Scope previews to the client and current compositor configuration, with one active preview per affected CRTC and a compositor-owned confirmation timeout. The CLI preview keeps its session connection open until confirmation or cancellation. Save only after the preview commit completes and the user confirms it. On cancel, timeout, or client exit, restore the last confirmed saturation against the current baseline. With no compatible confirmed setting, restore the baseline. Reset sets the confirmed preference to 100% after the baseline is restored.
- Re-resolve the mapping and re-probe after hotplug, mode changes, suspend/resume, or compositor restart. Reapply saved intent only when the match and probe are valid. Shared-CRTC displays can only use one effective transform. Validate tiled monitors across all member CRTCs or leave them unsupported. Atomicity is scoped to one DRM device.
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

## ScreenVeil patch coexistence

Keep the Display Color changes in the Mutter color and native KMS path, and keep ScreenVeil's window filtering in its capture path. Use distinct patch files and session D-Bus namespaces. Pin the same Ubuntu source and downstream patch stack. Check shared build and compositor initialization hooks, then test each patch independently and in a documented combined order. Build one uniquely versioned, internally matched set for the combined configuration with `mutter`, `mutter-common`, `libmutter-10-0`, and `gir1.2-mutter-10`. Before installing, retain the previous known-good set and a matching Ubuntu stock set. Rehearse restoration from a text console before treating the combined packages as ready for use. [ScreenVeil Mutter integration](https://github.com/abdulloh404/screen-veil/blob/2d14f185f8151ad1e936ebf8ec50e5ef0b5f0aca/mutter/README.md)

## References

- [Ubuntu Mutter `42.9-0ubuntu9` source package](https://launchpad.net/ubuntu/+source/mutter/42.9-0ubuntu9)
- [Linux DRM/KMS CRTC color management properties](https://docs.kernel.org/gpu/drm-kms.html#color-management-properties)
- [Linux DRM atomic test-only flag](https://docs.kernel.org/gpu/drm-uapi.html#drm-mode-atomic-test-only)
