"use client"

import { useEffect, useState } from "react"
import { usePathname, useRouter } from "next/navigation"
import { Sidebar } from "@/components/layout/sidebar"
import { Topbar } from "@/components/layout/topbar"
import { AuthApi, AuthUser } from "@/domain/api/client"
import { ShieldAlert } from "lucide-react"

// Role-based allowed path prefixes
const ROLE_PATH_MAP: Record<string, string[]> = {
  REPORTER: ["/app/reporter", "/app/incidents", "/app"],
  TECHNICIAN: ["/app/technician", "/app/tasks", "/app/incidents", "/app"],
  TRIAGE_MANAGER: ["/app/manager", "/app/incidents", "/app/tasks", "/app/intake", "/app/graph", "/app/analytics", "/app"],
  SUPERVISOR: ["/app/supervisor", "/app/manager", "/app/incidents", "/app/tasks", "/app/analytics", "/app"],
  ADMIN: ["/app/admin", "/app/manager", "/app/technician", "/app/reporter", "/app/supervisor", "/app/incidents", "/app/tasks", "/app/intake", "/app/graph", "/app/analytics", "/app"],
}

export default function AppLayout({ children }: { children: React.ReactNode }) {
  const pathname = usePathname()
  const router = useRouter()
  const [user, setUser] = useState<AuthUser | null>(null)
  const [authorized, setAuthorized] = useState<boolean>(false)
  const [loading, setLoading] = useState<boolean>(true)

  useEffect(() => {
    async function verifyAuth() {
      if (typeof window === "undefined") return

      const token = localStorage.getItem("opspilot_session_token")
      if (!token) {
        router.push("/login")
        return
      }

      try {
        const currentUser = await AuthApi.getCurrentUser()
        setUser(currentUser)

        // Verify role authorization for protected routes
        const role = (currentUser.role || "REPORTER").trim()

        // Direct path checking for role isolation
        if (pathname.startsWith("/app/admin") && role !== "ADMIN") {
          setAuthorized(false)
        } else if (pathname.startsWith("/app/manager") && !["TRIAGE_MANAGER", "SUPERVISOR", "ADMIN"].includes(role)) {
          setAuthorized(false)
        } else if (pathname.startsWith("/app/technician") && !["TECHNICIAN", "ADMIN"].includes(role)) {
          setAuthorized(false)
        } else if (pathname.startsWith("/app/operations") && !["TRIAGE_MANAGER", "SUPERVISOR", "ADMIN"].includes(role)) {
          setAuthorized(false)
        } else if (pathname.startsWith("/app/supervisor") && !["SUPERVISOR", "ADMIN"].includes(role)) {
          setAuthorized(false)
        } else {
          setAuthorized(true)
        }
      } catch {
        localStorage.removeItem("opspilot_session_token")
        router.push("/login")
      } finally {
        setLoading(false)
      }
    }

    verifyAuth()
  }, [pathname, router])

  if (loading) {
    return (
      <div className="min-h-screen bg-[var(--color-canvas)] text-[var(--color-content-primary)] flex items-center justify-center font-mono text-sm">
        <div className="flex items-center gap-3 text-[var(--color-brand-green-dark)] animate-pulse">
          <span className="inline-flex h-8 w-8 items-center justify-center rounded-md bg-[var(--color-brand-green-soft)] text-[var(--color-brand-green-dark)] font-bold text-xs">
            OP
          </span>
          Authenticating OpsPilot Session...
        </div>
      </div>
    )
  }

  if (!authorized) {
    return (
      <div className="min-h-screen bg-[var(--color-canvas)] text-[var(--color-content-primary)] flex flex-col items-center justify-center p-6 text-center">
        <div className="bg-[var(--color-surface)] border border-rose-200 p-8 rounded-xl max-w-md space-y-4 shadow-sm">
          <div className="p-3 bg-rose-50 text-rose-700 rounded-full w-14 h-14 mx-auto flex items-center justify-center border border-rose-200">
            <ShieldAlert className="h-8 w-8 text-rose-600" />
          </div>
          <h2 className="text-xl font-bold text-[var(--color-content-primary)]">403 — Unauthorized Role Access</h2>
          <p className="text-xs text-[var(--color-content-secondary)]">
            Your authenticated role <span className="font-mono text-[var(--color-brand-green-dark)] font-bold">({user?.role})</span> does not have authorization to view this operational dashboard.
          </p>
          <div className="pt-2">
            <button
              onClick={() => {
                const target = user?.role === "ADMIN" ? "/app/admin" : user?.role === "TRIAGE_MANAGER" ? "/app/manager" : user?.role === "SUPERVISOR" ? "/app/supervisor" : user?.role === "TECHNICIAN" ? "/app/technician" : "/app/reporter"
                router.push(target)
              }}
              className="bg-[var(--color-content-primary)] hover:bg-black text-white font-medium px-4 py-2 rounded-lg text-xs transition-colors"
            >
              Return to Authorized Dashboard
            </button>
          </div>
        </div>
      </div>
    )
  }

  return (
    <div className="min-h-screen bg-[var(--color-canvas)] text-[var(--color-content-primary)] font-sans">
      <Sidebar />
      <div className="md:pl-64 flex flex-col min-h-screen">
        <Topbar />
        <main className="flex-1 p-4 md:p-6">
          {children}
        </main>
      </div>
    </div>
  )
}

