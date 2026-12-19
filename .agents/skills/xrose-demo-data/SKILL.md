---
name: xrose-demo-data
description: >-
  Construct, seed, and verify isolated, privacy-safe demo data for Xrose on all
  desktop pages and headless CLI checks. Use for demo profiles, fictional
  subscriptions/nodes/rules/health/mesh data, and reproducible runtime fixtures
  for README screenshots. Hand off capture work to xrose-screenshots.
---

# Xrose Demo Data Construction

Build a self-contained profile under a temporary XROSE_HOME, then choose the
smallest isolation tier that gives the requested UI state. This skill owns the
data and build/snapshot verification; the capture workflow lives in
[xrose-screenshots](../xrose-screenshots/SKILL.md).

## Isolation and privacy rules

1. Use XROSE_HOME or --home with a newly created directory for every CLI and
   GUI call. Do not read or write the real profile, even for comparison. Do not
   spawn a second GUI against an existing profile's home.
2. Use only reserved or fictional values from [data-catalog.md](./references/data-catalog.md).
   Do not copy real credentials, subscription links, secrets.key, decrypted
   enc:v1: payloads, real IPs/domains, or personal paths into fixtures, logs,
   screenshots, or documentation. Use RFC 5737 documentation ranges or
   explicitly fictional private-network addresses for IPs. Fake DNS ranges are not
   destinations. Product names such as sing-box and Tailscale are fine; a real
   machine hostname or installation path is not.
3. Never put mock hooks in the main checkout. Tier 2B only: create a temporary
   worktree with `git worktree add --detach <temp-src> HEAD`, and a dedicated
   CARGO_TARGET_DIR outside the repository. Keep `XROSE_DEMO_FIXTURE` pointed
   at a file inside the dedicated temp capture directory. Export/preserve
   CARGO_TARGET_DIR and PROTOC before each cargo build or run. Build only the
   needed -p/-bin targets in the copy, including dump_demo_snapshot and
   `xrose-app`; a target filter on a debug helper does not build the GUI.
   Source copies must not run the normal `cargo run` while using main target.
4. Verify the normal workspace separately with a brand-new empty home:
   `xrose-cli mesh list --home <empty-dir>` must print `[]`. Use an existing
   normal workspace build when possible; never reuse the mock target.
5. Clean up only your verified temporary worktree, target, scratch homes, and
   PNGs. `git worktree remove --force <temp-src>` and `git worktree prune`,
   then verify the worktree list and normal git status. A gitignored temp
   worktree outside the repo still needs `git worktree remove`, not just a
   directory delete. Do not delete user files or overwrite main repo assets.

## Pick the smallest tier

| Tier | Use it for | Backing state |
| :--- | :--- | :--- |
| 1. Headless/persisted | Node layout, routing/DNS, subscriptions, saved mesh profiles, health summaries | SQLite + settings in isolated home |
| 2A. Live local core | Direct/proxy running state and actual logs/trace on an isolated home without remote servers | Tier 1 + real local core/runtime |
| 2B. Isolated runtime showcase | Live chart, connections/failed connection records, completed trace, online mesh peers, tray values, structured logs, deterministic appearance | Tier 1 + in-copy snapshot/service fixtures |

## Tier 1 — clean persisted profile

Create a fresh home (`Join-Path $env:TEMP ('xrose-demo-' + [guid]::NewGuid())`
on Windows; use `mktemp -d` outside the worktree on Unix). Do not silently
delete a pre-existing directory not created in this task. Resolve a normal
`xrose-cli` executable (or run `cargo run -p xrose-cli --` in the main repo
without mock env), then:

```powershell
$cli = '<normal xrose-cli path>'; $demoHome = '<new isolated directory>'
& $cli seed-demo --home $demoHome
& $cli check --core sing-box --home $demoHome
& $cli health --home $demoHome
```

`seed-demo` creates 7 fictional nodes and a `Demo Airport` subscription (60 GiB
of 200 GiB, 30-day expiry), a Chinese profile `演示配置`, `ChatGPT 走美国`,
and offline health evaluation data. It does not connect to remote servers. It
does not populate live logs/traffic/connections; do not confuse an offline
health summary with a live UI trace. Use `add-node`, `route import`,
`config import --mode merge|replace --only ...`, or `config export` on copies
when adding custom model fields. Do not directly edit encrypted database
payloads. SQLite rows contain encrypted blobs; if you use sqlite3 only for
schema/row-count inspection, do not print or copy secret columns.

