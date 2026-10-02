"use client"
import { useEffect, useState } from "react"
import Link from "next/link"
import { usePathname } from "next/navigation"
import { 
  LayoutDashboard, 
  AlertTriangle, 
  ClipboardList, 
  HardHat, 
  Radio, 
  ShieldCheck, 
  Building2, 
  FilePlus, 
  Activity,
  Sliders,
  LogOut
} from "lucide-react"
import { cn } from "@/lib/utils"

interface NavItem {
  name: string
  href: string
  icon: any
  roles?: string[]
}

const ALL_NAV_ITEMS: NavItem[] = [
  { name: "Reporter Portal", href: "/app/reporter", icon: FilePlus, roles: ["REPORTER"] },
  { name: "Submit Issue", href: "/app/reporter/report", icon: FilePlus, roles: ["REPORTER"] },
  
  { name: "Triage Queue", href: "/app/manager", icon: LayoutDashboard, roles: ["TRIAGE_MANAGER", "MANAGER", "DEPARTMENT_MANAGER", "ADMIN"] },
  { name: "Field Workspace", href: "/app/technician", icon: HardHat, roles: ["TECHNICIAN", "ADMIN"] },
  { name: "Verification Queue", href: "/app/supervisor", icon: ShieldCheck, roles: ["SUPERVISOR", "ADMIN"] },
  { name: "Admin Command Center", href: "/app/admin", icon: Sliders, roles: ["ADMIN"] },
  { name: "Integrations Control", href: "/app/admin/integrations", icon: Building2, roles: ["ADMIN"] },
  
  { name: "All Incidents", href: "/app/incidents", icon: AlertTriangle, roles: ["TRIAGE_MANAGER", "MANAGER", "DEPARTMENT_MANAGER", "SUPERVISOR", "ADMIN"] },
  { name: "All Tasks", href: "/app/tasks", icon: ClipboardList, roles: ["TRIAGE_MANAGER", "MANAGER", "TECHNICIAN", "SUPERVISOR", "ADMIN"] },
  { name: "Live Signal Intake", href: "/app/intake", icon: Radio, roles: ["TRIAGE_MANAGER", "MANAGER", "ADMIN"] },
]

export function Sidebar() {
  const pathname = usePathname()
  const [userRole, setUserRole] = useState<string>("REPORTER")

  useEffect(() => {
    try {
      const storedUser = localStorage.getItem("opspilot_user")
      if (storedUser) {
        const parsed = JSON.parse(storedUser)
        if (parsed.role) setUserRole(parsed.role.toUpperCase())
      }
    } catch {
      setUserRole("REPORTER")
    }
  }, [])

  const filteredNav = ALL_NAV_ITEMS.filter(item => {
    if (!item.roles) return true
    if (userRole === "ADMIN") return true
    return item.roles.includes(userRole)
  })

  return (
    <div className="hidden md:flex md:w-64 md:flex-col md:fixed md:inset-y-0 bg-slate-950 border-r border-slate-800">
      <div className="flex flex-col flex-grow pt-5 pb-4 overflow-y-auto">
        <div className="flex items-center flex-shrink-0 px-6 mb-8">
          <div className="flex items-center gap-2">
            <div className="bg-emerald-500 text-slate-950 p-1.5 rounded font-bold text-xs tracking-wider">
              OPS
            </div>
            <div>
              <span className="text-lg font-bold text-white tracking-tight">OpsPilot</span>
              <span className="block text-[10px] font-mono text-emerald-400 font-semibold">{userRole} PORTAL</span>
            </div>
          </div>
        </div>
        
        <nav className="flex-1 px-3 space-y-1">
          {filteredNav.map((item) => {
            const isActive = pathname === item.href || (pathname.startsWith(item.href + '/') && item.href !== '/app')
            return (
              <Link
                key={item.name}
                href={item.href}
                className={cn(
                  isActive
                    ? "bg-slate-900 text-emerald-400 font-medium relative border-l-2 border-emerald-500"
                    : "text-slate-400 hover:bg-slate-900/60 hover:text-slate-200",
                  "group flex items-center px-3 py-2.5 text-xs font-mono rounded-r transition-colors"
                )}
              >
                <item.icon
                  className={cn(
                    isActive ? "text-emerald-400" : "text-slate-500 group-hover:text-slate-300",
                    "mr-3 flex-shrink-0 h-4 w-4"
                  )}
                  aria-hidden="true"
                />
                {item.name}
              </Link>
            )
          })}
        </nav>
      </div>
    </div>
  )
}
