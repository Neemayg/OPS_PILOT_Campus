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
    <div className="min-h-screen bg-slate-950 text-slate-100 p-6">
      <div className="max-w-7xl mx-auto space-y-6">
        {/* Header */}
        <div className="flex flex-col md:flex-row md:items-center justify-between gap-4 border-b border-slate-800 pb-5">
          <div>
            <div className="flex items-center gap-2 mb-1">
              <Badge className="bg-red-600 text-white font-mono text-[10px]">ADMIN COMMAND CENTER</Badge>
              <span className="text-xs text-slate-400 font-mono">System Governance & User Administration</span>
            </div>
            <h1 className="text-2xl font-bold text-white">System Administration</h1>
            <p className="text-slate-400 text-sm">Manage organization structure, RBAC roles, department scope, equipment integration boundaries, and policy controls.</p>
          </div>
          <Button variant="outline" className="border-slate-800 text-slate-300 hover:bg-slate-800 text-xs">
            <RefreshCw className="h-3.5 w-3.5 mr-1.5" />
            Refresh Fleet Telemetry
          </Button>
        </div>

        {/* Navigation Tabs */}
        <div className="flex gap-2 border-b border-slate-800 pb-3 font-mono text-xs">
          <button
            onClick={() => setActiveTab("users")}
            className={`px-4 py-2 rounded-lg transition-all ${activeTab === "users" ? "bg-red-600 text-white font-bold" : "text-slate-400 hover:bg-slate-900"}`}
          >
            User & Role Management
          </button>
          <button
            onClick={() => setActiveTab("departments")}
            className={`px-4 py-2 rounded-lg transition-all ${activeTab === "departments" ? "bg-red-600 text-white font-bold" : "text-slate-400 hover:bg-slate-900"}`}
          >
            Departments & Teams
          </button>
          <button
            onClick={() => setActiveTab("integrations")}
            className={`px-4 py-2 rounded-lg transition-all ${activeTab === "integrations" ? "bg-red-600 text-white font-bold" : "text-slate-400 hover:bg-slate-900"}`}
          >
            Equipment Integration Boundaries
          </button>
          <button
            onClick={() => setActiveTab("policies")}
            className={`px-4 py-2 rounded-lg transition-all ${activeTab === "policies" ? "bg-red-600 text-white font-bold" : "text-slate-400 hover:bg-slate-900"}`}
          >
            Policy Engine Governance
          </button>
        </div>

        {/* Tab Contents */}
        {activeTab === "users" && (
          <Card className="bg-slate-900 border-slate-800 p-6 space-y-4">
            <div className="flex items-center justify-between">
              <h3 className="text-sm font-semibold text-white">Registered Organization Users</h3>
              <Button className="bg-red-600 hover:bg-red-500 text-white text-xs">+ Add User</Button>
            </div>
            <div className="overflow-x-auto">
              <table className="w-full text-left text-xs font-mono">
                <thead className="bg-slate-950 text-slate-400 uppercase">
                  <tr>
                    <th className="p-3">User ID</th>
                    <th className="p-3">Full Name</th>
                    <th className="p-3">Canonical Role</th>
                    <th className="p-3">Department Scope</th>
                    <th className="p-3">Status</th>
                  </tr>
                </thead>
                <tbody className="divide-y divide-slate-800">
                  {USERS_SEED.map((u) => (
                    <tr key={u.id} className="hover:bg-slate-850">
                      <td className="p-3 text-indigo-400 font-bold">{u.id}</td>
                      <td className="p-3 text-slate-200">{u.name}</td>
                      <td className="p-3">
                        <Badge className="bg-slate-800 text-slate-300">{u.role}</Badge>
                      </td>
                      <td className="p-3 text-slate-400">{u.scope}</td>
                      <td className="p-3 text-emerald-400">{u.status}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          </Card>
        )}

        {activeTab === "departments" && (
          <Card className="bg-slate-900 border-slate-800 p-6 space-y-4">
            <h3 className="text-sm font-semibold text-white">Organization Hierarchy</h3>
            <div className="grid grid-cols-1 sm:grid-cols-2 md:grid-cols-3 gap-4">
              {DEPARTMENTS.map((dept, i) => (
                <div key={i} className="bg-slate-950 p-4 rounded-lg border border-slate-800 space-y-2">
                  <div className="flex items-center gap-2">
                    <Building2 className="h-4 w-4 text-red-400" />
                    <span className="font-semibold text-sm text-white">{dept}</span>
                  </div>
                  <p className="text-xs text-slate-400 font-mono">Scope: Main Campus Complex</p>
                </div>
              ))}
            </div>
          </Card>
        )}

        {activeTab === "integrations" && (
          <Card className="bg-slate-900 border-slate-800 p-6 space-y-4">
            <h3 className="text-sm font-semibold text-white">Physical Action vs Digital Boundary Rules</h3>
            <div className="bg-slate-950 p-4 rounded-lg border border-slate-800 space-y-2 text-xs font-mono">
              <div className="flex items-center justify-between text-slate-300">
                <span>Equipment Breaker MCB-B14</span>
                <Badge className="bg-amber-950 text-amber-400 border-amber-800/40">PHYSICAL CONFIRMATION REQUIRED</Badge>
              </div>
              <p className="text-slate-500">OpsPilot digital control plane does NOT claim physical execution. Technician must confirm de-energization on site.</p>
            </div>
          </Card>
        )}

        {activeTab === "policies" && (
          <Card className="bg-slate-900 border-slate-800 p-6 space-y-4">
            <h3 className="text-sm font-semibold text-white">Active Operational Policies</h3>
            <div className="space-y-3 font-mono text-xs">
              <div className="bg-slate-950 p-3 rounded border border-slate-800 flex justify-between">
                <div>
                  <span className="text-indigo-400 font-bold block">POL-CAMPUSOPS-SAFETY-001</span>
                  <span className="text-slate-400">Tier 3 & Safety Critical Prohibits Autonomous Execution</span>
                </div>
                <Badge className="bg-emerald-950 text-emerald-400 border-emerald-800/40">ENFORCED</Badge>
              </div>
            </div>
          </Card>
        )}
      </div>
    </div>
  )
}
