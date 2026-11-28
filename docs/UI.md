# Native UI refinement

The interface keeps the zinc surfaces, blue accent and terminal aesthetic.
Inter and system typography handle navigation and forms; terminals, host addresses,
keys, IDs and log output retain monospace text.
The Docker workspace uses the supplied [HTML reference](references/docker-ui.html)
with embedded, licensed Inter and JetBrains Mono fonts. Its demo scripts and
simulation toggle are reference content; the native controls operate on real
Docker state. The titlebar retains macOS window buttons, dragging and zooming.
Terminal and Docker share the same titlebar, navigation and footer, including host
copying, live counts, Appearance and Disconnect. Switching views preserves terminal
channels. The terminal uses
the denser [terminal reference](references/terminal-ui.html): the 1440×900 CSS
canvas is measured at 8/9 scale in a 1280×800 native window. It has a 32px native
titlebar reservation, 39.11px navigation, 24.89px footer, and 10.67px grid margins
and gutter. The 8:4 workbench gives the terminal 835.56px and telemetry 412.44px.
The shared footer shows host, uptime/load, container count, RX/TX, connection
status and clock; long status text truncates in compact windows.

Connected screens use a terminal-UI language (`src/ui/tui.rs`), in the spirit
of tmux, btop and lazygit:

- Square 1px frames with their titles, tabs or status written into the top border.
- Inverse-video selection: the active tab or filter is a solid accent block with
  dark text. Unselected tabs are plain text.
- Bracketed buttons. A `[key]` hint appears only for a shortcut that really works
  (for example `[^L] clear`, ⌘1/⌘2 for the views); other actions are plain words.
- Character-cell meters and column sparklines instead of smooth bars and lines.
  Any non-zero value shows at least one cell, and missing data stays `—`.
- A tmux-style status bar: an `SSH` block, `|`-separated segments that drop whole
  items when narrow, `[ssh active]` and a clock block.

- Loading uses shell prompt markers, blinking block cursors and segmented
  character-cell placeholders. There are no soft shimmer gradients or pill-shaped
  placeholder bars. CPU, memory and disk retain their final card geometry while
  loading;
  network rates, sockets, processes and security values have matching placeholders.
  Unknown values and counts stay distinct from genuine zero/empty/unavailable data.
  Docker renders resource tiles and grid/list skeletons; inspect and logs use
  recessed console buffers with prompt headers and indented placeholder rows.
  Connection, shell opening, refresh and container actions use the same prompt
  cursor. Existing Docker/log/inspect content remains visible during
  refresh. Cancel, Done and shell actions remain accessible. Decorations are
  noninteractive vectors and request repaint every 120ms only while visible.
- Shared colors, borders, radii, spacing, hover, selected, disabled and keyboard
  focus states across fields, buttons, dropdowns, menus and dialogs.
- Dropdowns use outlined chevrons, left-aligned options, selected checkmarks,
  subtle highlights and compact scrollbars. Menus allow more room than narrow
  triggers; long labels stay bounded and have full-text tooltips. Docker sorting,
  terminal panes and log selectors use the same control.
- The [login reference](references/login-ui.html) defines an 880×501px connection
  workbench, a 5:7 column split, 20px sidebar padding, 28px form padding,
  34px inputs and a 38px blue gradient Connect action. It sits on a subtle dot
  grid and ambient blue canvas between a 48px header and 32px footer. Saved-host
  cards replace the old dropdown; New host, Remove, import/export and Appearance
  remain real controls. The command preview updates with the fields and copies
  no credentials. Password visibility sits inside its outline; the port has
  working increment/decrement controls. Private-key loading and passphrases remain
  supported. The left status card exposes local credential saving with accurate
  owner-only, unencrypted-file information; the prototype's AES-256, agent and
  auto-reconnect claims are not shown. At smaller sizes, the host column narrows
  and long forms scroll while Connect remains accessible.
