"use client"

import { useState } from "react"
import { useRouter } from "next/navigation"
import { Card, CardContent } from "@/components/ui/card"
import { Button } from "@/components/ui/button"
import { Badge } from "@/components/ui/badge"
import { Shield, User, Wrench, CheckCircle2, UserCheck, ShieldAlert } from "lucide-react"
import { AuthApi } from "@/domain/api/client"

const ROLES = [
  { id: "REPORTER", label: "Reporter", desc: "Teacher, Student, Department Staff", icon: User, color: "bg-blue-500", redirect: "/app/reporter" },
  { id: "TRIAGE_MANAGER", label: "Triage Manager", desc: "Facility Ops, Helpdesk, Department Manager", icon: UserCheck, color: "bg-amber-500", redirect: "/app/manager" },
  { id: "TECHNICIAN", label: "Technician", desc: "HVAC, Electrical, Field Engineers", icon: Wrench, color: "bg-emerald-500", redirect: "/app/technician" },
  { id: "SUPERVISOR", label: "Supervisor / Verifier", desc: "Quality Inspector, Lead Verifier", icon: CheckCircle2, color: "bg-purple-500", redirect: "/app/supervisor" },
  { id: "ADMIN", label: "Administrator", desc: "System Administrator, Tenant Command", icon: ShieldAlert, color: "bg-red-500", redirect: "/app/admin" },
]

export default function LoginPage() {
  const router = useRouter()
  const [selectedRole, setSelectedRole] = useState("REPORTER")
  const [username, setUsername] = useState("ananya.sharma")
  const [loading, setLoading] = useState(false)
  const [error, setError] = useState<string | null>(null)

  const handleLogin = async (roleId?: string) => {
    const role = roleId || selectedRole
    setLoading(true)
    setError(null)

    try {
      const res = await AuthApi.login(username, role)
      if (typeof window !== "undefined") {
        localStorage.setItem("opspilot_session_token", res.session_token)
        localStorage.setItem("opspilot_user_role", res.user.role)
        localStorage.setItem("opspilot_user_id", res.user.id)
      }

      const roleObj = ROLES.find(r => r.id === res.user.role)
      const targetRoute = roleObj ? roleObj.redirect : "/app"
      router.push(targetRoute)
    } catch (e: any) {
      setError(e.message || "Failed to authenticate session.")
    } finally {
      setLoading(false)
    }
  }

  return (
    <div className="min-h-screen bg-slate-950 text-slate-100 flex flex-col justify-center items-center p-4">
      <div className="w-full max-w-2xl">
        <div className="text-center mb-8">
          <div className="inline-flex items-center gap-2 bg-indigo-500/10 border border-indigo-500/20 px-3 py-1 rounded-full text-indigo-400 text-xs font-mono mb-4">
            <Shield className="h-3.5 w-3.5" />
            REAL-WORLD RBAC AUTHENTICATION GATEWAY
          </div>
          <h1 className="text-3xl font-bold tracking-tight text-white mb-2">OpsPilot Role Selection</h1>
          <p className="text-slate-400 text-sm">Select an operational role to access your dedicated workflow dashboard.</p>
        </div>

        {error && (
          <div className="mb-6 p-4 bg-red-500/10 border border-red-500/30 rounded-lg text-red-400 text-sm">
            {error}
          </div>
        )}

        <div className="grid grid-cols-1 md:grid-cols-2 gap-4 mb-6">
          {ROLES.map((role) => {
            const Icon = role.icon
            const isSelected = selectedRole === role.id
            return (
              <Card
                key={role.id}
                onClick={() => setSelectedRole(role.id)}
                className={`cursor-pointer transition-all duration-200 bg-slate-900 border ${
                  isSelected ? "border-indigo-500 bg-indigo-950/20 ring-1 ring-indigo-500" : "border-slate-800 hover:border-slate-700"
                }`}
              >
                <CardContent className="p-4 flex items-start gap-4">
                  <div className={`p-2.5 rounded-lg text-white ${role.color}`}>
                    <Icon className="h-5 w-5" />
                  </div>
                  <div className="flex-1">
                    <div className="flex items-center justify-between">
                      <h3 className="font-semibold text-white text-sm">{role.label}</h3>
                      {isSelected && <Badge className="bg-indigo-600 text-white text-[10px]">SELECTED</Badge>}
                    </div>
                    <p className="text-xs text-slate-400 mt-1">{role.desc}</p>
                  </div>
                </CardContent>
              </Card>
            )
          })}
        </div>

        <Card className="bg-slate-900 border-slate-800 p-6">
          <div className="space-y-4">
            <div>
              <label className="block text-xs font-mono text-slate-400 mb-1">USERNAME OR EMAIL</label>
              <input
                type="text"
                value={username}
                onChange={(e) => setUsername(e.target.value)}
                className="w-full bg-slate-950 border border-slate-800 rounded-lg px-3 py-2 text-sm text-slate-100 focus:outline-none focus:border-indigo-500"
              />
            </div>
            <Button
              onClick={() => handleLogin()}
              disabled={loading}
              className="w-full bg-indigo-600 hover:bg-indigo-500 text-white font-medium py-2 rounded-lg"
            >
              {loading ? "Authenticating Session..." : `Enter as ${selectedRole}`}
            </Button>
          </div>
        </Card>
      </div>
    </div>
  )
}
