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
  "w-full rounded border border-zinc-300 bg-white px-2.5 py-1.5 font-mono text-xs text-zinc-900 transition-colors " +
  "placeholder:text-zinc-400 focus:border-accent focus:outline-none " +
  "dark:border-zinc-800 dark:bg-[#07090d] dark:text-zinc-100 dark:placeholder:text-zinc-600";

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
    <form onSubmit={submit} className="flex flex-col gap-3.5 animate-fade-up">
      {/* Saved Profiles Dropdown Picker */}
      {profiles.length > 0 && (
        <div className="flex flex-col gap-1">
          <div className="flex items-center justify-between">
            <span className="font-mono text-[10px] uppercase tracking-wider text-zinc-500">
              # saved profiles
            </span>
            {selectedProfileId && (
              <button
                type="button"
                onClick={handleDeleteCurrentProfile}
                className="font-mono text-[10px] text-red-500 hover:text-red-400 hover:underline"
              >
                [delete profile]
              </button>
            )}
          </div>
          <div className="relative">
            <select
              value={selectedProfileId || "new"}
              onChange={(e) => handleProfileSelectChange(e.target.value)}
              className={`${inputCls} appearance-none pr-7`}
            >
              <option value="new">+ new session profile…</option>
              {profiles.map((p) => (
                <option key={p.id} value={p.id}>
                  {p.name} ({p.username}@{p.host}{p.port !== 22 ? `:${p.port}` : ""})
                </option>
              ))}
            </select>
            <div className="pointer-events-none absolute right-2.5 top-1/2 -translate-y-1/2 font-mono text-[10px] text-zinc-500">
              ▼
            </div>
          </div>
        </div>
      )}

      {/* Host & Port */}
      <div className="flex flex-col gap-1">
        <span className="font-mono text-[10px] uppercase tracking-wider text-zinc-500">
          # target host
        </span>
        <div className="grid grid-cols-[1fr_80px] gap-2">
          <label className="flex flex-col gap-0.5">
            <input
              className={inputCls}
              placeholder="hostname or ip"
              value={host}
              onChange={(e) => setHost(e.target.value)}
              autoComplete="off"
              spellCheck={false}
              autoFocus
            />
          </label>
          <label className="flex flex-col gap-0.5">
            <input
              className={inputCls}
              placeholder="22"
              value={port}
              onChange={(e) => setPort(e.target.value.replace(/[^0-9]/g, ""))}
              inputMode="numeric"
            />
          </label>
        </div>
      </div>

      {/* Username & Profile Name */}
      <div className="grid grid-cols-1 gap-2 sm:grid-cols-2">
        <label className="flex flex-col gap-1">
          <span className="font-mono text-[10px] uppercase tracking-wider text-zinc-500">
            user
          </span>
          <input
            className={inputCls}
            placeholder="root"
            value={username}
            onChange={(e) => setUsername(e.target.value)}
            autoComplete="username"
            spellCheck={false}
          />
        </label>
        <label className="flex flex-col gap-1">
          <span className="font-mono text-[10px] uppercase tracking-wider text-zinc-500">
            label (optional)
          </span>
          <input
            className={inputCls}
            placeholder="prod-vm"
            value={profileName}
            onChange={(e) => setProfileName(e.target.value)}
            spellCheck={false}
          />
        </label>
      </div>

      {/* Auth Mode Toggle */}
      <div className="flex flex-col gap-1 pt-1">
        <div className="flex items-center justify-between">
          <span className="font-mono text-[10px] uppercase tracking-wider text-zinc-500">
            # authentication
          </span>
          <div className="flex rounded border border-zinc-300 dark:border-zinc-800 bg-zinc-100 dark:bg-[#07090d] p-0.5">
            <button
              type="button"
              onClick={() => setAuthMode("password")}
              className={`rounded px-2 py-0.5 font-mono text-[11px] transition-colors ${
                authMode === "password"
                  ? "bg-white text-zinc-900 dark:bg-zinc-800 dark:text-zinc-100"
                  : "text-zinc-500 hover:text-zinc-800 dark:text-zinc-400 dark:hover:text-zinc-200"
              }`}
            >
              password
            </button>
            <button
              type="button"
              onClick={() => setAuthMode("key")}
              className={`rounded px-2 py-0.5 font-mono text-[11px] transition-colors ${
                authMode === "key"
                  ? "bg-white text-zinc-900 dark:bg-zinc-800 dark:text-zinc-100"
                  : "text-zinc-500 hover:text-zinc-800 dark:text-zinc-400 dark:hover:text-zinc-200"
              }`}
            >
              private key
            </button>
          </div>
        </div>

        {/* Password vs Private Key Field */}
        {authMode === "password" ? (
          <div className="relative mt-1">
            <input
              className={`${inputCls} pr-14`}
              type={showSecret ? "text" : "password"}
              placeholder="••••••••••••"
              value={password}
              onChange={(e) => setPassword(e.target.value)}
              autoComplete="current-password"
            />
            <button
              type="button"
              onClick={() => setShowSecret((s) => !s)}
              className="absolute right-2 top-1/2 -translate-y-1/2 font-mono text-[10px] text-zinc-500 hover:text-zinc-800 dark:text-zinc-400 dark:hover:text-zinc-200"
            >
              {showSecret ? "[hide]" : "[show]"}
            </button>
          </div>
        ) : (
          <div className="mt-1 flex flex-col gap-2">
            <div className="flex items-center justify-between">
              <span className="font-mono text-[10px] text-zinc-500">
                OpenSSH PEM or ed25519
              </span>
              <button
                type="button"
                onClick={() => fileInputRef.current?.click()}
                className="font-mono text-[10px] text-accent hover:underline"
              >
                [load key file]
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
              className={`${inputCls} min-h-24 text-[11px]`}
              placeholder="-----BEGIN OPENSSH PRIVATE KEY-----&#10;..."
              value={privateKey}
              onChange={(e) => setPrivateKey(e.target.value)}
              spellCheck={false}
            />
            <div className="relative">
              <input
                className={`${inputCls} pr-14`}
                type={showSecret ? "text" : "password"}
                placeholder="passphrase (optional)"
                value={passphrase}
                onChange={(e) => setPassphrase(e.target.value)}
                autoComplete="off"
              />
              <button
                type="button"
                onClick={() => setShowSecret((s) => !s)}
                className="absolute right-2 top-1/2 -translate-y-1/2 font-mono text-[10px] text-zinc-500 hover:text-zinc-800 dark:text-zinc-400 dark:hover:text-zinc-200"
              >
                {showSecret ? "[hide]" : "[show]"}
              </button>
            </div>
          </div>
        )}
      </div>

      {/* Minimal Save Profile Checkboxes */}
      <div className="flex flex-col gap-1 pt-1 font-mono text-[11px]">
        <label className="flex cursor-pointer items-center gap-2 text-zinc-600 select-none dark:text-zinc-400">
          <input
            type="checkbox"
            checked={saveProfile}
            onChange={(e) => setSaveProfile(e.target.checked)}
            className="h-3.5 w-3.5 rounded border-zinc-300 accent-[#4C73EC] dark:border-zinc-700"
          />
          <span>remember host profile</span>
        </label>

        {saveProfile && (
          <label className="ml-5 flex cursor-pointer items-center gap-2 text-zinc-500 select-none dark:text-zinc-500">
            <input
              type="checkbox"
              checked={saveCredentials}
              onChange={(e) => setSaveCredentials(e.target.checked)}
              className="h-3.5 w-3.5 rounded border-zinc-300 accent-[#4C73EC] dark:border-zinc-700"
            />
            <span>cache credentials in browser storage</span>
          </label>
        )}
      </div>

      {/* Error Message (✗-style terminal error) */}
      {error && (
        <div className="rounded border border-red-500/30 bg-red-500/10 px-3 py-2 font-mono text-xs text-red-600 dark:text-red-400">
          ✗ {error}
        </div>
      )}

      {/* Connect Button */}
      <button
        type="submit"
        disabled={!valid || connecting}
        className="mt-1 flex items-center justify-center gap-2 rounded bg-accent py-2 font-mono text-xs font-semibold text-white transition-colors hover:bg-accent-strong disabled:cursor-not-allowed disabled:opacity-40"
      >
        <span>❯</span>
        <span>{connecting ? "connecting to host…" : "connect session"}</span>
      </button>

      {/* Memory-only security footnote */}
      <div className="pt-1 text-center font-mono text-[10px] text-zinc-400 dark:text-zinc-600">
        # memory-only: credentials never persisted to server disk
      </div>
    </form>
  );
}
