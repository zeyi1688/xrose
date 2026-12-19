---
name: xrose-screenshots
description: >-
  Cross-platform workflow to capture and publish Xrose README screenshots with
  cua-driver. Use for all 13 desktop views (12 main pages plus tray) as WebP
  with light Mica Alt/vibrancy, wallpaper framing, localized demo data and
  matching README.md / README_EN.md galleries on Windows, macOS or Linux.
---

# Xrose README screenshots

Capture the real application rendering its fixture data. Do not composite UI
onto wallpaper or translate screenshot pixels. Follow the active computer-use
skill for cua-driver access, pointer, keyboard and screen-capture actions.

## Prerequisites and target selection

- Use an unlocked desktop session with healthy cua-driver and the required
  accessibility and screen-recording permissions. A denied or timed-out
  consent request is not permission; do not retry to bypass it. The SDK CUA
  facade may not expose every window/capture action available through the
  cua-driver CLI, and CLI or extension consent can differ. Choose the route
  already allowed in this session.
- Require `ffmpeg` with libwebp, `ffprobe`, and Python 3 (stdlib only) for
  [crop_to_webp.py](./scripts/crop_to_webp.py).
- Seed state with [xrose-demo-data](../xrose-demo-data/SKILL.md), in a new
  isolated Chinese or English home or dedicated mock build. Never use the
  user's real profile to get a convenient screenshot or switch its language,
  theme, routing, Privacy Mode, or working mode. Only if the user explicitly
  approved a real-profile capture, use Privacy Mode where appropriate and check
  the full shot for real domains/IPs/paths and credentials. Prefer fictional
  fixtures for publication.
- Record the **target's** PID, main HWND, locale, gallery, executable and
  isolation scheme. A normal release instance and an isolated English instance
  can run together with the same title and similar bounds; always address your
  exact PID and window ID when capturing or closing. `getApp` by a generic
  display name may target the user's instance.

## Output layout and framing

| Locale | Assets | README |
| :--- | :--- | :--- |
| Chinese | `docs/screenshots/<page>.webp` | `README.md` |
| English | `docs/screenshots/en/<page>.webp` | `README_EN.md` |

Both sets have the same 13 filenames; see [page-manifest.md](./references/page-manifest.md).
Refresh only the requested locale; keep the other gallery unchanged unless
asked. English-in-path with Chinese pixels in the image is not an English
gallery. For the checked Windows set at quality 90, all 12 main assets are
1924×1322 and the expanded tray is 724×1361. Sizes on macOS/Linux follow that
platform's actual window/display; verify consistency within a set.

- **Theme/material**: Light with real active Mica Alt on Windows, native
  vibrancy on macOS, or Wayland blur when supported. Do not claim translucency
  if the compositor renders the fallback opaque. Select motion Off when
  available so panels fully mount for capture. Verify Settings → Appearance.
- **Window**: active/foreground main window or tray popup. Show wallpaper on
  every side, no other app windows/taskbar/borders behind the UI. Never hide
  or close windows you didn't open permanently; restore what changed.
- **Margin**: default 30px. For the repo's logical/DP standard use
  `--padding 30 --padding-unit dp` (60 physical px at 2x; platform display
  scale determines this). A user-specified padding overrides. Use `--scale auto`
  for window bounds to capture coordinates (Windows bounds are px; macOS logical
  dp → physical px). Scaling does not itself set the padding unit.
- **Cleanliness**: park the pointer outside the window, on blank wallpaper
  (not a desktop shortcut at 0,0 and not another toolbar button). Remove stray
  hover tooltips; avoid focus rings unrelated to the captured view. Verify
  fresh relative times, no network/probe modal, and no real IPs, hostnames,
  credentials, local paths or user names. All visible app labels and dynamic
  strings must use the requested language; localized chrome doesn't translate
  fixture messages/preset names automatically.

## 1. Launch and prepare the target locale

1. Inspect the actual target executable. A debug snapshot helper existing in
   the temp target does not mean the GUI was built. Use the dedicated target's
   `xrose-app.exe` (Windows) or equivalent binary, not the normal installed app.
