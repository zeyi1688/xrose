# Xrose Demo Data Catalog

Reference for persisted and runtime-only data across Xrose's 13 desktop views.
Use only fictional/reserved values for any screenshot or shared demo. All
examples are synthetic, including credentials, and must never be reused for a
real service. GUIDs, emails, account names, addresses, tokens and device paths
belong outside the public assets unless taken from these safe conventions.

## Fictional data conventions

| Category | Safe fictional examples | Do not use |
| :--- | :--- | :--- |
| Proxy server domains | `hk.example.com`, `jp.example.com`, `sg.host.example.com`, `us.example.com`, `de.example.com`, `kr.example.com`, `tw.example.com` | Real provider/VPS domains, real `gstatic`/`microsoft`/`openai` hosts as demo destinations |
| Public IPs (RFC 5737) | `192.0.2.x`, `198.51.100.x`, `203.0.113.x` | Real WAN/server IPs; do not present RFC5737 destinations as reachable |
| EasyTier virtual IPs | `10.144.0.1/24` … `10.144.0.20/24` | Real LAN/VPN addresses |
| Tailscale virtual IPs | `100.64.0.10` … `100.64.0.50` | Real tailnet addresses |
| MagicDNS/tailnet | `demo.tailnet.example` | Real tailnet suffix or account email |
| Device names | `studio-mac`, `workstation-win`, `home-nas`, `edge-jp-01`, `lab-linux` | Actual computer hostnames, usernames, machine IDs |
| Synthetic credentials | `11111111-2222-3333-4444-555555555555`, `demo-token`, `password123`, `demo-secret`, `demo-network-secret` | Real keys, UUIDs, passwords, copied encrypted payloads |
| Subscription endpoint | `https://example.com/api/v1/client/subscribe?token=demo-token` | A real subscription link or token |
| Destinations and process data | `api.example.net`, `assets.example.org`; generic app names like `Chrome`, `Code`, `Terminal`, `curl` | Private server names, real executable paths or local user-profile directories |

## Persisted vs runtime-only data

| View / asset | Data source | Persisted? | `seed-demo` baseline |
| :--- | :--- | :--- | :--- |
| `nodes` | `model.nodes/groups/work_mode`, `latency`, `node_health`, selected group/node | Yes | 7 nodes, Proxy mode |
| `nodes` live row/sparkline | `process.phase`, `runtime.running_proxy_node`, `runtime.history`, speeds/totals, `node_locations` | Runtime/cache | None; in-memory fixture needed |
| `node-health` | `node_health` dimensions/reachability/hourly profile; persisted samples/buckets | Yes | Offline health seed (`seed_demo_health`) |
| `diagnostics` | AppView refreshes its own trace from `service.trace_snapshot()`; trace input is UI state | No | None |
| `mesh` saved profiles | `mesh.profiles`, `mesh_profiles` table | Yes (encrypted) | None; save with `mesh save` |
| `mesh` network rows/RTT/exit tags | `mesh.networks` list of `MeshRuntimeView`, containing `MeshPeer` | No | None; connected runtime fixture |
| `connections` | `runtime.connections`, `runtime.live_traffic.metrics/processes/rankings`, `failed_connections` | No | None |
| `connections` Traffic stats badge | `traffic_statistics.total`, `rows`, optional date range | Stats originally persisted, current view fixture | None, zero total |
| `direct` | `model.work_mode: "direct"` and process/runtime; use a fixture in a copy rather than changing live core | Work mode persisted; running state runtime | Proxy |
| `subscriptions` | `subscriptions`, `SubscriptionUsage`, update times | Yes | 1 fictional subscription, 60 GiB / 200 GiB, 30-day expiry |
| `routing` | `model.routing`, rule presets, custom rules, groups and rule sets | Yes | One custom rule; preset rules enabled by default |
| `dns` | `model.dns` with servers/fake_ip/filter, active `mesh.networks` notice | Yes + runtime notice | Custom/real preset? Validate resolved preset; seeded baseline has a DNS config, don't assume it is a named preset |
| `logs` | `LogBus` via `service.logs_matching`; structured `LogEntry`s | No (ring buffer) | None |
| `settings` | `config/settings.json`, binaries/updates | Yes (appearance etc.) | `language: zh`, `theme: system`, `backdrop: auto` |
| `tray` | `service.tray_status()`, `Dashboard::build(service)`, snapshot + core applied mode/rate/mesh state | No | 0 speeds/failures; no connected mesh |
| `about` | `app_version`, `platform`, build info | Static | Running build info |

