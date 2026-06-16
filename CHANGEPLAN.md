# CHANGEPLAN: neolink-ib — slimmed-down Neolink for Reolink E1 Zoom

> **Hard fork** of [QuantumEntangledAndy/neolink](https://github.com/QuantumEntangledAndy/neolink).
> AGPL-3.0 preserved. Binary renamed `neolink-ib`.

## 1. Goal & scope

Produce a focused hard fork of Neolink that supports a **single class of camera** — the
mains-powered, LAN-attached, Baichuan-only PTZ camera (validated against a **Reolink
E1 Zoom**, firmware `v3.1.0.3382`). The result should:

- Bridge the camera's Baichuan (port 9000) stream to **RTSP** (primary use case).
- Keep the LAN-relevant control commands: **PTZ + zoom**, **talk-back**, **snapshot**,
  **status LED**, **reboot**.
- Connect via **direct TCP only** (static IP + port 9000; no UDP/P2P/relay).
- **Drop** everything tied to other hardware classes or off-LAN operation: MQTT bridge,
  Reolink-cloud P2P discovery (remote/map/relay), all UDP (local broadcast, P2P, udpsource),
  battery, PIR, floodlight, siren, email/push notification helpers.
- Require **GStreamer** (mandatory; RTSP/RTP depends on it).

Non-goals: supporting battery cameras, cellular cameras, NVRs, multi-channel devices,
cloud relay, or any UDP transport. These are explicitly out of scope and their code is
removed.

### Scope decisions (reconciled with prior discussion)

| Capability | Decision | Rationale |
|---|---|---|
| RTSP bridge | **Keep** | Primary use |
| PTZ + zoom | **Keep** | E1 Zoom supports it |
| Talk-back (audio) | **Keep** | E1 Zoom has `audioTalk` |
| Snapshot (`image`) | **Keep** | Useful, cheap |
| Status LED | **Keep** | Small, works |
| Reboot | **Keep** | Universal, trivial |
| MQTT | **Drop** | ~2500 lines, off-scope |
| Battery | **Drop** | E1 is mains-powered |
| PIR | **Drop** | No PIR sensor |
| Floodlight / siren | **Drop** | Not present on E1 |
| Email / push notifications | **Drop** | Off-LAN / off-scope |
| P2P remote/map/relay discovery | **Drop** | Cloud, off-LAN |
| Local TCP discovery | **Keep** | Primary connection path |
| Local UDP broadcast discovery | **Keep (optional)** | Cheap fallback if no static IP |

> Note: this is **not** a "delete every subcommand except rtsp" plan. We keep the
> handful of control commands that are meaningful for an E1 Zoom on a LAN.

## 2. Guiding principles

1. **Hard fork.** No plan to track upstream; deletions are permanent. Documentation and
   binary names reflect the fork (`neolink-ib`).
2. **Core protocol crate (`neolink_core`) pruned aggressively.** Drop all UDP (`bcudp/`,
   `udpsource.rs`, local broadcast discovery), all P2P/relay. Keep only the BC wire layer,
   TCP transport, and high-level commands relevant to the E1 Zoom.
3. **No runtime model checks.** Neolink already negotiates capabilities via `AbilityInfo`
   / `Support` XML. We preserve that; the E1 simply won't advertise battery/PIR/etc.
4. **Edits before deletes.** Several modules are coupled (notably `config.rs` →
   `crate::mqtt::Discoveries`). Always sever imports before removing target dirs so the
   tree keeps compiling at each step.
5. **Compile green after every phase.** Each phase below ends in a buildable state.
6. **GStreamer mandatory.** No `gstreamer` feature flag — RTSP is the sole output path.
7. **Behavioral parity** for the kept features: validate RTSP main/sub, PTZ, zoom, talk,
   snapshot against the real camera at `192.168.1.246:9000`.

## 3. Current architecture (reference)

```
neolink/
├── Cargo.toml                  # bin "neolink"; features: default=[gstreamer], pushnoti
├── crates/
│   ├── core/                   # neolink_core — Baichuan protocol lib (KEEP, prune discovery)
│   ├── decoder/                # standalone AES decoder CLI        (DROP from workspace)
│   ├── pushnoti/               # FCM push listener bin             (DROP)
│   └── mailnoti/               # SMTP listener bin                 (DROP)
└── src/
    ├── main.rs / cmdline.rs    # subcommand dispatch               (EDIT)
    ├── config.rs               # config structs                   (EDIT — sever mqtt import)
    ├── utils.rs                # connect_and_login, AddressOrUid   (EDIT — force TCP/local)
    ├── common/                 # NeoReactor/NeoCam/instance/...    (KEEP, minus pushnoti)
    ├── rtsp/                   # GStreamer RTSP server             (KEEP)
    ├── mqtt/                   # MQTT bridge                       (DROP)
    ├── ptz/ talk/ image/       # KEEP (E1-relevant)
    ├── statusled/ reboot/      # KEEP
    ├── battery/ pir/ services/ users/   # DROP
    └── errors.rs               # already dead (DROP)
```

Key facts that shape the plan (from source audit):

- **`rumqttc` and `src/mqtt/` are NOT feature-gated** — always compiled today. An
  RTSP-only build *requires source edits*, not just a Cargo feature toggle.
- **`src/config.rs:1`** does `use crate::mqtt::Discoveries;` — the single tightest coupling
  forcing `mqtt/` to exist. Must be cut first.
- **`src/errors.rs`** and **`src/rtsp/adpcm.rs`** are already dead (not declared in any
  `mod`); deleting them changes nothing.
- **`pushnoti`** is a default-off feature; its `#[cfg]` blocks already compile out. Deleting
  files is cosmetic unless we also drop the feature.
- **P2P discovery requires a UID**; the entire UDP block in `find_camera()` is gated on
  `options.uid.is_some()`. Direct TCP (port 9000) is gated only by `ConnectionProtocol`,
  independent of `DiscoveryMethods`.
- **`common/` is MQTT-agnostic** — removing MQTT does not break the reactor/instance
  framework. The only `crate::mqtt` references are in `config.rs`, `cmdline.rs`, `main.rs`,
  `errors.rs`.

## 4. Target architecture

```
neolink/
├── Cargo.toml                  # binary "neolink-ib"; gstreamer mandatory; no pushnoti
├── crates/
│   └── core/                   # neolink_core — TCP-only; bcudp/, udpsource.rs, P2P gone
└── src/
    ├── main.rs / cmdline.rs    # subcommands: rtsp(+default), ptz, talk, image, status-light, reboot
    ├── config.rs               # mqtt structs gone; discovery removed; address required
    ├── utils.rs                # TCP only (Tcp protocol, Address only)
    ├── common/                 # reactor, neocam, camthread, instance(+gst), mdthread, usecounter
    └── rtsp/                   # unchanged (minus dead adpcm.rs / gst/shared.rs)
```

## 5. Phased implementation plan

Each phase is independently committable and must build (`cargo build`) and pass
`cargo clippy` before moving on.

### Phase 0 — Baseline & safety net
- Create branch `slim/e1-zoom` off `master`.
- Record a working baseline: build upstream, run `neolink rtsp` against `192.168.1.246`,
  capture `ffprobe` output of main+sub streams, exercise `ptz`, `image`, `talk`,
  `status-light`, `reboot`. Save outputs to `docs/baseline-e1.md` for regression checks.
- Confirm toolchain: `cargo --version`, GStreamer + `gst-rtsp-server` present.

### Phase 1 — Sever MQTT coupling (edit-only, still compiles)
Goal: make `mqtt/` deletable without breaking the build.

1. `src/config.rs`
   - Remove line 1 `use crate::mqtt::Discoveries;`.
   - Remove `MqttServerConfig` (54–70) and `validate_mqtt_server` (285–293).
   - Remove `Config.mqtt` field (38–39).
   - Remove `CameraConfig.mqtt` field (154–156) and `default_mqtt` (303–315).
   - Remove `MqttConfig` (233–276), `MqttDiscoveryConfig` (278–283).
   - `Discoveries` is only referenced by `MqttDiscoveryConfig.features`; it drops cleanly.
2. `src/cmdline.rs`
   - Remove `Mqtt` (28) and `MqttRtsp` (29–30) variants.
3. `src/main.rs`
   - Remove `mod mqtt;` (45).
   - Remove `Mqtt` (127–129) and `MqttRtsp` (130–136) match arms.
   - Replace the gstreamer-OFF default arm (98–106, which runs `mqtt::main`) — for now,
     make the default command `Rtsp` regardless of feature, or make gstreamer
     non-optional (see Phase 5). Simplest: delete the `#[cfg(not(feature="gstreamer"))]`
     default arm and keep only the gstreamer-ON default (90–97).
4. Build green. **Do not delete `src/mqtt/` yet** — only after this compiles.

### Phase 2 — Delete MQTT + off-scope subcommands
1. Delete directories:
   - `src/mqtt/`
   - `src/battery/`, `src/pir/`
   - `src/services/`, `src/users/` *(optional — see note)*
2. `src/cmdline.rs`: remove `Battery`, `Pir`, `Services`, `Users` variants (and
   `StatusLight`/`Reboot`/`Ptz` stay).
3. `src/main.rs`: remove the corresponding `mod` decls (39 battery, 46 pir, 51 services,
   55 users) and match arms (117–119 pir, 141–143 battery, 144–146 services, 147–149 users).
4. `Cargo.toml`: remove `rumqttc` (line 36) now that all references are gone.
5. Build green; `cargo clippy` for unused imports.

### Phase 3 — Drop push/email helper crates & pushnoti feature
1. `Cargo.toml`:
   - Remove `pushnoti` feature block (59–63) and deps `fcm-push-listener`, `dirs`, `md5`
     (lines 23, 21, 31).
   - Trim `[workspace] members` (9–12) to `members = ["crates/core"]`.
2. Delete `crates/pushnoti/`, `crates/mailnoti/`, `crates/decoder/`.
3. Delete pushnoti source in the binary:
   - `src/common/pushnoti.rs`, `src/common/instance/pushnoti.rs`.
   - In `src/common/mod.rs` remove the `#[cfg(feature="pushnoti")] mod pushnoti;` lines
     (5–6, 14–15).
   - The `#[cfg(feature="pushnoti")]` blocks in `reactor.rs` / `neocam.rs` / `instance.rs`
     compile out automatically; physically remove them for cleanliness (reactor 8–9,
     21–22, 44–47, 81–84, 124–151; neocam 26–27, 41–42, 56–57, 86–87, 138–145, 252–302;
     instance 25–26).
4. `src/config.rs`: remove `push_notifications` field (216–217) and any pushnoti-only
   config (`idle_disconnect` may stay; it's generic).
5. Build green.

### Phase 4 — Prune `neolink_core` to TCP-only (drop all UDP/P2P)
Goal: remove Reolink-cloud code paths AND all UDP transport (local broadcast, P2P relay,
`bcudp/`, `udpsource.rs`). Keep only direct TCP connection on port 9000.

1. `crates/core/src/bc_protocol.rs` — `find_camera()` (143–316):
   - Keep TCP block (144–172) verbatim.
   - Delete the ENTIRE UDP block (174–311) — local broadcast, P2P registration, all of it.
     `find_camera` will only try TCP.
   - Delete `CameraLocation::Udp` variant (137) and its handling in `new()` (341–351);
     `CameraLocation` becomes a one-variant enum (or just `SocketAddr`).
2. `crates/core/src/bc_protocol/connection/discovery.rs`:
   - **Keep only** `Discovery::check_tcp` (1079–1111) — the TCP probe that sends a dummy
     legacy login. This is the sole discovery function needed.
   - **Delete everything else**: `P2P_RELAY_HOSTNAMES`, `RegisterResult`, `UidLookupResults`,
     `Discoverer` struct and all methods, `Discovery` methods (`new`, `get_registration`,
     `local`, `remote`, `map`, `relay`), all helper functions (`valid_ip`, etc.),
     `get_broadcasts`, `ConnectResult`, and the P2P doc-comment block (1293–1563).
   - The file shrinks from 1563 lines to ~55 (only `check_tcp` + its imports).
   - Check whether `check_tcp` still needs the `Discovery` struct or can become a free fn.
3. `crates/core/src/bc_protocol/connection/udpsource.rs`: **delete entire file.**
4. `crates/core/src/bc_protocol/connection/mod.rs`:
   - Remove `udpsource` module decl (15) and all `UdpSource` / `DiscoveryResult` exports
     (17–33).
5. `crates/core/src/bcudp/` (8 files, ~1275 lines): **delete entire module.**
   - Remove `pub mod bcudp;` from `crates/core/src/lib.rs` (67).
6. `crates/core/src/bc_protocol/resolution.rs`:
   - `DiscoveryMethods` (13–48): collapse to `None` only (no `Local`, no `Relay`).
     Serde alias can stay for TOML back-compat but any non-`None` value should be
     ignored/mapped to `None`.
   - `SocketAddrOrUid` (51–56): drop `Uid` variant — pure `SocketAddr` only.
   - `ToSocketAddrsOrUid`: drop the UID-producing impls (str 81–105, String 107–131);
     keep only the pure SocketAddr impls.
   - Remove `DiscoveryMethods` import from `bc_protocol.rs` if not needed elsewhere.
7. `crates/core/Cargo.toml`: remove `get_if_addrs` dependency (only used by `get_broadcasts`
   in UDP discovery).
8. Build green; run `cargo test -p neolink_core`. Fix/remove tests that reference
   deleted types.

Estimated savings in `neolink_core`: ~3500+ lines (udpsource ~800, bcudp ~1275,
discovery.rs ~1500, resolution.rs ~80, bc_protocol.rs ~140).

### Phase 5 — Mandatory GStreamer + TCP-only connection defaults
1. `Cargo.toml`:
   - Remove the `gstreamer` feature (49–57); move all gstreamer deps to unconditional
     `[dependencies]`.
   - Drop the `default` feature line; remove `pushnoti` if still present.
   - Remove `byte-slice-cast` (only gated by gstreamer).
2. `src/config.rs`:
   - Remove `discovery` field (162–163) from `CameraConfig` and `default_discovery` (321–323)
     entirely — no discovery choices needed with TCP-only.
   - Simplify "at least one of address/uid" validation (528–535) to **address required**;
     drop `uid` field.
   - Remove `StreamConfig::as_stream_kinds()` `#[cfg(feature="gstreamer")]` gate (104);
     make it plain code.
3. `src/utils.rs`:
   - `connect_camera`: change `protocol` from `TcpUdp` to `Tcp` (line 96). Remove
     `discovery` parameter.
   - `AddressOrUid` (23–29): drop `Uid` variant → plain `Address(SocketAddr)`.
4. `src/main.rs`:
   - Remove all `#[cfg(feature = "gstreamer")]` gates from module decls and imports.
   - Remove the gstreamer-OFF default arm (98–106) entirely; default → `rtsp` always.
5. `src/cmdline.rs`:
   - Remove `#[cfg(feature = "gstreamer")]` gates from `Rtsp`, `Talk`, `Image` variants.
6. Build green; smoke-test against the camera.

### Phase 6 — Cleanup, rename & polish
1. Delete dead files: `src/errors.rs`, `src/rtsp/adpcm.rs`, `src/rtsp/gst/shared.rs`.
2. Rename binary from `neolink` to `neolink-ib`:
   - `Cargo.toml`: change `name = "neolink"` → `"neolink-ib"`.
   - All `use neolink::*` / `use crate::*` paths stay the same (crate-internal).
   - Update `docs/`, `README.md`, `docker/`, `sample_config.toml` references.
3. `cargo clippy --all-targets -- -D warnings`; fix unused code surfaced by removals.
4. Update `sample_config.toml`: remove mqtt/battery/pushnoti/discovery examples; show a
   minimal E1 config (name, `address = "192.168.1.246:9000"`, username, password).
5. Update `README.md` to describe the hard fork, slimmed scope, and supported commands.
6. Drop `Dockerfile`/`docker/` unless Docker is explicitly desired.

## 6. Resulting subcommand surface

```
neolink-ib rtsp        --config <f>            # default command
neolink-ib ptz         --config <f> <cam> ...  # pan/tilt/zoom/preset
neolink-ib talk        --config <f> <cam> ...  # audio push
neolink-ib image       --config <f> <cam> ...  # snapshot to file
neolink-ib status-light --config <f> <cam> [on|off]
neolink-ib reboot      --config <f> <cam>
```

(`mqtt`, `mqtt-rtsp`, `battery`, `pir`, `services`, `users` removed.)

## 7. Config schema (after)

```toml
bind = "0.0.0.0"
bind_port = 8554

[[cameras]]
name = "e1zoom"
address = "192.168.1.246:9000"   # required; direct TCP, port defaults to 9000
username = "admin"
password = "..."
max_encryption = "Aes"            # default; E1 Zoom uses AES-128-CFB
stream = "all"                    # all | main | sub
```

Removed keys: `mqtt`, `[mqtt]`, `discovery`, `uid`, `enable_battery`, `enable_floodlight`,
`push_notifications`, `pause`, `idle_disconnect`, `channel_id`, `push_notifications`,
and all relay/remote/map/P2P semantics. `address` is now required (was optional alongside
`uid`).

## 8. Dependency impact

**Binary crate:** removed `rumqttc`, `fcm-push-listener`, `dirs`, `md5`. GStreamer deps
moved to unconditional (no feature gate). Workspace members trimmed to `crates/core` only;
`crates/decoder`, `crates/pushnoti`, `crates/mailnoti` deleted.

**`neolink_core`:** removed `get_if_addrs`. Whole `bcudp/` module and `udpsource.rs` gone.

Kept heavy deps: `gstreamer*` (4 crates, mandatory), `tokio`, `quick-xml`, `neolink_core`.

**Estimated source reduction: ~8,000–9,000 lines** removed:
- MQTT: ~2500 lines
- P2P+UDP infrastructure (bcudp/, udpsource.rs, discovery.rs bulk): ~3500 lines
- Helper crates (pushnoti/mailnoti/decoder): ~700 lines
- Subcommands (battery/pir/services/users): ~400 lines
- Dead files + pushnoti infra + config bloat: ~600 lines

## 9. Testing & validation

Per kept feature, validate against `192.168.1.246:9000`:

1. **RTSP**: `ffprobe rtsp://127.0.0.1:8554/e1zoom` (main: H.264 2560×1920) and
   `/e1zoom/sub`. Compare codec/resolution to Phase-0 baseline.
2. **PTZ**: `neolink-ib ptz ... control 32 left|right|up|down`, `zoom 2.5`, preset
   list/goto. Confirm physical movement.
3. **Talk**: push an ADPCM/wav sample; confirm audio out of the camera.
4. **Snapshot**: `neolink-ib image ... --file-path /tmp/snap.jpg`; verify JPEG.
5. **Status LED / Reboot**: toggle LED; reboot and confirm reconnect/backoff works.
6. **Reconnect**: pull network briefly; confirm `camthread` reconnects (TCP only, no relay/udp).
7. **Regression gate**: `cargo build`, `cargo clippy -D warnings`,
   `cargo test -p neolink_core`.

CI: keep the existing GitHub Actions build for `x86_64` Linux at minimum; drop
matrix entries for the removed helper binaries.

## 10. Open decisions — RESOLVED

All resolved by discussion, reflected in the plan above:

1. **Keep `services` + `users` subcommands?** → **Drop.**
2. **Pure TCP-only vs TCP+local-UDP?** → **Pure TCP-only** (simpler; requires static IP in config).
3. **Make `gstreamer` mandatory?** → **Yes** — feature flag removed; no headless build.
4. **Rename the binary?** → **`neolink-ib`** — hard fork identity, no upstream tracking.
5. **Upstream divergence?** → **Hard fork** — no intention to track upstream; deletions are permanent.

## 11. Out of scope

- GStreamer replacement: kept for now (v0.6.2 already works); revisit if native deps
  become a problem.
- Battery cameras, P2P relay, cellular, multi-channel NVRs.
- `services`/`users` subcommands (deleted; easy to resurrect from git history if needed).

## 12. Suggested commit sequence

1. `chore: baseline e1 validation notes` (Phase 0)
2. `refactor(config): sever mqtt coupling` (Phase 1)
3. `feat: remove mqtt + off-scope subcommands` (Phase 2)
4. `chore: drop pushnoti/mailnoti/decoder + push feature` (Phase 3)
5. `refactor(core): prune all udp and p2p, keep tcp-only` (Phase 4)
6. `refactor: mandatory gstreamer, tcp-only connection defaults` (Phase 5)
7. `chore: rename to neolink-ib, cleanup docs` (Phase 6)