### Language and settings

The persisted settings file is `<home>/config/settings.json`. Serialized keys
include `language` (`zh`/`en`), `theme` (`system`/`light`/`dark`), `backdrop`
(`auto`/`mica`/`mica_alt`/`acrylic`/`vibrancy`/`opaque`), `motion`, and
`privacy_mode`, NOT `window_material`. Set `language: "en"` for English and
`theme: "light"`, `backdrop: "mica_alt"` for Windows publication shots. The
GUI may write settings on open/actions: check before capture; `privacy_mode:
false` is for fictional demo data, not for masking real profiles. Disable
`startup_proxy`, autostart, startup Tailscale/EasyTier, check_app_updates and
single_instance for a distinct temporary GUI. Keep real OS settings untouched.

### Display names that persist

`config import --mode replace --only nodes,groups,routing,dns` from one
backup can localize nodes, rules, DNS and groups in that profile. After
replacing nodes, IDs change and seeded health/latency associations disappear
(even if a history table is retained). Reassign/remap health + latency to
the new stable IDs from the original seed and an export, or reseed and
revalidate `xrose-cli health --home $demoHome`. `--only` does not rename
the profile or refresh subscription names; inspect/export the resulting model
and profile metadata. Avoid writing encrypted blobs manually. A string of
UTF-8 Chinese displayed as garbled text is often PowerShell display decoding;
check bytes/JSON before assuming data is corrupt. `Demo Profile` and other
English names may be changed as plaintext profile metadata in the isolated
store, but re-export to confirm before opening the GUI.

### Saved mesh profiles

`xrose-cli mesh save <json> --home <home>` is validated then encrypted.
Start from Default/summary fields plus key overrides (id, name, provider,
hostname, network_name/secret, peers, ipv4, remote_subnets). The serialized
provider enum is `easy_tier` (or omit provider for default), NOT `easytier`.
Omit unknown/unsupported optional blocks such as `easytier`/`tailscale` or
exact README fixtures with unsupported hostnames. The `mesh list` output is
a redacted profile summary; differences there do not mean encryption or
secret rejection. Test both profiles with `mesh list --home <home>`. The
published examples use only reserved domains and fictional demo secrets; do
not reuse real keys. `mesh save` only stores the profile: no connection/exit
peer runtime (`mesh.networks`) is synthesized automatically.

Use `xrose-cli mesh list` only on an explicitly isolated home. In PowerShell
console output is not UTF-8 source data; save JSON with UTF-8 and read with
`Get-Content -Encoding utf8` or a script reading it explicitly.

## Tier 2A — real local core

Launch with XROSE_HOME set to the dedicated home and `startup_proxy=false`
until ready. Confirm the core (`xrose-cli run`/normal GUI + `check`) on that
home. Local Direct mode can be tested without credentials. Do not start the
real user's proxy, TUN, mesh client, or a real subscription on this machine
for showcase data. A trace is not real without a reachable target; keep
real probes and disclosed synthetic fixture probes distinct. Capture from
2A only if you are explicitly reviewing its actual live state.

## Tier 2B — deterministic runtime showcase (isolated copy only)

1. Export the seeded profile as `baseline` by running the **in-copy** snapshot
   dumper without a fixture env var. Store baseline outside the main repo. Its
   `UiSnapshot` skeleton is the authoritative shape; derive IDs, groups and
   fields from it. Do not blindly clone arbitrary private snapshots into a
   fixture.
2. Add a tiny overlay to the copy: construct `UiSnapshot` normally, then
   serde-serialize it, overlay selected JSON keys, and deserialize back to
   `UiSnapshot`. On failure, print the deserialization error in the isolated
   diagnostic capture so a silently incomplete fixture cannot be mistaken for
   good output. Preserve skipped runtime fields (`network_report`,
   `dns_comparison`) when round-tripping. The fixture should be data, not
   committed mock code. A small temporary helper binary in the copy (pass
   the isolated home, use AppService::with_paths(AppPaths::from_root(...)) and
   print `snapshot()`) can show which overlay actually applied. No network
   calls or raw encrypted reads are needed.
