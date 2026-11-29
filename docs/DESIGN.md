# Design

The interface keeps the zinc surfaces, blue accent and terminal aesthetic.
Inter and system typography handle navigation and forms; terminals, host addresses,
keys, IDs and log output retain monospace text.
The Docker workspace uses embedded, licensed Inter and JetBrains Mono fonts. The native controls operate on real Docker state. The titlebar retains macOS window buttons, dragging and zooming.
Terminal and Docker share the same titlebar, navigation and footer, including host
copying, live counts, Appearance and Disconnect. Switching views preserves terminal
channels. The terminal is laid
out on a 1440×900 design canvas is measured at 8/9 scale in a 1280×800 native window. It has a 32px native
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
- Login keeps the dot-grid canvas and blue gradient action, inside a square
  workbench titled `new session` with `ssh-2.0 · encrypted · host keys pinned` in
  its border. Saved hosts read as `ssh_config` blocks (`Host`, `HostName`, `User`,
  `Port`, auth and whether credentials are saved). The form opens with
  `connect to <name>` and the live command `$ ssh user@host -p port`; host, user and
  port are colour-matched to the markers on their field labels. Auth is a
  `( ) password` / `(•) private key` choice, checkboxes read `[x]`, and the action is
  `⏎ connect <name>`. Remove asks for confirmation (`delete` or `[esc] cancel`).
  Private-key loading, passphrases, import/export and Appearance are unchanged;
  the left credential note keeps its accurate owner-only, unencrypted wording. At
  short heights the command preview is hidden so the password field fits.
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
- The console modal has a 1140px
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
  before the message column. Its 34px header includes
  field count and Copy JSON; code uses 12px text with 18px line height. Long JSON
  is selectable and scrolls inside a bounded code pane; the full 14-line resource
  example fits without a vertical scrollbar. Expansion follows the original
  event across tail updates. Original text remains intact for copy/export.
- Native vectors use one coordinate system and scaled strokes: log document,
  inspect, CPU, memory, network, disclosure, playback and action glyphs. No
  raster dependency or font-symbol substitution is required for these icons.

Screenshots and previews come from isolated `qa` fixture scenes (see Previews below),
never saved profiles or cached credentials.

## Previews

Build with the `qa` feature to render deterministic fixture scenes (never part of
a release build):

```sh
./scripts/cargo.sh build --features qa
SSH_CONSOLE_QA_SCENE=workspace-reference SSH_CONSOLE_QA_OUTPUT=/tmp/workspace.png \
  ./target/debug/ssh-console
```

- Screens: `login`, `key`, `workspace`, `split`, `docker`, `table`, `logs`,
  `logs-expanded`, `inspect`, `profiles`, `error`, `connecting`.
- Reference layouts: `login-reference` (with `SSH_CONSOLE_QA_SIZE=login-reference`),
  `workspace-reference`, `workspace-reference-processes`,
  `workspace-reference-security`, `docker-reference`, `table-reference`,
  `logs-reference`.
- Menus: `profiles-menu`, `logs-menu`, `logs-tail-menu`, `logs-time-menu`,
  `login-appearance-menu`.
- Loading: `telemetry-loading`, `processes-loading`, `security-loading`,
  `docker-loading`, `table-loading`, `docker-refreshing`, `action-loading`,
  `inspect-loading`, `logs-loading`, `logs-refreshing`, `shell-loading`.
- Errors: `telemetry-error`, `docker-error-missing`, `docker-error-permission`,
  `docker-error-daemon`, `docker-error-other`.

Append `-light` to a scene for the light theme and set `SSH_CONSOLE_QA_SIZE=small`
for the minimum window size. Screenshot builds use borderless windows so a
1280×800 logical canvas can be captured exactly.