- Terminal tabs sit on the frame's top border as `0:title ×  1:title ×  [+]`,
  with inline renaming, horizontal overflow, and single/column/row, telemetry and
  `[^L] clear` tools on the right. One `# distro · kernel · hostname` comment line
  with the live PTY grid replaces the separate session row and host banner.
  Terminal text uses 12 design pixels and 19.5px cell height, both scaled by 8/9;
  resizing still negotiates the actual PTY grid. Alternate screen, keyboard/mouse
  modes, selection and scrollback remain in the terminal renderer.
- The `run ›` bar executes fixed read-only snippets in the focused live shell; Clear
  sends Ctrl+L. Host telemetry is a btop-style matrix: cpu sparkline, stacked
  memory/cache meter, swap and root disk/inode rows. The lower deck's border tabs
  switch between rx/tx sparklines with an `ss -tulnp` table, a process table, and
  negotiated SSH cipher/pinned fingerprint with best-effort firewall/Fail2ban status. Socket inspection and the report action
  execute in the focused shell. Polls stay on the SSH runtime with bounded output;
  unavailable data is explicit. No demo shell, PTY, CWD, latency or security
  values appear in production. The chart control toggles the deck, or opens a
  scrollable telemetry popup at compact window sizes.
- The container modal is a square frame: `● name  repo:tag · id` with inverse
  `logs`/`inspect` tabs, `open shell` and `[esc] close`. The logs request reads as
  its shell pipeline (`$ docker logs --tail 500 -t name | grep -i "query"`), level
  filters are coloured inverse tabs, and a `less`-style footer shows
  `-- FOLLOW --`, `-- LIVE --` or `-- PAUSED --` with the visible/total count.
- Docker opens with the prompt line `user@host:~$ docker ps -a  # refreshed Ns ago`
  and a `containers_` title with running/exited/image counts. Six summary tiles are
  titled frames with a large value and a cell meter (reflowing six → three columns).
  The toolbar reads `filter › …  [/] │ all n  running n  exited n   sort  │ grid list`.
  Grid cards are 232px titled frames, `● name ─── running`, with aligned `id`,
  `image`, `cpu`, `mem`, `up` and `ports` rows (cell meters for cpu and memory),
  then `logs`, `inspect`, `shell` and `···` actions. Grid columns reflow from three
  to two to one. ⌘R refreshes.
- List mode uses 64px square-framed rows, with name/ID/state together, an image
  subtitle and aligned CPU, memory, status and labeled actions. Compact windows
  move the resource/action row below identity. More actions appear on hover or
  keyboard focus and are also available through the row's context menu.
  Search, counted state filters, CPU/memory/name/image sorting and reset work
  in both modes; `/` focuses search outside text fields. Memory percentages and
  sorting normalize Docker's binary and decimal units.
- The [console modal reference](references/logs-ui.html) defines the 1140px
  maximum width, 88vh height (capped at 790px), 6px radius and fixed footer.
  Identity, tabs, image-copy target, state and close share one header. Escape
  closes an open menu before the modal; Logs/Inspect and shell actions remain real.
  The workspace backdrop is dimmed and softly blurred using one cached in-memory
  capture per opening; no screenshot file is created. Closing/disconnecting
  releases the texture, and delayed replies cannot leak into a later opening.
- Inspect sections for identity, startup arguments, searchable environment,
  mounts, networks and expandable raw JSON. Values are selectable and wrap
  inside the modal; absent fields have explicit empty states. The content
  scrolls independently from its close/shell actions.
- Logs use embedded JetBrains Mono on a flat console canvas. A 30px command
  and stream-status strip precedes the 44px toolbar and 40px severity strip.
  Compact windows reflow toolbar controls to two rows. Counts, newest-first
  ordering and live/poll status appear once. Live pause/resume, refresh, tail
  depth, time ranges, timestamps, line numbers, Follow, copy and native file
  export remain available. `/` focuses modal search without changing the
  dashboard query; View options retains real display settings and adds optional
  syntax tinting. Wrapping is enabled initially and disables horizontal scrolling;
  long unbroken/Unicode messages remain bounded by the viewport.
