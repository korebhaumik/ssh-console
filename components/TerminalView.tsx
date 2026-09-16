"use client";

import { useEffect, useRef } from "react";
import type { SshSocket } from "../lib/ssh-socket";

/**
 * A single xterm.js session bound to one remote shell channel.
 * Stays mounted while its tab is open (hidden when inactive) so the
 * remote shell and scrollback survive tab switches.
 */
export default function TerminalView({
  socket,
  shellId,
  kind,
  container,
  active,
}: {
  socket: SshSocket;
  shellId: string;
  kind: "host" | "docker";
  container?: string;
  active: boolean;
}) {
  const containerRef = useRef<HTMLDivElement>(null);
  const stateRef = useRef<{
    term: any;
    fit: any;
    opened: boolean;
    failed: boolean;
  } | null>(null);

  // Keep latest props for async callbacks without re-running the effect.
  const liveRef = useRef({ socket, shellId, kind, container });
  useEffect(() => {
    liveRef.current = { socket, shellId, kind, container };
  }, [socket, shellId, kind, container]);

  useEffect(() => {
    let disposed = false;
    let term: any = null;
    let fit: any = null;
    let offData = () => {};
    let offClosed = () => {};
    let ro: ResizeObserver | null = null;

    (async () => {
      const { Terminal } = await import("@xterm/xterm");
      const { FitAddon } = await import("@xterm/addon-fit");
      if (disposed || !containerRef.current) return;

      const dark = window.matchMedia("(prefers-color-scheme: dark)").matches;
      term = new Terminal({
        cursorBlink: true,
        fontSize: 13,
        fontFamily: "ui-monospace, SFMono-Regular, Menlo, Consolas, monospace",
        scrollback: 5000,
        theme: dark
          ? {
              background: "#0c0e12",
              foreground: "#d4d4d8",
              cursor: "#4C73EC",
              selectionBackground: "rgba(76, 115, 236, 0.3)",
            }
          : {
              background: "#ffffff",
              foreground: "#27272a",
              cursor: "#4C73EC",
              selectionBackground: "rgba(76, 115, 236, 0.25)",
            },
      });
      fit = new FitAddon();
      term.loadAddon(fit);
      term.open(containerRef.current);
      stateRef.current = { term, fit, opened: false, failed: false };

      const { socket, shellId, kind, container } = liveRef.current;

      const dataSub = term.onData((data: string) => socket.writeShell(shellId, data));
      offData = () => {
        try {
          dataSub.dispose();
        } catch {
          // ignore
        }
      };
      offClosed = socket.onShellClosed(shellId, () => {
        term?.writeln("\r\n\x1b[90m— session closed —\x1b[0m");
      });
      socket.onShellData(shellId, (data: string) => term?.write(data));

      const open = () => {
        const dims = safeFit(fit, term);
        const p =
          kind === "docker" && container
            ? socket.openDockerShell(shellId, container, dims.cols, dims.rows)
            : socket.openShell(shellId, dims.cols, dims.rows);
        p.then(() => {
          if (stateRef.current) stateRef.current.opened = true;
        }).catch((e: Error) => {
          if (stateRef.current) stateRef.current.failed = true;
          term?.writeln(`\x1b[31mFailed to open session: ${e.message}\x1b[0m`);
        });
      };

      // Fit once visible; hidden tabs have 0 width so retry on activation.
      if (containerRef.current.clientWidth > 0) {
        fit.fit();
        open();
      } else {
        term.writeln("\x1b[90mWaiting for tab…\x1b[0m");
        const t = setTimeout(() => {
          if (!disposed && stateRef.current && !stateRef.current.opened) {
            try {
              fit.fit();
              term.clear();
              open();
            } catch {
              // will retry on activation via resize
            }
          }
        }, 500);
        void t;
      }

      ro = new ResizeObserver(() => {
        if (!term || !fit) return;
        if (!containerRef.current || containerRef.current.clientWidth === 0) return;
        try {
          const before = { cols: term.cols, rows: term.rows };
          fit.fit();
          if (term.cols !== before.cols || term.rows !== before.rows) {
            liveRef.current.socket.resizeShell(shellId, term.cols, term.rows);
          }
        } catch {
          // ignore transient fit errors
        }
      });
      if (containerRef.current) ro.observe(containerRef.current);
    })();

    return () => {
      disposed = true;
      offData();
      offClosed();
      ro?.disconnect();
      try {
        liveRef.current.socket.closeShell(liveRef.current.shellId);
      } catch {
        // ignore
      }
      try {
        stateRef.current?.term?.dispose();
      } catch {
        // ignore
      }
      stateRef.current = null;
    };
    // Mount once per shell tab lifetime.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  // Refire fit when this tab becomes active (was hidden → 0 width).
  useEffect(() => {
    if (!active) return;
    const st = stateRef.current;
    if (!st || !containerRef.current) return;
    requestAnimationFrame(() => {
      try {
        st.fit.fit();
        if (!st.opened && !st.failed) {
          // Shell was never opened because the tab was hidden at mount.
          const { socket, shellId, kind, container } = liveRef.current;
          st.term.clear();
          const dims = { cols: st.term.cols || 80, rows: st.term.rows || 24 };
          const p =
            kind === "docker" && container
              ? socket.openDockerShell(shellId, container, dims.cols, dims.rows)
              : socket.openShell(shellId, dims.cols, dims.rows);
          p.then(() => (st.opened = true)).catch((e: Error) => {
            st.failed = true;
            st.term.writeln(`\x1b[31mFailed to open session: ${e.message}\x1b[0m`);
          });
        } else {
          liveRef.current.socket.resizeShell(
            liveRef.current.shellId,
            st.term.cols,
            st.term.rows
          );
        }
      } catch {
        // ignore
      }
    });
  }, [active]);

  return <div ref={containerRef} className="h-full w-full bg-white dark:bg-[#0c0e12]" />;
}

function safeFit(fit: any, term: any): { cols: number; rows: number } {
  try {
    fit.fit();
    return { cols: term.cols || 80, rows: term.rows || 24 };
  } catch {
    return { cols: 80, rows: 24 };
  }
}
