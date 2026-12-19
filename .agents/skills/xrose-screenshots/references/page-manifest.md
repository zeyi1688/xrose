# Xrose README screenshot manifest

There are **13 assets per locale**: 12 main-window views and one tray flyout.
Files use the same basenames in both galleries:

| Locale | Directory | README | Published Windows size |
| :--- | :--- | :--- | :--- |
| Chinese | `docs/screenshots/` | [README.md](../../../../README.md) | 12 × 1924×1322; tray 724×1361 |
| English | `docs/screenshots/en/` | [README_EN.md](../../../../README_EN.md) | 12 × 1924×1322; tray 724×1361 |

These are the verified publication set, not a requirement to produce identical
pixel sizes on other operating systems/display scales. Keep all 12 main captures
in the same locale set identical in dimensions. Use the correct locale's sidebar
labels, title, data, log lines and rule names; never mix the two sets.

| Filename (in locale dir) | View | Chinese / English navigation and controls | Expected state |
| :--- | :--- | :--- | :--- |
| `nodes.webp` | Proxy-mode Nodes | `节点` / `Nodes` | Hong Kong 01 selected and visible in the top bar and row, live bytes/s, smooth 60s chart, readable health/latency values, consistent sidebar totals. |
| `node-health.webp` | Expanded proxy details | `节点` / `Nodes` → expand Hong Kong 01 row → scroll to the health panel | Five dimensions (availability, latency, stability, throughput, reachability), 24h latency graph and reachability/deduction detail. Use a proxy row, not the Direct virtual row; clear optional tooltip before capture. |
| `diagnostics.webp` | Completed Link trace | `诊断` / `Diagnostics` | ✓ Completed, six request stages with the outbound matching the chosen proxy, response HTTP 200, input URL matching the fixture target; Quick rule panel visible. Not 7 cards: response is the return path. |
| `mesh.webp` | Direct Mesh page | `组网` / `Mesh networks` | At least Studio Mesh connected (EasyTier, local workstation-win and 10.144.0.10, three visible peers including Exit node/Subnets/Relay where given), Home Tailnet connected below. Don't leave the top viewport scrolled down into another card. |
| `connections.webp` | Live connections | `连接` / `Connections` → `Live` tab | `Live 8`, `Failed • 3`, `Active processes 8`, stats badge `18.65 GiB` (for catalog set); newest rows show fictional destinations, Chrome/Code etc., traffic rates, match rule → proxy. Do not capture an inspector/dialog by mistake. |
| `direct.webp` | Direct mode | `节点` / `Nodes` with Direct mode fixture | Topbar `Direct`, selected Direct row `System-wide capture · Firewall rules and DNS active`, virtual TUN and live chart; node list sorted as fixture, selected row not a stale Hong Kong. |
| `subscriptions.webp` | Subscriptions | `订阅` / `Subscriptions` | One `Demo Airport` card with `7 nodes`, masked fictional URL, 60 GiB / 200 GiB / 30%, a recent `Updated:` time, expiry and auto-refresh information. |
| `routing.webp` | Routing | `路由` / `Routing` | Bypass mainland / `绕过中国大陆`, rules list with `ChatGPT via US` (or its Chinese counterpart), Ad blocking, local network/domain direct, Mainland China direct; show locales as appropriate. Disabled preset should remain disabled unless fixture deliberately sets otherwise. |
| `dns.webp` | DNS policy | `DNS` | Split + Fake-IP selected, fake-IP enabled/range visible, cn/remote/local servers and resolution conditions; optional `Mesh MagicDNS is active` notice (expected for the catalog's connected Tailscale fixture). |
| `logs.webp` | Logs | `日志` / `Logs` | All sources/levels selected, multi-entry list with readable local time/level/source/message, not one raw system log line. The sample shows 17 entries spanning app/core with readable localized messages. |
| `settings.webp` | Appearance | `设置` / `Settings` → `外观` / `Appearance` | Language, Light, Mica Alt, Off motion (where supported); capture the Appearance tab. Verify actual effects on the window, not just selected buttons. |
| `tray.webp` | Tray flyout | Open the isolated Xrose tray → `Show` / `显示` recent failures | The `Xrose · Tray` popup, Light with actual translucency, core/mesh indicators, Download/Upload/Total, outbound list (selected Hong Kong 01), three expanded failure cards with fresh ages and quick-fix actions, routing/system-proxy/TUN toggles. Needs a dedicated popup crop (724×1361 in sample), no Explorer overflow or main window. |
| `about.webp` | About and license | `关于` / `About` | Logo/version at top, English or Chinese description as locale requires, GPL-3.0-or-later license block and acknowledgements. Verify no clipped text/watermark. |

## Locale and asset references

- Chinese images use the repository's existing `docs/screenshots/<page>.webp` path and tray HTML block. Keep its gallery structure/width when updating those paths.
- English uses `docs/screenshots/en/<name>` for all 13, with its existing structural table/collapsible layout. Keep alt text readable; do not swap Chinese captions into the English page merely to change paths.
- The crop helper emits WebP quality 90, libwebp compression 6, at native desktop pixel resolution. Typical main shots at this framing are ~200–900 KB (Windows set ~220–305 KB), tray ~150 KB. A size outside this is a reason to inspect it, not a fixed limit.

## Capture contract

Use `--padding 30 --padding-unit dp --scale auto` for the documented DP set
(30 dp each side; 60 physical px at 2x gives 1924×1322 from 1804×1202 on Windows).
The crop keeps the screenshot's composited shadows/rounded corners. Do not
resize the full-desktop PNG or compose fake UI; the tray ID is required. The
same 13 names appear in both languages; a missing file or an image with the
wrong language is a gallery audit failure. See the [parent skill](../SKILL.md)
and the [demo-data skill](../../xrose-demo-data/SKILL.md) for fixture, rebuild,
QA and cleanup workflows.