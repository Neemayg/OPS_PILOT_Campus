"use client"

import { useEffect, useState } from "react"
import { Card, CardContent } from "@/components/ui/card"
import { Button } from "@/components/ui/button"
import { Badge } from "@/components/ui/badge"
import { ShieldAlert, Users, Wrench, Building2, Sliders, Cpu, Activity, RefreshCw } from "lucide-react"
import { RoleGuard } from "@/components/layout/RoleGuard"
const USERS_SEED = [
  { id: "reporter-teacher", name: "Prof. Ananya Sharma", role: "REPORTER", scope: "Academic Dept", status: "ACTIVE" },
  { id: "manager-sarah", name: "Sarah Jenkins", role: "TRIAGE_MANAGER", scope: "Facility Ops", status: "ACTIVE" },
  { id: "technician-dave", name: "Dave Miller", role: "TECHNICIAN", scope: "HVAC Team", status: "ACTIVE" },
  { id: "supervisor-ravi", name: "Ravi Kumar", role: "SUPERVISOR", scope: "HVAC Operations", status: "ACTIVE" },
  { id: "admin-principal", name: "Principal Admin", role: "ADMIN", scope: "IT Infrastructure", status: "ACTIVE" },
]

const DEPARTMENTS = ["Facility Management", "Academic Department", "HVAC Operations", "IT Infrastructure", "Security & Safety"]

export default function AdminDashboard() {
  return (
    <RoleGuard allowedRoles={["ADMIN"]}>
      <AdminDashboardContent />
    </RoleGuard>
  )
}