## Persisted JSON templates

`mesh` is the CLI command. Provider enum serialization is `easy_tier`; do not
use `easytier` in this field. Both examples use an internal fictional secret
solely so `mesh save` accepts an EasyTier demo; do not put secrets in shared
output or use real credentials. Start from the CLI/default summary rather than
inventing `easytier`/`tailscale` option subtrees. `mesh list` prints redacted
metadata only, and does not prove a runtime connection.

```json
{
  "id": "11111111-2222-4333-8444-555555555551",
  "name": "Studio Mesh",
  "provider": "easy_tier",
  "hostname": "workstation-win",
  "auto_connect": false,
  "auto_reconnect": true,
  "network_name": "xrose-demo-mesh",
  "network_secret": "demo-network-secret",
  "peers": ["tcp://public.easytier.example.com:11010"],
  "ipv4": "10.144.0.10/24",
  "remote_subnets": ["192.168.50.0/24"],
  "control_url": "",
  "exit_node": "",
  "advertise_exit_node": false,
  "exit_routing": "direct",
  "advertised_subnets": [],
  "port_forwards": [],
  "service_forwards": [],
  "outbound_port": 0,
  "outbound_secret": ""
}
```

Tailscale example:

```json
{
  "id": "11111111-2222-4333-8444-555555555552",
  "name": "Home Tailnet",
  "provider": "tailscale",
  "hostname": "workstation-win",
  "auto_connect": false,
  "auto_reconnect": true,
  "network_name": "", "network_secret": "", "peers": [], "ipv4": "",
  "remote_subnets": [], "control_url": "", "exit_node": "",
  "advertise_exit_node": false, "exit_routing": "direct",
  "advertised_subnets": [], "port_forwards": [], "service_forwards": [],
  "outbound_port": 0, "outbound_secret": ""
}
```

Save only to the temporary `--home` and verify `mesh list` lists the intended
test ids. Do not print the secret back from a real profile. All other display
names in seeded model data may be Chinese; prefer English data for an EN
gallery rather than editing the screenshot pixels.

## Snapshot overlay recipe (Tier 2B only)

Work from a seeded baseline export or an in-copy debugging dumper. The JSON
fixture need not contain unrelated snapshot keys. Match stable fixture IDs
generated from the baseline rather than guessing IDs. Never copy whole state
from the real profile. All fields named below are serde JSON shapes from the
current code; `serde(default)` applies to omitted fields, not wrong shapes.

### Process, nodes and traffic

- `process`: `{ phase: "running", core: "sing_box", pid, started_at, binary:
  "sing-box", restarts, last_exit: null, uplink, downlink }`. `uplink` is the
  inbound/cumulative download feed and must agree with `runtime.down_total`;
  `downlink` agrees with `runtime.up_total`. Keep numeric counters.
- `runtime.running_proxy_node` uses the node *id*, not its label. The selected
  group member and managed node ID should agree for a manual proxy fixture.
- `latency[<id>]`: `{ key: <id>, delay_ms, checked_at: unixSec, detail: "HTTP 200" }`.
  The tray shows only `is_http()` latencies. `node_locations` uses cached
  `key` like `en:<domain>` for this UI convention, with `{ label, country,
  pending: false, checked_at }`; location refresh is not needed for a fixture.
- `runtime.history` oldest→newest: `{ at_ms, up_speed, down_speed, up_total,
  down_total }`. Use a smooth 30–60 second curve, including zero at rest or
  current values at the right edge. Sidebars read `runtime.up_speed/down_speed`
  and totals; the service tray uses a separate history buffer. Values derived
  from one coherent sample prevent conflicting displayed totals.

### Connections and failed connections

- Each `ClashConnection` has `id`, `metadata`, `upload`, `download`, `start`
  (RFC 3339), `chains`, `rule`, `rulePayload`. Metadata uses wire names
  `network`, `type`, `sourceIP`, `destinationIP`, `sourcePort`, `destinationPort`,
  `host`, `processPath`, `process`, `sniffHost`. For a TUN fixture use `type:
  "tun"`, `network: "tcp"`, and a loopback `sourceIP` for the source device.
  Keep client/source and synthetic process paths fictional; a reserved IP
  remains a label, not traffic you actually measured.