3. Snapshot exposure is not enough for every view. `if let Some`/UI-local
   service calls show these specifically:

   | View | Runtime source / why snapshot alone is insufficient |
   | :--- | :--- |
   | Connections | Rows/badges use `runtime.connections` and the index mapping in `runtime.live_traffic.metrics`/`processes`; refresh all ranking indices (`newest`, `speed`, `total`) after moving or sorting rows. `Traffic stats` badge uses `traffic_statistics.total`; Sessions/Live record views retain AppView state, not just snapshot. |
   | Diagnostics | AppView syncs `service.trace_snapshot()` separately from `snapshot.trace`; overlay both if you provide a completed trace fixture. URL field is UI state; set it to the fixture target. |
   | Logs | UI calls `service.logs_matching(filter, query, limit)`; `snapshot.logs` alone is not enough. Filter by source/level/query and round-trip `Vec<LogEntry>` sorted oldest-first, timestamp + unix_ms + level + stream + message. Streams are `app`/`core`/`stdout`/`stderr`; `Mesh` is not a `LogStream` variant. |
   | Tray | Native icon status calls `service.tray_status()`/`TrayStatus { language, core, phase, indicator, easytier, tailscale, show_speed, show_indicator, up_speed, down_speed, total_bytes, unfixed_failed_connections }`; flyout uses `Dashboard::build(service)` from `snapshot()` plus separate core applied mode/speed/mesh state. Tray menus and node switches call live AppService, so clicks that modify state must not be used as a substitute for fixtures. |
   | DNS | `snapshot.model.dns` must satisfy the actual resolver preset shape; `model.dns` includes a `fakeip` `DnsServer` when Split + Fake-IP is active. For MagicDNS notice use connected Tailscale runtime DNS suffix `demo.tailnet.example` and a loopback DNS address (`127.0.0.153` on Windows/Linux); real login/network is not required to render the fixture notice. |
   | Mesh | `MeshSnapshot` has encrypted/redacted saved `profiles` + runtime `networks`. Each runtime is a `MeshRuntimeView` with provider (`easy_tier`/`tailscale`), phase `connected`, profile_id, local_hostname, addresses/routes, peers, dns_suffix/address, updated_at. `MeshPeer` fields include id/name/addresses/online/offers_exit/subnets/latency_ms/connection (`direct`/`relay`)/active/client_version/os/xrose, last_seen. No nonexistent `MeshNetworkState`; online peers cannot appear from saved profiles alone. |
   | Nodes (Direct) | `WorkMode::Direct` selects the Direct row in Nodes; connection/runtime and sidebar data can stay synthetic. Do not physically switch the real core/TUN to get the Direct shot. |
   | Settings | Prefer persisted settings + normal UI appearance actions. If the fixture changes any settings after opening the GUI, inspect the appearance again and make sure no modal/background status overwrites it. |
   | Traces/failures | All six request stages plus a separate response stage (`source`, `inbound`, `dns`, `route`, `outbound`, `remote`, `response`), phase `done`, success true, summary optional. Failure kinds use snake_case (`timeout`/`dns_failed`/`stalled` etc); failure records use `failure_kind`, `outbound_direction`, `last_seen`, `first_seen`, `count`, and `applied_rule: null` for unfixed rows. `unfixed_count` reflects the list; recent times use Unix seconds. |

4. Coherence: use the selected proxy's node ID and display name consistently
   in nodes, live connections chain (`node-<id>`), live metrics, trace outbound,
   subscription/health, and tray. Totals/rates should agree between the
   service runtime, the sidebar, and the tray. Only use a fixture hostname in
   a title if it is fictional; use generic device name `workstation-win` in
   runtime views rather than the actual OS hostname. Similarly, never add
   real absolute `process_path`/helper/data/log paths to fixture records or
   platform info; omit/blank local-only paths when possible. `helper_available`
   can suppress the `Enable privilege helper` CTA on mesh for a showcase
   snapshot, but this is NOT evidence the real helper is installed.

### Fields and defaults that commonly break the overlay

- `ProcessState` requires `phase: "running"`, `core: "sing_box"`,
  `binary`, `pid`, `started_at`, `restarts`, `last_exit`, `uplink`, `downlink`.
  `uplink` (received-from-core) maps to the `runtime.down_total` cumulative
  counter, and `downlink` maps to `runtime.up_total`; keep naming
  distinct. Set `runtime.up_total/down_total/up_speed/down_speed` plus the
  sidebar totals; 8–60 `TrafficSample` points in `runtime.history` are
  oldest→newest with `at_ms` milliseconds and opposite naming from
  `uplink`/`downlink` in `ProcessState`. Use consistent rates at the latest
  sample. Node latency entries require `key: <node_id>`, `delay_ms`,
  `checked_at`, and `detail: "HTTP 200"` for an HTTP value (a bare/null
  detail is not HTTP). Materialize the full object from baseline plus
  overrides.