- Collapsed rows show the full original message and keep aligned gutters.
  Expanded events have a blue left guide and a bordered JSON panel inset 28px
  before the message column, matching the reference. Its 34px header includes
  field count and Copy JSON; code uses 12px text with 18px line height. Long JSON
  is selectable and scrolls inside a bounded code pane; the full 14-line resource
  example fits without a vertical scrollbar. Expansion follows the original
  event across tail updates. Original text remains intact for copy/export.
- Native vectors use one coordinate system and scaled strokes: log document,
  inspect, CPU, memory, network, disclosure, playback and action glyphs. No
  raster dependency or font-symbol substitution is required for these icons.

Verified with 67 passing tests, including pointer actions for list switching,
container-specific menus, sort/search/reset, Live/Follow and JSON expansion;
newest-first ordering, wrap geometry, Follow pause/resume, JSON alignment;
long-value wrapping; inspect scrolling; keyboard/disabled controls; menu/modal
dismissal; dropdown keyboard opening/selection/dismissal and selection inside a
modal; and bounds at 1280×820, 1280×660 and 760×580 in both themes.
Reference card and 1140×704 modal geometry are checked at 1280×800 in both themes; reference action
targets, search keyboard focus, memory sorting and counted filters have
interaction coverage.
Terminal tests check measured grid geometry, compact telemetry access, inline
rename input, focused split routing for Quick Exec/Clear/report, radar switching,
closed-shell actions, IPv6 sockets, missing tools/permissions and network resets.
The SSH fixture checks real cipher/fingerprint events and Linux detail snapshots.
Loading tests cover first response, real empty results, stale data after errors,
content retained during refresh, inspect dismissal, and shell output/close. Loading
scenes render at all supported sizes and in light and dark themes.
Login tests check reference geometry at 1278×689, saved-host selection and secret
reset, authentication switching, small-window scrolling, password visibility,
port controls, command copying and invalid-connection rejection.
Native screenshots were inspected in dark and light themes. Screenshots use
isolated fixture data, never saved profiles or cached credentials. The SSH
protocol fixture covers existing remote operations; a real Linux/Docker host
still needs an acceptance pass for its particular environment.

[Connection screen](screenshots/login.png) ·
[Workspace](screenshots/workspace-reference.png) ·
[Light workspace](screenshots/workspace-reference-light.png) ·
[Compact workspace](screenshots/workspace-reference-small.png) ·
[Split workspace](screenshots/split.png) ·
[Processes](screenshots/workspace-reference-processes.png) ·
[Security](screenshots/workspace-reference-security.png) ·
[Containers](screenshots/docker.png) ·
[Reference grid](screenshots/docker-reference.png) ·
[Reference list](screenshots/table-reference.png) ·
[List view](screenshots/table.png) ·
[Inspect](screenshots/inspect.png) ·
[Logs modal](screenshots/logs.png) ·
[Reference logs](screenshots/logs-reference.png) ·
[Expanded JSON](screenshots/logs-expanded.png) ·
[Reference login](screenshots/login-reference.png) ·
[Login Appearance menu](screenshots/login-appearance.png) ·
[Tail dropdown](screenshots/logs-tail-menu.png) ·
[Small time dropdown](screenshots/logs-time-small-light.png) ·
[Log options](screenshots/logs-menu.png) ·
[Small list](screenshots/table-small-light.png) ·
[Small inspect](screenshots/inspect-small-light.png) ·
[Small logs](screenshots/logs-small-light.png)

The pre-polish Rust source is archived locally in
`backups/ssh-console-before-ui-polish-2026-10-26.tar.gz`.

Loading previews: [Telemetry](screenshots/telemetry-loading.png) ·
[Docker](screenshots/docker-loading.png) ·
[Logs](screenshots/logs-loading.png) ·
[Inspect](screenshots/inspect-loading.png) ·
[Compact light telemetry](screenshots/telemetry-loading-small-light.png).