2. Locate by PID with cua-driver `list_windows`; use the fresh `windows`
   entries (`bounds`, `window_id`, `is_on_screen`), not assumptions from
   `_legacy_windows`. Verify the window belongs to the isolated app, normally
   title `Xrose` on the main window.
3. Read fresh window accessibility state with `include_screenshot: false`
   (plus `pid`, `window_id`, practical element/timeout limits), then action by
   element token. Avoid reusing tokens after state changes; refresh snapshots
   after page navigation or expanding a panel. Sidebar titles are English
   `Nodes`, `Mesh networks`, `Subscriptions`, `Routing`, `DNS`, `Logs`,
   `Diagnostics`, `Connections…`, `Settings`, `About`; localized counterparts
   in Chinese include `节点`, `组网`, `订阅`, `路由`, `DNS`, `日志`, `诊断`,
   `设置`, `关于`. Connection title includes a failure count, so match that
   prefix rather than exact title when your fixture has failed connections.
4. Choose language/theme/background/motion under Settings → Appearance.
   On Windows `English` / `简体中文`, `Light`, `Mica Alt`, `Off` motion; on
   macOS/Linux choose the visible vibrancy/blur counterpart if offered. Actual
   appearance settings must match the requested locale/theme, not just the
   button labels. For an EN profile already set in isolated settings, navigation
   and visual verification are enough; do not change the user's profile.
5. For a Direct-mode screenshot, capture a Direct-mode fixture rather than
   switching the target core; never reconfigure the user's network or app
   profile just to produce an appearance.

## 2. Expose wallpaper and stage each view

Minimize/raise using the least disruptive allowed route. If the driver refuses
an action as background-unavailable, use the foreground route it recommends
only after the preceding observation; never retry a refusal blindly.

| OS | Hide other windows / show target |
| :--- | :--- |
| Windows | Desktop hotkey `win+m`; `bring_to_front({pid, window_id})` to activate Xrose. |
| macOS | Activate isolated Xrose first, then `cmd+option+h`; reopen with the app bundle/launch path. `bring_to_front` is Windows-only. |
| Linux | Minimize/hide others via WM (`wmctrl -k on` for X11); `wmctrl -i -a <id>` or launch the app. Wayland KDE may need `cua-driver kwin-capture on`. |

On Windows `win+m` may return `unverifiable` or exit 1 when restoring focus
even though minimization occurred. Check current on-screen window state before
any retry. `bring_to_front` can raise/restore a window and possibly the normal
app of the same title; check the desktop and choose the exact isolated window.
Restore original visible windows afterward if possible. Win+M/Win+Shift+M
did not reliably restore all apps here — verify rather than assuming. Do not
touch unrelated windows/docs to simulate wall-paper isolation.

For every main page:

1. Read a fresh tree before action, then switch page; verify the selected
   sidebar entry, content, screenshot, and tree agree. Don't reuse stale tokens.
2. Stage expanded states explicitly. For `node-health`, expand a proxy row to
   see the five dimensions, profile bars, reachability and deductions. Use
   the row/card hit area, not a detached button that is only present after
   expansion; synthetic background click may deliver and expand. Scroll the
   long page to frame the full panel; elements outside the viewport can be
   absent until scrolled into view. Use only the foreground scroll route after
   the driver reports background scroll is dropped.
3. Dismiss any tooltip introduced by hover/click. Clicking the collapsed row
   in this GPUI app can leave a hover-only tooltip over the expanded panel,
   and parking the real pointer does not clear it. A background click on a
   harmless blank area can remove it. Park the pointer outside the window before
   capture; never park on a button.
4. Keep the window active and the fixture state stable through the whole
   capture. Read fresh screenshot+tree. If you observe a blank/partial frame
   or the strip wrong, do not save until after checking the applied fixture
   and waiting for another poll.
5. Use the screenshot only to verify state/coordinates; the final capture is
   native full desktop via `get_desktop_state({max_image_dimension:0,
   screenshot_out_file:"<temp-dir>/<page>.png"})`. Window screenshots may be
   downscaled in returned previews (e.g. 1568×1044 or 1802×1200 vs a native
   display). When clicking by window coordinates use full-size screenshot
   tool options/native reported width/height, not a normalized preview.

