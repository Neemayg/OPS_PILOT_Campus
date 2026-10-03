"use client";

import { useEffect, useRef, useState } from "react";
import { useRouter } from "next/navigation";
import { Search, LogOut, Shield } from "lucide-react";
import { AuthApi, AuthUser } from "@/domain/api/client";

export function Topbar() {
  const router = useRouter();
  const searchInputRef = useRef<HTMLInputElement>(null);
  const [backendLive, setBackendLive] = useState<boolean | null>(null);
  const [user, setUser] = useState<AuthUser | null>(null);

  useEffect(() => {
    const handleKeyDown = (e: KeyboardEvent) => {
      if ((e.metaKey || e.ctrlKey) && e.key === 'k') {
        e.preventDefault();
        searchInputRef.current?.focus();
      }
    };
    document.addEventListener("keydown", handleKeyDown);
    return () => document.removeEventListener("keydown", handleKeyDown);
  }, []);

  useEffect(() => {
    fetch(`${process.env.NEXT_PUBLIC_API_URL || "http://localhost:8000"}/health`, { method: "GET" })
      .then(res => setBackendLive(res.ok))
      .catch(() => setBackendLive(false));

    AuthApi.getCurrentUser().then(setUser).catch(() => {});
  }, []);

  const handleLogout = async () => {
    try {
      await AuthApi.logout();
    } catch {
      // Clear local storage regardless
    } finally {
      if (typeof window !== "undefined") {
        localStorage.removeItem("opspilot_session_token");
        localStorage.removeItem("opspilot_user_role");
        localStorage.removeItem("opspilot_user_id");
      }
      router.push("/login");
    }
  };

  return (
    <header className="h-16 flex items-center justify-between border-b border-[var(--color-border)] bg-[var(--color-surface)] px-4 sm:px-6 lg:px-8 shadow-xs">
      <div className="flex items-center gap-3">
        <div className="text-xs font-mono font-medium text-[var(--color-content-secondary)] flex items-center gap-2">
          <Shield className="h-3.5 w-3.5 text-[var(--color-brand-green)]" />
          CampusOps · Demo University
        </div>

        {backendLive === true && (
          <span className="inline-flex items-center gap-1.5 px-2.5 py-0.5 rounded-full text-[10px] font-mono font-medium bg-[var(--color-brand-green-soft)] text-[var(--color-brand-green-dark)] border border-[var(--color-brand-green)]/20" title="Connected to live Rust Axum Core backend">
            <span className="h-1.5 w-1.5 rounded-full bg-[var(--color-brand-green)] animate-pulse"></span>
            LIVE RUST CORE
          </span>
        )}

        {backendLive === false && (
          <span className="inline-flex items-center gap-1.5 px-2.5 py-0.5 rounded-full text-[10px] font-mono font-medium bg-amber-50 text-amber-800 border border-amber-200">
            <span className="h-1.5 w-1.5 rounded-full bg-amber-500"></span>
            STANDALONE ADAPTER
          </span>
        )}
      </div>

      <div className="flex items-center gap-4">
        {user && (
          <div className="flex items-center gap-3 border-l border-[var(--color-border)] pl-4">
            <div className="h-7 w-7 rounded-full bg-[var(--color-brand-green-soft)] text-[var(--color-brand-green-dark)] border border-[var(--color-brand-green)]/30 flex items-center justify-center text-xs font-bold font-mono">
              {user.name.substring(0, 2).toUpperCase()}
            </div>
            <div className="hidden sm:block text-left">
              <span className="text-xs font-semibold text-[var(--color-content-primary)] block leading-tight">{user.name}</span>
              <span className="text-[10px] font-mono text-[var(--color-brand-green-dark)] block">{user.role}</span>
            </div>
          </div>
        )}

        <button
          onClick={handleLogout}
          className="text-xs font-mono text-[var(--color-content-secondary)] hover:text-[var(--color-error)] flex items-center gap-1.5 bg-[var(--color-soft-surface)] hover:bg-[var(--color-error-surface)] border border-[var(--color-border)] px-3 py-1.5 rounded-lg transition-colors"
          title="Sign out of session"
        >
          <LogOut className="h-3.5 w-3.5" />
          <span>Sign Out</span>
        </button>
      </div>
    </header>
  );
}