function AdminDashboardContent() {
  const [activeTab, setActiveTab] = useState<"users" | "departments" | "integrations" | "policies">("users")

  return (
    <div className="max-w-7xl mx-auto space-y-6">
      {/* Header */}
      <div className="flex flex-col md:flex-row md:items-center justify-between gap-4 border-b border-[var(--color-border)] pb-5">
        <div>
          <div className="flex items-center gap-2 mb-1">
            <span className="inline-flex items-center px-2.5 py-0.5 rounded-full text-[10px] font-mono font-medium bg-rose-50 text-rose-800 border border-rose-200">
              ADMIN COMMAND CENTER
            </span>
            <span className="text-xs text-[var(--color-content-secondary)] font-mono">System Governance & User Administration</span>
          </div>
          <h1 className="text-2xl font-bold tracking-tight text-[var(--color-content-primary)]">System Administration</h1>
          <p className="text-[var(--color-content-secondary)] text-sm mt-0.5">Manage organization structure, RBAC roles, department scope, equipment integration boundaries, and policy controls.</p>
        </div>
        <Button variant="outline" className="border-[var(--color-border)] text-[var(--color-content-secondary)] hover:bg-[var(--color-soft-surface)] text-xs">
          <RefreshCw className="h-3.5 w-3.5 mr-1.5" />
          Refresh Fleet Telemetry
        </Button>
      </div>

      {/* Navigation Tabs */}
      <div className="flex gap-2 border-b border-[var(--color-border)] pb-3 font-mono text-xs">
        <button
          onClick={() => setActiveTab("users")}
          className={`px-4 py-2 rounded-lg font-medium transition-all ${activeTab === "users" ? "bg-[var(--color-content-primary)] text-white font-bold" : "text-[var(--color-content-secondary)] hover:bg-[var(--color-soft-surface)]"}`}
        >
          User & Role Management
        </button>
        <button
          onClick={() => setActiveTab("departments")}
          className={`px-4 py-2 rounded-lg font-medium transition-all ${activeTab === "departments" ? "bg-[var(--color-content-primary)] text-white font-bold" : "text-[var(--color-content-secondary)] hover:bg-[var(--color-soft-surface)]"}`}
        >
          Departments & Teams
        </button>
        <button
          onClick={() => setActiveTab("integrations")}
          className={`px-4 py-2 rounded-lg font-medium transition-all ${activeTab === "integrations" ? "bg-[var(--color-content-primary)] text-white font-bold" : "text-[var(--color-content-secondary)] hover:bg-[var(--color-soft-surface)]"}`}
        >
          Equipment Integration Boundaries
        </button>
        <button
          onClick={() => setActiveTab("policies")}
          className={`px-4 py-2 rounded-lg font-medium transition-all ${activeTab === "policies" ? "bg-[var(--color-content-primary)] text-white font-bold" : "text-[var(--color-content-secondary)] hover:bg-[var(--color-soft-surface)]"}`}
        >
          Policy Engine Governance
        </button>
      </div>

      {/* Tab Contents */}
      {activeTab === "users" && (
        <Card className="bg-[var(--color-surface)] border border-[var(--color-border)] p-6 space-y-4 rounded-xl shadow-xs">
          <div className="flex items-center justify-between">
            <h3 className="text-sm font-semibold text-[var(--color-content-primary)]">Registered Organization Users</h3>
            <Button className="bg-[var(--color-content-primary)] hover:bg-black text-white text-xs">+ Add User</Button>
          </div>
          <div className="overflow-x-auto border border-[var(--color-border)] rounded-lg">
            <table className="w-full text-left text-xs font-mono">
              <thead className="bg-[var(--color-soft-surface)] text-[var(--color-content-secondary)] uppercase">
                <tr>
                  <th className="p-3">User ID</th>
                  <th className="p-3">Full Name</th>
                  <th className="p-3">Canonical Role</th>
                  <th className="p-3">Department Scope</th>
                  <th className="p-3">Status</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-[var(--color-border)]">
                {USERS_SEED.map((u) => (
                  <tr key={u.id} className="hover:bg-[var(--color-soft-surface)]/50">
                    <td className="p-3 text-[var(--color-brand-green-dark)] font-bold">{u.id}</td>
                    <td className="p-3 text-[var(--color-content-primary)]">{u.name}</td>
                    <td className="p-3">
                      <span className="inline-flex items-center px-2 py-0.5 rounded text-[10px] bg-[var(--color-soft-surface)] text-[var(--color-content-primary)] font-semibold border border-[var(--color-border)]">{u.role}</span>
                    </td>
                    <td className="p-3 text-[var(--color-content-secondary)]">{u.scope}</td>
                    <td className="p-3 text-emerald-700 font-medium">{u.status}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </Card>
      )}

      {activeTab === "departments" && (
        <Card className="bg-[var(--color-surface)] border border-[var(--color-border)] p-6 space-y-4 rounded-xl shadow-xs">
          <h3 className="text-sm font-semibold text-[var(--color-content-primary)]">Organization Hierarchy</h3>
          <div className="grid grid-cols-1 sm:grid-cols-2 md:grid-cols-3 gap-4">
            {DEPARTMENTS.map((dept, i) => (
              <div key={i} className="bg-[var(--color-soft-surface)] p-4 rounded-lg border border-[var(--color-border)] space-y-2">
                <div className="flex items-center gap-2">
                  <Building2 className="h-4 w-4 text-[var(--color-brand-green)]" />
                  <span className="font-semibold text-sm text-[var(--color-content-primary)]">{dept}</span>
                </div>
                <p className="text-xs text-[var(--color-content-secondary)] font-mono">Scope: Main Campus Complex</p>
              </div>
            ))}
          </div>
        </Card>
      )}

      {activeTab === "integrations" && (
        <Card className="bg-[var(--color-surface)] border border-[var(--color-border)] p-6 space-y-4 rounded-xl shadow-xs">
          <h3 className="text-sm font-semibold text-[var(--color-content-primary)]">Physical Action vs Digital Boundary Rules</h3>
          <div className="bg-[var(--color-soft-surface)] p-4 rounded-lg border border-[var(--color-border)] space-y-2 text-xs font-mono">
            <div className="flex items-center justify-between text-[var(--color-content-primary)]">
              <span className="font-bold">Equipment Breaker MCB-B14</span>
              <span className="inline-flex items-center px-2 py-0.5 rounded text-[10px] bg-amber-50 text-amber-800 border border-amber-200">PHYSICAL CONFIRMATION REQUIRED</span>
            </div>
            <p className="text-[var(--color-content-secondary)]">OpsPilot digital control plane does NOT claim physical execution. Technician must confirm de-energization on site.</p>
          </div>
        </Card>
      )}

      {activeTab === "policies" && (
        <Card className="bg-[var(--color-surface)] border border-[var(--color-border)] p-6 space-y-4 rounded-xl shadow-xs">
          <h3 className="text-sm font-semibold text-[var(--color-content-primary)]">Active Operational Policies</h3>
          <div className="space-y-3 font-mono text-xs">
            <div className="bg-[var(--color-soft-surface)] p-3 rounded border border-[var(--color-border)] flex justify-between items-center">
              <div>
                <span className="text-[var(--color-brand-green-dark)] font-bold block">POL-CAMPUSOPS-SAFETY-001</span>
                <span className="text-[var(--color-content-secondary)]">Tier 3 & Safety Critical Prohibits Autonomous Execution</span>
              </div>
              <span className="inline-flex items-center px-2 py-0.5 rounded text-[10px] bg-[var(--color-brand-green-soft)] text-[var(--color-brand-green-dark)] border border-[var(--color-brand-green)]/20 font-bold">ENFORCED</span>
            </div>
          </div>
        </Card>
      )}
    </div>
  )
}

