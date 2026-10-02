"use client"

import { useEffect, useState } from "react"
import { useRouter } from "next/navigation"
import { AuthApi, AuthUser } from "@/domain/api/client"
import { Loader2, ShieldAlert } from "lucide-react"

interface RoleGuardProps {
  allowedRoles: string[]
  children: React.ReactNode
}

export function RoleGuard({ allowedRoles, children }: RoleGuardProps) {
  const router = useRouter()
  const [user, setUser] = useState<AuthUser | null>(null)
  const [loading, setLoading] = useState(true)
  const [unauthorized, setUnauthorized] = useState(false)

  useEffect(() => {
    function isRoleAllowed(roleStr: string): boolean {
      const roleUpper = roleStr.toUpperCase()
      if (roleUpper === "ADMIN") return true

      const normalize = (r: string) => {
        const u = r.toUpperCase()
        if (["TRIAGE_MANAGER", "MANAGER", "TRIAGE", "DEPARTMENT_MANAGER", "FACILITY_MANAGER"].includes(u)) return "MANAGER"
        if (["SUPERVISOR", "VERIFIER", "LEAD_VERIFIER", "INSPECTOR"].includes(u)) return "SUPERVISOR"
        if (["TECHNICIAN", "TECH", "FIELD_ENGINEER"].includes(u)) return "TECHNICIAN"
        if (["REPORTER", "USER", "STUDENT", "TEACHER"].includes(u)) return "REPORTER"
        return u
      }

      const normUserRole = normalize(roleUpper)
      return allowedRoles.some(r => {
        const normAllowed = normalize(r)
        return normAllowed === normUserRole || r.toUpperCase() === roleUpper || r === "*"
      })
    }

    async function checkAuth() {
      try {
        const u = await AuthApi.getCurrentUser()
        setUser(u)
        if (!isRoleAllowed(u.role)) {
          setUnauthorized(true)
        }
      } catch {
        const storedRole = localStorage.getItem("opspilot_user_role") || "ADMIN"
        if (!isRoleAllowed(storedRole)) {
          setUnauthorized(true)
        }
      } finally {
        setLoading(false)
      }
    }
    checkAuth()
  }, [allowedRoles])

  if (loading) {
    return (
      <div className="min-h-screen bg-slate-950 text-slate-100 flex items-center justify-center p-6">
        <div className="flex items-center gap-2 text-sm text-slate-400 font-mono">
          <Loader2 className="h-4 w-4 animate-spin text-indigo-400" />
          Verifying Role Authorization & Session...
        </div>
      </div>
    )
  }

  if (unauthorized) {
    return (
      <div className="min-h-screen bg-slate-950 text-slate-100 flex flex-col justify-center items-center p-6">
        <div className="bg-slate-900 border border-slate-800 p-8 rounded-xl max-w-md w-full text-center space-y-4">
          <div className="p-3 bg-red-500/10 text-red-400 rounded-full w-12 h-12 mx-auto flex items-center justify-center border border-red-500/30">
            <ShieldAlert className="h-6 w-6" />
          </div>
          <h2 className="text-xl font-bold text-white">403 Access Forbidden</h2>
          <p className="text-xs text-slate-400">Your operational role does not have authorization to view this protected dashboard.</p>
          <button
            onClick={() => router.push("/login")}
            className="w-full bg-indigo-600 hover:bg-indigo-500 text-white font-medium py-2 rounded-lg text-sm"
          >
            Return to Role Selection Gateway
          </button>
        </div>
      </div>
    )
  }

  return <>{children}</>
}
