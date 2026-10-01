"use client"
import Link from "next/link"
import { usePathname } from "next/navigation"
import { LayoutDashboard, AlertTriangle, ClipboardList, HardHat, Network, BarChart3, Leaf, Radio } from "lucide-react"
import { cn } from "@/lib/utils"

const navigation = [
  { name: "Overview", href: "/app", icon: LayoutDashboard },
  { name: "Incidents", href: "/app/incidents", icon: AlertTriangle },
  { name: "Tasks", href: "/app/tasks", icon: ClipboardList },
  { name: "Live Intake", href: "/app/intake", icon: Radio },
  { name: "Technician", href: "/app/technician", icon: HardHat },
  { name: "Graph", href: "/app/graph", icon: Network },
  { name: "Analytics", href: "/app/analytics", icon: BarChart3 },
]

export function Sidebar() {
  const pathname = usePathname()

  return (
    <div className="hidden md:flex md:w-64 md:flex-col md:fixed md:inset-y-0 bg-canvas border-r border-border">
      <div className="flex flex-col flex-grow pt-5 pb-4 overflow-y-auto">
        <div className="flex items-center flex-shrink-0 px-6 mb-8">
          <div className="flex items-center gap-2">
            <div className="bg-brand-green text-surface p-1 rounded">
              <Leaf size={20} />
            </div>
            <span className="text-h3 font-semibold text-content-primary">OpsPilot</span>
          </div>
        </div>
        <nav className="flex-1 px-4 space-y-1">
          {navigation.map((item) => {
            const isActive = pathname === item.href || pathname.startsWith(item.href + '/') && item.href !== '/app'
            return (
              <Link
                key={item.name}
                href={item.href}
                className={cn(
                  isActive
                    ? "bg-brand-green-soft text-brand-green-dark font-medium relative"
                    : "text-content-secondary hover:bg-soft-surface hover:text-content-primary",
                  "group flex items-center px-3 py-2 text-small rounded-control transition-colors"
                )}
              >
                {isActive && (
                  <div className="absolute left-0 top-1/2 -translate-y-1/2 w-1 h-5 bg-brand-green rounded-r" />
                )}
                <item.icon
                  className={cn(
                    isActive ? "text-brand-green-dark" : "text-content-muted group-hover:text-content-secondary",
                    "mr-3 flex-shrink-0 h-5 w-5"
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