## 3. Capture, WebP and Windows tray specifics

From repo root, on the active desktop, crop the full capture around the live
window bounds:

```bash
python3 .agents/skills/xrose-screenshots/scripts/crop_to_webp.py \
  --input "<temp-dir>/nodes.png" \
  --output "docs/screenshots/en/nodes.webp" \
  --pid <PID> --window-id <WINDOW_ID> \
  --padding 30 --padding-unit dp --scale auto --quality 90
```

On Windows use `python` if `python3` is unavailable. The script prints JSON
(`crop_rect`, `window_bounds_px`, `padding_px`, `output_size`, size). Review
it; success means the correct intended window was cropped, not just an exit
code. The crop helper queries `cua-driver list_windows` through PATH; use
`--rect x,y,w,h` only if you already know physical crop bounds (no live lookup).
`--window-id` disambiguates the right top-level window for that PID; always
check bounds, especially with minimized owner windows or offscreen helpers.
1200×800 logical main window + 30dp each side = uniform main capture margins;
if Windows reports 1804×1202 px, its `bounds_scale` is 1 with `dp` padding
at scale 2, producing 1924×1322. Never assume px vs dp from the numeric
`--scale` value alone.

**Windows tray** is a separate GPUI window owned by the same PID, titled
`Xrose · Tray`, typically about 604px wide and 920px collapsed / 1241px
expanded at 2x. Those are observations, not fixed sizes; enumerate windows
after opening and use the returned ID/bounds.

- The taskbar overflow flyout (`系统托盘溢出窗口` / system tray overflow) is
  an Explorer window, not Xrose. Hidden-icon **background UIA Invoke** can
  open the tray while leaving the Explorer flyout overlapping it; minimizing
  or repositioning Xrose does not remove the overlay. Locate the `Xrose`
  item by exact tree name, not by assuming the first old Xrose icon is yours.
  Prefer launching via a real tray click if allowed; its normal interaction
  dismisses the Explorer flyout. In this session an OS click sometimes reported
  `foreground_restored:false`/exit 1 though the Xrose popup opened — inspect
  the window list, do not assume failure or repeat blindly.
- For a clean wallpaper popup, hide normal windows and minimize the main
  window so it doesn't show behind the popup. Opening the popup while main is
  minimized is valid; don't restore main before capture. Keep the user's
  normal windows and popup untouched.
- If overlay still visible, an explicit foreground Escape targeted to the
  Explorer overflow window can dismiss it while retaining the Xrose popup;
  synthetic/background Escape can be dropped. Re-list windows to verify and
  target the popup's own current HWND. `bring_to_front` for this popup makes
  Show/Hide accessible if background clicks no longer act because its owner
  is minimized.
- Expand `Recent failures` / `Show` for the showcased tray. Use the popup's
  native screenshot to locate the bottom-right chevron if the unlabeled
  button is not distinguished in UIA. After expansion verify failure cards,
  refresh timestamps only if still expanded, and confirm before capture.
- Take get_desktop_state into a scratch file, crop using the popup PID and its
  own window ID, not the main HWND or manually guessed centered rect. Validate
  no overflow, main-window border, or taskbar in the wallpaper margin. The
  published Windows tray is 724×1361 expanded; do not force it to 1924×1322.

## 4. Fixture and interaction pitfalls

These come from real Windows captures. Some are fixed in demo-data guidance;
keep both skills in sync if an implementation detail changes.

- **Snapshot is not enough**: the Diagnostics UI syncs `service.trace_snapshot()`
  separately from `snapshot.trace`; a trace fixture only in UiSnapshot will
  leave `Awaiting test`/`Ready`. The URL input is UI state, not filled from
  the trace, so set the field to your completed fixture's fictional target.
  Logs UI pulls `logs_matching` from the log service, not only `snapshot.logs`;
  populate/filter structured entries so all 17 visible rows localize, sort
  and filter correctly. The shown success is a synthetic result, not a real
  network probe; label it as such where needed.
