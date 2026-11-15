"use client";

import { useEffect, useState } from "react";
import Link from "next/link";
import { usePathname } from "next/navigation";
import { 
  LayoutDashboard, 
  AlertTriangle, 
  ClipboardList, 
  HardHat, 
  Network, 
  BarChart3, 
  Radio, 
  PlusCircle, 
  ShieldCheck, 
  User, 
  UserCheck, 
  ShieldAlert,
  Send,
} from "lucide-react";
import { cn } from "@/lib/utils";
import { AuthApi, AuthUser } from "@/domain/api/client";

export function Sidebar() {
  const pathname = usePathname();
  const [user, setUser] = useState<AuthUser | null>(null);

  useEffect(() => {
    AuthApi.getCurrentUser().then(setUser).catch(() => {});
  }, []);

  const role = user?.role || "REPORTER";

  const navItems = role === "REPORTER" ? [
    { name: "My Reports", href: "/app/reporter", icon: ClipboardList },
    { name: "Report Problem", href: "/app/reporter/report", icon: PlusCircle },
  ] : role === "TECHNICIAN" ? [
    { name: "My Jobs", href: "/app/technician", icon: HardHat },
  ] : role === "TRIAGE_MANAGER" ? [
    { name: "Operations", href: "/app/operations", icon: Send },
    { name: "Triage Queue", href: "/app/manager", icon: UserCheck },
    { name: "Operations Command", href: "/app", icon: LayoutDashboard },
    { name: "Live Signal Intake", href: "/app/intake", icon: Radio },
    { name: "All Incidents", href: "/app/incidents", icon: AlertTriangle },
    { name: "All Tasks", href: "/app/tasks", icon: ClipboardList },
    { name: "Analytics & SLA", href: "/app/analytics", icon: BarChart3 },
  ] : role === "SUPERVISOR" ? [
    { name: "Operations", href: "/app/operations", icon: Send },
    { name: "Verification Dossier", href: "/app/supervisor", icon: ShieldCheck },
    { name: "Triage Queue", href: "/app/manager", icon: UserCheck },
    { name: "All Incidents", href: "/app/incidents", icon: AlertTriangle },
    { name: "All Tasks", href: "/app/tasks", icon: ClipboardList },
    { name: "Analytics & SLA", href: "/app/analytics", icon: BarChart3 },
  ] : [
    { name: "Operations", href: "/app/operations", icon: Send },
    { name: "Admin Governance", href: "/app/admin", icon: ShieldAlert },
    { name: "Operations Command", href: "/app", icon: LayoutDashboard },
    { name: "Triage Queue", href: "/app/manager", icon: UserCheck },
    { name: "Supervisor Dossier", href: "/app/supervisor", icon: ShieldCheck },
    { name: "Technician Copilot", href: "/app/technician", icon: HardHat },
    { name: "Reporter Portal", href: "/app/reporter", icon: User },
    { name: "Incidents", href: "/app/incidents", icon: AlertTriangle },
    { name: "Tasks", href: "/app/tasks", icon: ClipboardList },
    { name: "Graph Topology", href: "/app/graph", icon: Network },
    { name: "Analytics", href: "/app/analytics", icon: BarChart3 },
  ];

  return (
    <div className="hidden md:flex md:w-64 md:flex-col md:fixed md:inset-y-0 bg-[var(--color-surface)] border-r border-[var(--color-border)] shadow-sm">
      <div className="flex flex-col flex-grow pt-5 pb-4 overflow-y-auto">
        
        {/* Brand Header */}
        <div className="flex items-center flex-shrink-0 px-6 mb-6">
          <Link href="/" className="flex items-center gap-2.5">
            <span className="inline-flex h-8 w-8 items-center justify-center rounded-md bg-[var(--color-brand-green-soft)] text-[var(--color-brand-green-dark)] font-bold text-sm">
              OP
            </span>
            <div>
              <span className="text-base font-semibold text-[var(--color-content-primary)] tracking-tight block">OpsPilot</span>
              <span className="block text-[10px] text-[var(--color-content-secondary)] font-mono">CampusOps Core</span>
            </div>
          </Link>
        </div>

        {/* Logged User Context Pill */}
        {user && (
          <div className="mx-4 mb-6 p-3 bg-[var(--color-soft-surface)] border border-[var(--color-border)] rounded-xl">
            <span className="text-[10px] font-mono text-[var(--color-brand-green-dark)] block font-bold uppercase tracking-wider">
              {user.role}
            </span>
            <span className="text-xs font-semibold text-[var(--color-content-primary)] truncate block mt-0.5">
              {user.name}
            </span>
            <span className="text-[10px] text-[var(--color-content-secondary)] block truncate">
              {user.department}
            </span>
          </div>
        )}

        {/* Navigation Items */}
        <nav className="flex-1 px-4 space-y-1">
          {navItems.map((item) => {
            const isActive = pathname === item.href || (pathname.startsWith(item.href + "/") && item.href !== "/app");
            return (
              <Link
                key={item.name}
                href={item.href}
                className={cn(
                  isActive
                    ? "bg-[var(--color-brand-green-soft)] text-[var(--color-brand-green-dark)] font-semibold relative"
                    : "text-[var(--color-content-secondary)] hover:bg-[var(--color-soft-surface)] hover:text-[var(--color-content-primary)]",
                  "group flex items-center px-3.5 py-2.5 text-xs rounded-lg transition-colors"
                )}
              >
                {isActive && (
                  <div className="absolute left-0 top-1/2 -translate-y-1/2 w-1 h-5 bg-[var(--color-brand-green)] rounded-r" />
                )}
                <item.icon
                  className={cn(
                    isActive ? "text-[var(--color-brand-green-dark)]" : "text-[var(--color-content-muted)] group-hover:text-[var(--color-content-secondary)]",
                    "mr-3 flex-shrink-0 h-4 w-4"
                  )}
                />
                {item.name}
              </Link>
            );
          })}
        </nav>
      </div>
    </div>
  );
}
