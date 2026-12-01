# Control center architecture

[Project overview](../README.md) · [ภาษาไทย](architecture.th.md)

![Planned module boundaries for Display Color and future GPU features](images/control-center-architecture.svg)

The desktop and CLI are planned clients of a shared control-center interface. The prototype uses Rust and GTK4 for the desktop app, Rust for the CLI and shared D-Bus client, and C for the Mutter changes. Each module supplies its own capabilities, status, and actions through that interface. The display module can be used independently, and each future module can be introduced when its device support and permissions are defined.

| Component | Planned responsibility |
| --- | --- |
| Desktop and CLI | Discover enabled actions, show the reason when an action is unavailable, and distinguish requested, previewed, and confirmed values. |
| Control-center interface | Route requests to the owning module and expose capability and state changes to both clients. Each module validates its own actions. In Phase 1, both clients use the `io.github.abdulloh404.AmdDriverUbuntu.DisplayColor1` interface on the session bus. |
| Display Color | Own per-user display preferences and monitor matching. Request preview, confirmation, reset, and capability details through a versioned session D-Bus interface. |
| Mutter adapter | Translate display requests into compositor operations. Mutter owns the live topology, existing desktop color state, and all atomic KMS updates for the active GNOME session. The adapter reports completion, invalidation, and failures back to clients. |

Display Color's preferences belong to the user session. A request must identify the current monitor and configuration, and the compositor checks both before applying it. Future features that need elevated access can have a separately authorized service and narrow operations. Phase 1 requires no privileged control-center daemon and no standalone process that competes for KMS control.

## Future module boundaries

| Module | Candidate scope |
| --- | --- |
| GPU Monitoring | Read-only usage, temperature, and VRAM telemetry when supported. |
| GPU Tuning | Device-specific clock and power controls with explicit permission, limits, and recovery. |
| Fan Control | Supported fan modes and curves with hardware or firmware defaults for recovery. |
| Gaming Profiles | Per-game preferences routed through available module actions with explicit restore behavior. |

[Phase 1 display design](phase-1-display-color.md)
