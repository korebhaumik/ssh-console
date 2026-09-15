"use client";

import { useEffect, useRef, useState } from "react";
import type { SavedProfile } from "../lib/types";

export interface ConnectValues {
  host: string;
  port: number;
  username: string;
  password: string;
  privateKey: string;
  passphrase: string;
}

const STORAGE_KEY = "ssh_saved_profiles";

const inputCls =
  "w-full rounded-lg border border-zinc-300 bg-white px-3 py-2 text-sm text-zinc-900 transition-colors " +
  "placeholder:text-zinc-400 focus:border-accent focus:outline-none focus:ring-2 focus:ring-accent/20 " +
  "dark:border-zinc-700 dark:bg-zinc-950 dark:text-zinc-100 dark:placeholder:text-zinc-500";

export default function ConnectForm({
  connecting,
  error,
  onConnect,
}: {
  connecting: boolean;
  error: string | null;
  onConnect: (v: ConnectValues) => void;
}) {
  const [profiles, setProfiles] = useState<SavedProfile[]>([]);
  const [selectedProfileId, setSelectedProfileId] = useState<string>("");
  const [profileName, setProfileName] = useState("");
  const [saveProfile, setSaveProfile] = useState(true);
  const [saveCredentials, setSaveCredentials] = useState(true);

  const [host, setHost] = useState("");
  const [port, setPort] = useState("22");
  const [username, setUsername] = useState("");
  const [authMode, setAuthMode] = useState<"password" | "key">("password");
  const [password, setPassword] = useState("");
  const [privateKey, setPrivateKey] = useState("");
  const [passphrase, setPassphrase] = useState("");
  const [showSecret, setShowSecret] = useState(false);

  const fileInputRef = useRef<HTMLInputElement>(null);

  // Load saved profiles from localStorage on mount
  useEffect(() => {
    try {
      const raw = localStorage.getItem(STORAGE_KEY);
      if (raw) {
        const parsed: SavedProfile[] = JSON.parse(raw);
        if (Array.isArray(parsed) && parsed.length > 0) {
          setProfiles(parsed);
          const latest = [...parsed].sort((a, b) => (b.updatedAt || 0) - (a.updatedAt || 0))[0];
          applyProfile(latest);
        }
      }
    } catch {
      // Ignore localStorage read errors
    }
  }, []);

  const persistProfiles = (updated: SavedProfile[]) => {
    setProfiles(updated);
    try {
      localStorage.setItem(STORAGE_KEY, JSON.stringify(updated));
    } catch {
      // Ignore storage write errors
    }
  };

  const applyProfile = (p: SavedProfile) => {
    setSelectedProfileId(p.id);
    setProfileName(p.name || "");
    setHost(p.host || "");
    setPort(String(p.port || 22));
    setUsername(p.username || "");
    setAuthMode(p.authMode || "password");
    setPassword(p.password || "");
    setPrivateKey(p.privateKey || "");
    setPassphrase(p.passphrase || "");
    setSaveCredentials(p.saveCredentials ?? true);
    setSaveProfile(true);
  };

  const handleProfileSelectChange = (id: string) => {
    if (!id || id === "new") {
      setSelectedProfileId("");
      setProfileName("");
      setHost("");
      setPort("22");
      setUsername("");
      setPassword("");
      setPrivateKey("");
      setPassphrase("");
      setSaveProfile(true);
      return;
    }

    const p = profiles.find((item) => item.id === id);
    if (p) {
      applyProfile(p);
    }
  };

  const handleDeleteCurrentProfile = () => {
    if (!selectedProfileId) return;
    const next = profiles.filter((p) => p.id !== selectedProfileId);
    persistProfiles(next);
    if (next.length > 0) {
      applyProfile(next[0]);
    } else {
      handleProfileSelectChange("new");
    }
  };

  const saveCurrentProfile = () => {
    if (!host.trim() || !username.trim()) return;
    const targetId = selectedProfileId || `profile_${Date.now()}`;
    const name =
      profileName.trim() ||
      `${username.trim()}@${host.trim()}${port !== "22" && port ? `:${port}` : ""}`;

    const p: SavedProfile = {
      id: targetId,
      name,
      host: host.trim(),
      port: parseInt(port, 10) || 22,
      username: username.trim(),
      authMode,
      password: saveCredentials && authMode === "password" ? password : "",
      privateKey: saveCredentials && authMode === "key" ? privateKey : "",
      passphrase: saveCredentials && authMode === "key" ? passphrase : "",
      saveCredentials,
      updatedAt: Date.now(),
    };

    const exists = profiles.some((item) => item.id === targetId);
    const next = exists
      ? profiles.map((item) => (item.id === targetId ? p : item))
      : [p, ...profiles];

    persistProfiles(next);
    setSelectedProfileId(p.id);
    setProfileName(p.name);
  };

  const handleKeyFileUpload = (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0];
    if (!file) return;
    const reader = new FileReader();
    reader.onload = (event) => {
      const content = event.target?.result;
      if (typeof content === "string") {
        setPrivateKey(content);
      }
    };
    reader.readAsText(file);
    e.target.value = "";
  };

  const submit = (e: React.FormEvent) => {
    e.preventDefault();
    if (saveProfile) {
      saveCurrentProfile();
    }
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
      {/* Saved Profiles Dropdown Picker */}
      {profiles.length > 0 && (
        <div className="flex flex-col gap-1.5">
          <div className="flex items-center justify-between">
            <span className="text-xs font-medium text-zinc-500 dark:text-zinc-400">
              Saved Host Profile
            </span>
            {selectedProfileId && (
              <button
                type="button"
                onClick={handleDeleteCurrentProfile}
                className="flex items-center gap-1 text-xs text-red-500 hover:underline dark:text-red-400"
              >
                <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
                  <path d="M3 6h18" />
                  <path d="M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6" />
                  <path d="M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2" />
                </svg>
                Delete profile
              </button>
            )}
          </div>
          <div className="relative">
            <select
              value={selectedProfileId || "new"}
              onChange={(e) => handleProfileSelectChange(e.target.value)}
              className={`${inputCls} appearance-none pr-8 font-medium`}
            >
              <option value="new">+ New Connection…</option>
              {profiles.map((p) => (
                <option key={p.id} value={p.id}>
                  {p.name} ({p.username}@{p.host}{p.port !== 22 ? `:${p.port}` : ""})
                </option>
              ))}
            </select>
            <div className="pointer-events-none absolute right-3 top-1/2 -translate-y-1/2 text-zinc-400">
              <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
                <polyline points="6 9 12 15 18 9" />
              </svg>
            </div>
          </div>
        </div>
      )}

      {/* Profile Name (Optional) */}
      <label className="flex flex-col gap-1.5">
        <span className="text-xs font-medium text-zinc-500 dark:text-zinc-400">
          Profile Name <span className="font-normal">(optional)</span>
        </span>
        <input
          className={inputCls}
          placeholder="e.g. Production VM, Dev Server"
          value={profileName}
          onChange={(e) => setProfileName(e.target.value)}
          spellCheck={false}
        />
      </label>

      {/* Host & Port */}
      <div className="grid grid-cols-1 gap-3 sm:grid-cols-[1fr_88px]">
        <label className="flex flex-col gap-1.5">
          <span className="text-xs font-medium text-zinc-500 dark:text-zinc-400">
            Host / IP Address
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

      {/* Username */}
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

      {/* Auth Mode Toggle */}
      <div className="grid grid-cols-2 gap-1 rounded-lg border border-zinc-200 bg-zinc-100 p-1 dark:border-zinc-800 dark:bg-zinc-950">
        {(["password", "key"] as const).map((m) => (
          <button
            key={m}
            type="button"
            onClick={() => setAuthMode(m)}
            className={`rounded-md py-1.5 text-xs font-medium transition-colors ${
              authMode === m
                ? "bg-white text-zinc-900 shadow-xs dark:bg-zinc-800 dark:text-zinc-100"
                : "text-zinc-500 hover:text-zinc-900 dark:text-zinc-400 dark:hover:text-zinc-200"
            }`}
          >
            {m === "password" ? "Password" : "Private Key"}
          </button>
        ))}
      </div>

      {/* Password vs Private Key Field */}
      {authMode === "password" ? (
        <label className="flex flex-col gap-1.5">
          <span className="text-xs font-medium text-zinc-500 dark:text-zinc-400">Password</span>
          <div className="relative">
            <input
              className={`${inputCls} pr-10`}
              type={showSecret ? "text" : "password"}
              placeholder="••••••••"
              value={password}
              onChange={(e) => setPassword(e.target.value)}
              autoComplete="current-password"
            />
            <button
              type="button"
              onClick={() => setShowSecret((s) => !s)}
              aria-label={showSecret ? "Hide password" : "Show password"}
              className="absolute right-2.5 top-1/2 -translate-y-1/2 rounded p-1 text-zinc-400 hover:text-zinc-600 dark:text-zinc-500 dark:hover:text-zinc-300"
            >
              {showSecret ? (
                <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
                  <path d="M9.88 9.88a3 3 0 1 0 4.24 4.24" />
                  <path d="M10.73 5.08A10.43 10.43 0 0 1 12 5c7 0 10 7 10 7a13.16 13.16 0 0 1-1.67 2.68" />
                  <path d="M6.61 6.61A13.526 13.526 0 0 0 2 12s3 7 10 7a9.74 9.74 0 0 0 5.39-1.61" />
                  <line x1="2" y1="2" x2="22" y2="22" />
                </svg>
              ) : (
                <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
                  <path d="M2 12s3-7 10-7 10 7 10 7-3 7-10 7-10-7-10-7Z" />
                  <circle cx="12" cy="12" r="3" />
                </svg>
              )}
            </button>
          </div>
        </label>
      ) : (
        <div className="flex flex-col gap-3">
          <div className="flex flex-col gap-1.5">
            <div className="flex items-center justify-between">
              <span className="text-xs font-medium text-zinc-500 dark:text-zinc-400">
                Private Key (OpenSSH PEM)
              </span>
              <button
                type="button"
                onClick={() => fileInputRef.current?.click()}
                className="flex items-center gap-1 text-[11px] font-medium text-accent hover:underline"
              >
                <svg width="11" height="11" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
                  <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4" />
                  <polyline points="17 8 12 3 7 8" />
                  <line x1="12" y1="3" x2="12" y2="15" />
                </svg>
                Load key file
              </button>
              <input
                ref={fileInputRef}
                type="file"
                accept=".pem,.key,.pub,id_rsa,id_ed25519,id_ecdsa,*"
                className="hidden"
                onChange={handleKeyFileUpload}
              />
            </div>
            <textarea
              className={`${inputCls} min-h-24 font-mono text-xs`}
              placeholder="-----BEGIN OPENSSH PRIVATE KEY-----"
              value={privateKey}
              onChange={(e) => setPrivateKey(e.target.value)}
              spellCheck={false}
            />
          </div>

          <label className="flex flex-col gap-1.5">
            <span className="text-xs font-medium text-zinc-500 dark:text-zinc-400">
              Key Passphrase <span className="font-normal">(optional)</span>
            </span>
            <input
              className={inputCls}
              type={showSecret ? "text" : "password"}
              value={passphrase}
              onChange={(e) => setPassphrase(e.target.value)}
              autoComplete="off"
            />
          </label>
        </div>
      )}

      {/* Minimal Save Profile Checkboxes */}
      <div className="flex flex-col gap-1.5 pt-1">
        <label className="flex cursor-pointer items-center gap-2 select-none">
          <input
            type="checkbox"
            checked={saveProfile}
            onChange={(e) => setSaveProfile(e.target.checked)}
            className="h-4 w-4 rounded border-zinc-300 text-accent focus:ring-accent/20 dark:border-zinc-700 dark:bg-zinc-800"
          />
          <span className="text-xs text-zinc-700 dark:text-zinc-300">
            Save profile for fast reconnect
          </span>
        </label>

        {saveProfile && (
          <label className="ml-6 flex cursor-pointer items-center gap-2 select-none">
            <input
              type="checkbox"
              checked={saveCredentials}
              onChange={(e) => setSaveCredentials(e.target.checked)}
              className="h-3.5 w-3.5 rounded border-zinc-300 text-accent focus:ring-accent/20 dark:border-zinc-700 dark:bg-zinc-800"
            />
            <span className="text-[11px] text-zinc-500 dark:text-zinc-400">
              Remember credentials locally
            </span>
          </label>
        )}
      </div>

      {/* Error Message */}
      {error && (
        <p className="rounded-md border border-red-300 bg-red-50 px-3 py-2 text-xs text-red-700 dark:border-red-900/50 dark:bg-red-950/40 dark:text-red-300">
          {error}
        </p>
      )}

      {/* Connect Button */}
      <button
        type="submit"
        disabled={!valid || connecting}
        className="mt-1 rounded-lg bg-accent py-2.5 text-sm font-medium text-white transition-colors hover:bg-accent-strong disabled:cursor-not-allowed disabled:opacity-50"
      >
        {connecting ? "Connecting…" : "Connect"}
      </button>

      <p className="text-center text-[11px] text-zinc-400 dark:text-zinc-500">
        Saved profiles are stored in your browser&apos;s local storage.
      </p>
    </form>
  );
}