- **Tray source differs**: `TrayStatus`/Dashboard::build derive status and
  speed from service internals, separate from UiSnapshot sidebar rate. A
  mocked snapshot sidebar can read 1.32 MiB/s while native tray reads 0 B/s.
  For a coherent screenshot, use a fixture/dedicated tray getter
  inside the isolated runtime copy. Do not add a fictitious JSON `tray` key.
  Never mutate the real helper or settings for this.
- **Profile revision churn**: changing model/profile metadata (`updated_at`,
  selected node, rule revisions) can reset the expanded Node health panel;
  changing only time-derived timestamp fields should not. Do not update only
  a subset on an already-advanced fixture. Either refresh from a known
  baseline, include all date-dependent fields atomically, or don't repeatedly
  rewrite while capturing expanded state. Allow a poll and confirm visually.
- **Network/helper controls are not screenshot data**: monitor/discovery/
  reconnect workers may inspect mock `mesh.networks`, bind synthetic virtual
  interfaces, try TCP 46973 to `online` peers, update connections/helper,
  or produce toasts for fictional profiles. Do not run real core/mesh/helper
  operations in a mock just to keep it happy. For an ephemeral publication
  copy, start those background workers disabled/stubbed, or constrain the
  mock to a display-only hook: make sure discovery/reconcile see no connected
  synthetic network, not only that the screen looks disconnected.
  The UI then shows a synthetic status, not a verified helper/core state.
- A platform CTA like `Enable privilege helper` on Mesh is generated from
  `platform.helper_available`; if it is noise for the showcase, set that field
  on the display fixture. Similarly, blank actual data/helper paths rather
  than letting the target machine path into `PlatformInfo`/structs.
- **Cross-page coherence**: select the correct profile label from data, not
  remembered translations. Localize every name/preset/log, including route
  rule names and DNS preset. `EasyTier`, `sing-box`, English `Connected` are
  product/UI terms and count as English. Mesh `xrose` info can pin the
  Xrose version; connection chains must point at the selected proxy and the
  active process total should equal the number of distinct processes. Use
  eight distinct generic process names, not eight duplicate Chrome entries.
- DNS: if a `Mesh MagicDNS is active` notice is desired, the matching Tailscale
  runtime needs valid loopback DNS address (Windows `127.0.0.153`), fictional
  suffix; it is rendered from fixture network data. `Custom` preset in place
  of Split + Fake-IP usually means the fake-IP server / managed list is
  incomplete, not a missing UI translation. Don't disable features to clean
  the page unless that change matches user request.
- **Strict real isolation**: don't claim a routed status, network validation
  or signed-in mesh from fixture-only output. Explicitly note what was
  synthetic in the report if you display a screenshot or README.

## 5. Verify and hand off

1. Check all 13 assets in the locale directory and manifest entries; the 12
   main ones must share dimensions, positive file size, and display scale.
   `ffprobe` is a second independent check. Generate a scratch contact sheet
   and inspect it for missing controls/overflow/old language. High-DPI text
   may require zooming or inspecting native snapshots; don't judge only from
   a small thumbnail.
2. Open key full-size assets (Nodes, Node Health, Diagnostics, Connections,
   Mesh, DNS, Logs, Tray, Settings, About) with `read_image`. Confirm light
   surface, wallpaper margins/shadow, no cursor/tooltip, readable values,
   no private strings, right language. Check that footer totals/rates, mesh
   DNS suffix, main/tray live speeds, card counts all agree.
3. Update only links for that locale in `README_EN.md` / `README.md`:
   English points to `docs/screenshots/en/<page>.webp`, Chinese to its existing
   `docs/screenshots/<page>.webp`. Preserve markdown structure/alt text unless
   it must change. Resolve all referenced paths and check 13 unique files,
   no orphans. Chinese README must not be switched to English images or vice
   versa. Read the git diff for unintended files; never silently commit.
4. Close only the temporary isolated GUI process you started (confirm exe/PID)
   and restore original visible windows; close your temporary theme/test
   interactions. Delete scratch PNGs, temporary demo homes, target and isolated
   source/worktree. Verify normal `git worktree list` and status, and run the
   fresh-home `xrose-cli mesh list --home <new empty dir>` → `[]` sanity check
   after any mock build. Final report includes gallery links, exact asset count,
   validation, isolated data caveat, and cleanup status.