- `runtime.live_traffic.metrics` entries align by index; `ConnectionMetrics`
  is `up_speed`, `down_speed`, `duration_secs`. `ProcessLiveTraffic` entries
  are `process_name`, `active_connections`, `up_speed`, `down_speed`, `up_total`,
  `down_total`; `connection_with_path` is computed from metadata and skipped
  when serde-deserializing the enum-owned rankings. Row and process sums
  should agree with the per-connection upload/download/speed values.
  `ClashConnection` keys include `id`, `metadata { network, type, sourceIP,
  destinationIP, sourcePort, destinationPort, host, processPath, process,
  sniffHost }`, `upload`, `download`, `start` (RFC 3339), `chains`, `rule`,
  `rulePayload`. Rules/outbound labels need to match the lists above.
- `TrafficStatisticsView` uses `TrafficRow { core: "sing_box", entity: { kind:
  "named", key: "<id>", label: "..." }, bytes: { upload, download } }`,
  `total`, `range_start`/`range_end` (YYYY-MM-DD), `row_count`, flags and
  timestamps. Totals are numeric bytes, not formatted GiB strings.
- `mesh.networks` order and profile coupling: each runtime matches the
  connected saved profile by provider + profile_id. P2P peers have `connection:
  "direct"` or null and healthy RTT; use `connection: "relay"` for a relay
  pill only when also supplying a valid region/proto. An exit must be online.
  Its runtime `dns_address` needs a loopback IP for MagicDNS notice; the
  Tailscale suffix must be fictional reserved `.example`, never a real tailnet.
  DNS `fake_ip: true` alone does not make `dns_preset` Split+Fake-IP; preset
  detection compares managed servers exactly (including the FakeIP server).
- `log` and trace values are time-sensitive. Use local ISO-8601 timestamp and
  matching UTC `unix_ms`, not mismatched Windows locale strings. Refresh
  fixture writes only when needed, and refresh source data atomically before
  look. Partial overlay objects can replace required fields with missing/null;
  validate the serialized output or inspect the UI after each change.

### Build/run boundary

```powershell
$env:CARGO_TARGET_DIR = Join-Path $env:TEMP 'xrose-demo-target'
$env:PROTOC = '<existing protoc.exe path>' # if the toolchain/prost build requires it
cargo build --manifest-path "$env:TEMP/xrose-demo-src/Cargo.toml" -p xrose-cli --bin dump_demo_snapshot
cargo build --manifest-path "$env:TEMP/xrose-demo-src/Cargo.toml" -p xrose-app
```

Missing `protoc` in `prost-wkt-types` is a build-time dependency, not a reason
to install packages or compile mock hooks in the main checkout. Use the
already-provided workspace toolchain binary when available, with an isolated
target. The final GUI executable is in the dedicated target's debug/release
directory (`xrose-app.exe` on Windows). Run exactly that exe with an explicit
environment, setting XROSE_HOME + XROSE_DEMO_FIXTURE from a scratch launcher;
a detached GUI window and its tray are separate windows of the same PID.

Before capture, verify: normal CLI health/check on isolated home; snapshot
overlay deserializes without errors; all requested IDs/locations have the
expected fixture; no stale references to `/screenshots`, old rows, or Windows
paths. Do not repeat a fixture mutation mid-shot; it resets AppView state
(like expanded rows).

## Validation and handoff

- Confirm local privacy audit over the **isolated scratch** artifacts and final
  public assets only; never dump real config/secrets to perform comparison.
- Run `git diff --check` on main repo and inspect `git status --short`; the mock
  target must remain outside it.
- Remove temporary worktree, target, demo home, and PNGs after capture; check
  the normal checkout and `git worktree list` and run the fresh-home `mesh list`
  check. Keep screenshots only in the intended final assets.
- If you supplied snapshots, include exact fixture notes and working commands
  only for the temporary copy, not instructions to paste real secrets. Hand
  capture, cross-language galleries, framing, and visual review to the
[xrose-screenshots skill](../xrose-screenshots/SKILL.md).