- Chain values for proxy nodes are `node-<node_id>`. Use a live failed record
  with `outbound_direction: "direct"`, `outbound_label: "Direct"`, `count`,
  `first_seen`, `last_seen`, `failure_kind: "timeout"` etc. `rule`/
  `rulePayload` render as `rule · rulePayload`; `chains` labels match nodes.
- Logs, `trace`, and failure pages show host/process/rule values, and old
  errors may appear after a refresh. Avoid real provider/VPN/user paths and
  remove stale notes before capture.
- `runtime.live_traffic.metrics[i]` = `{ up_speed, down_speed, duration_secs }`
  for `runtime.connections[i]`. `processes` is an aggregation of distinct
  process names with `active_connections`, speeds and cumulative bytes.
  `newest` ranks by descending `start`; `speed` ranks by descending passed
  bytes/sec; `total` ranks by descending upload+download. Ranking fields are
  private in Rust but serialized JSON indices must be populated. Refresh
  rankings, metrics and aggregates after changing the connections.
- `failed_connections` stores `{ records: [...], unfixed_count: N,
  `unfixed_only_stalled: false, host_offline: false }`. A record has `id`,
  `domain`, `root_domain` (nullable), `domain_is_sniffed`, `destination_ip`,
  `destination_port` (string, e.g. `"443"`), `network` (`"tcp"`), `inbound`,
    `process_name`, optional process path, `outbound_tag`, `outbound_label`,
  `matched_rule`, `failure_kind` (`timeout`, `reset`, `unreachable`, `dns_failed`,
  `tls_error`, `stalled`, `rejected`, `other`), `reason_summary`, `raw_detail`,
  `is_stalled_live`, `stalled_secs`, `count`, `first_seen`, `last_seen: unixSec`,
  and `applied_rule: null` for unfixed records. Use 2–3 rows for tray cards,
  fictional reserved IPs/domains, and ages consistent with `last_seen`.
- `traffic_statistics`: `total: { upload: u64, download: u64 }`, dates are
  ISO YYYY-MM-DD, `rows: [{ core: "sing_box", entity: { kind: "named", key:
  `node_id, label }, bytes: { upload, download } }], row_count`; keep totals
  close/equal to the sum of rows and consistent with live counters. Do not
  confuse it with a source-specific Sessions/Recorded tab: those views maintain
  in-memory state not populated by a snapshot overlay.

### Diagnostics and logs

- Trace JSON under `trace` has `id`, `target`, `protocol: "https"`, `host`,
  `port`, `path`, `steps`, `phase: "done"`, `success: true`, `error: null`,
  `summary: "Connected · HTTP 200"`, `started_at`, `finished_at`, `request_ms`,
  `response_ms`, `resolved_ips`, optional `dns_server`, `node_name`, `group_name`,
  `rule`, `blocked_rule_id`, `actual_direct`. Each step uses `kind`, `title`,
  `detail`, `status`, `duration_ms` for `source`, `inbound`, `dns`, `route`,
  `outbound`, `remote`, and `response`. Six cards display the pre-response
  stages; the response is the return path and completion detail. The outbound
  `detail` must equal the selected node label; `target` should match the
  trace input field, using a fictional HTTPS URL. `Success` values use the
  serde enum (`"ok"`, `"warn"`, `"error"`, …); use `status: "ok"` for a healthy
  demo. Use real elapsed figures that fit the UI widths, not real probe data.
- Logs are `{ timestamp: rfc3339, unix_ms: ms, level: "info"|"warn"|…,
  stream: "app"|"core"|"stdout"|"stderr", message }`. Use `"app"` or `"core"`
  in a UI fixture; stdout/stderr count as core in source filters.
  Keep the text in the chosen language; a localized label does not translate
  arbitrary message text. The default LogFilter is All, levels info/warn/error, so
  select compatible levels. Keep 15–25 entries covering app/core, warnings for
  demo diagnostics and routine successful traffic. The UI list reads the
  log service (`logs_matching`), not just snapshot.logs; an overlay should
  round-trip sorted oldest→newest and implement the same source/level/text
  filters to support UI filtering.

### Mesh and DNS

- Easiest to keep both networks in `mesh.networks` as connected (if
  demonstrating both); `mesh.profiles` are profile summaries and not enough.
  For each runtime: `provider`, `profile_id`, `phase: "connected"`,
  `interface`, `local_hostname`, `addresses`, `routes`, `peers`, `dns_suffix`,
  `dns_address`, `local_nat_type`, `updated_at`, and defaults for sharing
  fields. For EasyTier on the example IPs use `interface`, local hostname
  `workstation-win`, addresses `["10.144.0.10"]`, routes `["192.168.50.0/24"]`,
  local NAT `full_cone`, no DNS suffix in the example. `dns_suffix` and
  `dns_address` are optional, not for EasyTier in the sample.
- Tailscale runtime: local `100.64.0.10`, MagicDNS suffix `demo.tailnet.example`,
  DNS address `127.0.0.153` on Windows/Linux (`127.0.0.1` can appear in
  platform-specific modeling), routes `[]`; mesh page alone does not need a
  live helper. No real IP or real account email. The DNS notice needs connected
  runtime plus a valid loopback DNS address; it does not check a real external
  server. The examples use peer IP `.11`, `.12`, `.13` in the corresponding
  virtual subnet.
- Peers: `id`, `name`, `addresses`, `online: true`, `offers_exit`, `subnets`,
  `client_version`, `os` (e.g. `macos`, `linux`), `latency_ms` as numeric,
  `active`, `connection: "direct"` or `"relay"` if showing path, `tunnel_proto`
  (e.g. `"derp"` only if coherent), `rx_bytes`/`tx_bytes`, and `last_seen`.
  `xrose: Some(Hello)` with `{ version: "0.6.1", os, subnets: [], open_share:
  false, tailremote_port: null, tailremote_direct: false }` enables the Xrose
  badge, not merely an `xrose_version` scalar. Don't invent `exit_capable`,
  `p2p: true`, `MeshNetworkState`, or `TrayStatus` inside snapshot. Use
  `offers_exit: true`, `online: true`, and a real reserved IPv4 virtual address
  to make an exit choice visible. Relay tags need a relay region/proto; don't
  show relay on all peers by accident.
- Model DNS: Split+Fake-IP needs fake_ip true, final `local`, and managed
  default resolver list `[fakeip, cn, remote, local]`. `fakeip` is
  `{id:"dns-preset-fakeip", tag:"fakeip", server_type:"fake_ip", address:"fakeip"}`;
  `cn` uses udp `223.5.5.5`, geosite:cn, detour direct; `remote` uses https
  `1.1.1.1`, geosite:geolocation-!cn, detour proxy; `local` uses udp `system`,
  no domain condition, with tag `final`. `dns_preset()` compares the managed
  config to the preset, so adding an ad hoc server and enabling fake_ip won't
  make it detect as `split_fake_ip`. Use `DnsPreset::all`/`detect_preset` in
  code to confirm. Do not present a fabricated DNS comparison as live results.

### Tray and platform-only state

- `TrayStatus` is a Rust struct, not a JSON snapshot field. In the isolated
  copy consider reading canonical values through `service.tray_status()` and
  deriving the tray flyout through `Dashboard::build(&service)`; avoid building a
  second unrelated state with old values. `show_indicator` is kept off in the
  current implementation; do not claim the red indicator in the flyout status
  grid is controlled by `settings.show_tray_indicator`.
- The failure cards and speed/phase are the first things stale when you refresh
  timestamps. The flyout's summary is rebuilt on the same snapshot updates;
  if a service-backed tray field ignores your test data, fix the isolated copy's
  temporary tray getter/data source, not the real profile. Keep `tray_status`
  in sync with the selected proxy/rates. Clicking a quick-switch button invokes
  live AppService and can change state; do not use that click as a mock.
- `platform` includes paths and helper detection from this machine. A fixture
  can clear nonessential local path fields (`log_dir`, `data_dir`, `helper_path`)
  or set `helper_available` true to hide a placeholder CTA on a screenshot.
  This does not install/use a real helper; label the state clearly as synthetic
  and do not claim privileged actions were verified. Set `settings.tun_enabled`
  and/or `active_tun_interface` only for synthetic display, not real routing.
- For blank/troublesome mesh profile cards, print a read-only snapshot only on
  an isolated home. Error strings like missing `key` normally indicate a
  fixture built from an object missing a required field, not a session failure.