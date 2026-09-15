"use client";

import { useState } from "react";

export interface ConnectValues {
  host: string;
  port: number;
  username: string;
  password: string;
  privateKey: string;
  passphrase: string;
}

const inputCls =
  "w-full rounded-lg border border-zinc-300 bg-white px-3 py-2 text-base sm:text-sm text-zinc-900 " +
  "outline-none transition-colors placeholder:text-zinc-400 " +
  "focus:border-accent focus:ring-2 focus:ring-accent/20 " +
  "dark:border-zinc-700 dark:bg-zinc-900 dark:text-zinc-100 dark:placeholder:text-zinc-500";

export default function ConnectForm({
  connecting,
  error,
  onConnect,
}: {
  connecting: boolean;
  error: string | null;
  onConnect: (v: ConnectValues) => void;
}) {
  const [host, setHost] = useState("");
  const [port, setPort] = useState("22");
  const [username, setUsername] = useState("");
  const [authMode, setAuthMode] = useState<"password" | "key">("password");
  const [password, setPassword] = useState("");
  const [privateKey, setPrivateKey] = useState("");
  const [passphrase, setPassphrase] = useState("");
  const [showSecret, setShowSecret] = useState(false);

  const submit = (e: React.FormEvent) => {
    e.preventDefault();
    onConnect({
      host: host.trim(),
      port: parseInt(port, 10) || 22,
      username: username.trim(),
      password: authMode === "password" ? password : "",
      privateKey: authMode === "key" ? privateKey : "",
      passphrase: authMode === "key" ? passphrase : "",
    });
  };

  const valid =
    host.trim().length > 0 &&
    username.trim().length > 0 &&
    (authMode === "password" ? password.length > 0 : privateKey.trim().length > 0);

  return (
    <form onSubmit={submit} className="flex flex-col gap-4">
      <div className="grid grid-cols-1 gap-3 sm:grid-cols-[1fr_96px]">
        <label className="flex flex-col gap-1.5">
          <span className="text-xs font-medium text-zinc-500 dark:text-zinc-400">
            Host / IP address
          </span>
          <input
            className={`${inputCls} font-mono`}
            placeholder="192.168.1.10"
            value={host}
            onChange={(e) => setHost(e.target.value)}
            autoComplete="off"
            spellCheck={false}
          />
        </label>
        <label className="flex flex-col gap-1.5">
          <span className="text-xs font-medium text-zinc-500 dark:text-zinc-400">Port</span>
          <input
            className={`${inputCls} font-mono`}
            placeholder="22"
            value={port}
            onChange={(e) => setPort(e.target.value.replace(/[^0-9]/g, ""))}
            inputMode="numeric"
          />
        </label>
      </div>

      <label className="flex flex-col gap-1.5">
        <span className="text-xs font-medium text-zinc-500 dark:text-zinc-400">Username</span>
        <input
          className={`${inputCls} font-mono`}
          placeholder="root"
          value={username}
          onChange={(e) => setUsername(e.target.value)}
          autoComplete="username"
          spellCheck={false}
        />
      </label>

      <div className="grid grid-cols-2 gap-1 rounded-md border border-zinc-300 p-1 dark:border-zinc-700">
        {(["password", "key"] as const).map((m) => (
          <button
            key={m}
            type="button"
            onClick={() => setAuthMode(m)}
            className={`rounded px-3 py-1.5 text-sm transition-colors ${
              authMode === m
                ? "bg-accent font-medium text-white"
                : "text-zinc-500 hover:bg-zinc-100 dark:text-zinc-400 dark:hover:bg-zinc-800"
            }`}
          >
            {m === "password" ? "Password" : "Private key"}
          </button>
        ))}
      </div>

      {authMode === "password" ? (
        <label className="flex flex-col gap-1.5">
          <span className="text-xs font-medium text-zinc-500 dark:text-zinc-400">Password</span>
          <div className="relative">
            <input
              className={`${inputCls} pr-16`}
              type={showSecret ? "text" : "password"}
              placeholder="••••••••"
              value={password}
              onChange={(e) => setPassword(e.target.value)}
              autoComplete="current-password"
            />
            <button
              type="button"
              onClick={() => setShowSecret((s) => !s)}
              className="absolute top-1/2 right-2 -translate-y-1/2 rounded px-2 py-1 text-xs text-zinc-500 hover:bg-zinc-100 dark:text-zinc-400 dark:hover:bg-zinc-800"
            >
              {showSecret ? "Hide" : "Show"}
            </button>
          </div>
        </label>
      ) : (
        <>
          <label className="flex flex-col gap-1.5">
            <span className="text-xs font-medium text-zinc-500 dark:text-zinc-400">
              Private key (OpenSSH PEM)
            </span>
            <textarea
              className={`${inputCls} min-h-28 font-mono text-xs`}
              placeholder="-----BEGIN OPENSSH PRIVATE KEY-----"
              value={privateKey}
              onChange={(e) => setPrivateKey(e.target.value)}
              spellCheck={false}
            />
          </label>
          <label className="flex flex-col gap-1.5">
            <span className="text-xs font-medium text-zinc-500 dark:text-zinc-400">
              Key passphrase <span className="font-normal">(optional)</span>
            </span>
            <input
              className={inputCls}
              type={showSecret ? "text" : "password"}
              value={passphrase}
              onChange={(e) => setPassphrase(e.target.value)}
              autoComplete="off"
            />
          </label>
        </>
      )}

      {error && (
        <p className="rounded-md border border-red-300 bg-red-50 px-3 py-2 text-sm text-red-700 dark:border-red-900 dark:bg-red-950/40 dark:text-red-300">
          {error}
        </p>
      )}

      <button
        type="submit"
        disabled={!valid || connecting}
        className="rounded-md border border-accent/40 bg-accent px-4 py-2.5 text-sm font-medium text-white transition-colors hover:bg-accent-strong disabled:cursor-not-allowed disabled:opacity-50"
      >
        {connecting ? "Connecting…" : "Connect"}
      </button>
      <p className="text-center text-xs text-zinc-400 dark:text-zinc-500">
        Credentials are kept in memory for this session only — never stored.
      </p>
    </form>
  );
}
