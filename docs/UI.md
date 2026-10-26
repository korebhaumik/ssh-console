# Native UI refinement

The interface keeps the zinc surfaces, blue accent and terminal aesthetic.
System typography handles navigation and forms; terminals, host addresses,
keys, IDs and log output retain monospace text.

- Shared colors, borders, radii, spacing, hover, selected, disabled and keyboard
  focus states across fields, buttons, dropdowns, menus and dialogs.
- Connection form with explicit labels, password visibility controls, port
  validation, grouped credential preferences and a persistent Connect action.
  Longer forms scroll inside the card while the action stays accessible.
- Terminal tabs with line icons, readable tooltips, inline renaming, compact
  layout controls and a consistent telemetry sidebar.
- Container cards with status badges, clearer resource readings, copyable port
  mappings and labeled actions. Stop/restart live in the More menu.
- Centered container modal with a backdrop, Logs/Inspect tabs, explicit close
  actions and keyboard dismissal. Escape closes an open menu before the modal.
- Log filters grouped into search, severity, tail and time range controls;
  display preferences live in View options. Custom ranges apply explicitly.
  Copy feedback and clear empty/error/loading states finish the flow.

Verified with 14 passing tests, including keyboard/disabled control behavior,
menu/modal dismissal and bounds at 1280×820, 1280×660 and 760×580. Native
screenshots were inspected in dark and light themes. Screenshots use isolated
fixture data, never the user's saved profiles or cached credentials.

[Connection screen](screenshots/login.png) ·
[Workspace](screenshots/workspace.png) ·
[Containers](screenshots/docker.png) ·
[Logs modal](screenshots/logs.png) ·
[Profile dropdown](screenshots/profiles-menu.png) ·
[Log options](screenshots/logs-menu.png) ·
[Light theme](screenshots/workspace-light.png)

The pre-polish Rust source is archived locally in
`backups/ssh-console-before-ui-polish-2026-10-26.tar.gz`.
