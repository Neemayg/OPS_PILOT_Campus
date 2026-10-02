"use client"
import { useEffect, useRef, useState } from "react"
import { Search, Bell, LogOut, Shield, Check, CheckCheck, User } from "lucide-react"
import { NotificationApi, NotificationItem } from "@/domain/api/client"
import { useRouter } from "next/navigation"

export function Topbar() {
  const router = useRouter()
  const searchInputRef = useRef<HTMLInputElement>(null)
  
  const [backendLive, setBackendLive] = useState<boolean | null>(null)
  const [notifications, setNotifications] = useState<NotificationItem[]>([])
  const [showNotifMenu, setShowNotifMenu] = useState(false)
  const [userName, setUserName] = useState("Authenticated User")
  const [userRole, setUserRole] = useState("REPORTER")

  useEffect(() => {
    // 1. Check health
    fetch(`${process.env.NEXT_PUBLIC_API_URL || "http://localhost:8000"}/health`, { method: "GET" })
      .then(res => setBackendLive(res.ok))
      .catch(() => setBackendLive(false))

    // 2. Load user profile from localStorage or auth/me
    try {
      const storedUser = localStorage.getItem("opspilot_user")
      if (storedUser) {
        const p = JSON.parse(storedUser)
        if (p.name) setUserName(p.name)
        if (p.role) setUserRole(p.role)
      }
    } catch {}

    // 3. Load notifications
    loadNotifications()
  }, [])

  const loadNotifications = async () => {
    try {
      const list = await NotificationApi.listNotifications()
      setNotifications(list || [])
    } catch (e) {
      console.error("Failed to load notifications", e)
    }
  }

  const unreadCount = notifications.filter(n => !n.is_read).length

  const handleMarkAllRead = async () => {
    try {
      await NotificationApi.markAllRead()
      setNotifications(prev => prev.map(n => ({ ...n, is_read: true })))
    } catch (e) {
      console.error("Failed to mark all read", e)
    }
  }

  const handleSignOut = async () => {
    try {
      const token = localStorage.getItem("opspilot_session_token")
      if (token) {
        await fetch(`${process.env.NEXT_PUBLIC_API_URL || "http://localhost:8000"}/api/v1/auth/logout`, {
          method: "POST",
          headers: { Authorization: `Bearer ${token}` }
        }).catch(() => {})
      }
    } finally {
      localStorage.removeItem("opspilot_session_token")
      localStorage.removeItem("opspilot_user")
      router.push("/login")
    }
  }

  return (
    <header className="h-16 flex items-center justify-between border-b border-slate-800 bg-slate-950 px-4 sm:px-6 lg:px-8">
      <div className="flex items-center gap-3">
        <div className="text-xs font-mono text-slate-300 flex items-center gap-2">
          <Shield className="h-4 w-4 text-emerald-400" />
          St. Jude Academic Campus
        </div>

        {backendLive === true && (
          <span className="inline-flex items-center gap-1.5 px-2.5 py-0.5 rounded-full text-[10px] font-mono font-medium bg-emerald-950 text-emerald-400 border border-emerald-800" title="Connected to Axum backend">
            <span className="h-1.5 w-1.5 rounded-full bg-emerald-400 animate-pulse"></span>
            LIVE BACKEND
          </span>
        )}
      </div>
      
      <div className="flex flex-1 justify-end items-center gap-4">
        {/* Search */}
        <div className="w-full max-w-xs relative hidden sm:block">
          <div className="pointer-events-none absolute inset-y-0 left-0 flex items-center pl-3">
            <Search className="h-3.5 w-3.5 text-slate-500" />
          </div>
          <input
            ref={searchInputRef}
            className="block w-full rounded bg-slate-900 py-1.5 pl-9 pr-3 text-xs text-slate-200 placeholder:text-slate-500 border border-slate-800 focus:border-emerald-500 focus:outline-none"
            placeholder="Search incidents, assets, tasks..."
            type="search"
          />
        </div>

        {/* Notifications Dropdown */}
        <div className="relative">
          <button 
            type="button" 
            onClick={() => setShowNotifMenu(!showNotifMenu)}
            className="p-1.5 text-slate-400 hover:text-white rounded hover:bg-slate-900 relative"
          >
            <Bell className="h-4 w-4" />
            {unreadCount > 0 && (
              <span className="absolute -top-1 -right-1 h-4 w-4 rounded-full bg-red-600 text-white font-mono text-[9px] flex items-center justify-center font-bold">
                {unreadCount}
              </span>
            )}
          </button>

          {showNotifMenu && (
            <div className="absolute right-0 mt-2 w-80 rounded-md bg-slate-900 border border-slate-800 shadow-xl z-50 p-3 space-y-2">
              <div className="flex items-center justify-between border-b border-slate-800 pb-2">
                <span className="text-xs font-bold text-white font-mono">Notifications ({unreadCount} unread)</span>
                {unreadCount > 0 && (
                  <button onClick={handleMarkAllRead} className="text-[10px] text-emerald-400 hover:underline flex items-center gap-1">
                    <CheckCheck className="h-3 w-3" /> Mark all read
                  </button>
                )}
              </div>
              <div className="max-h-64 overflow-y-auto space-y-2">
                {notifications.length === 0 ? (
                  <p className="text-xs text-slate-500 py-4 text-center">No notifications</p>
                ) : (
                  notifications.map(n => (
                    <div key={n.id} className={`p-2.5 rounded text-xs space-y-1 ${n.is_read ? 'bg-slate-950/40 text-slate-400' : 'bg-slate-800/80 text-white border-l-2 border-emerald-400'}`}>
                      <div className="font-semibold">{n.title}</div>
                      <div className="text-[11px] text-slate-300">{n.message}</div>
                      <div className="text-[9px] font-mono text-slate-500">{new Date(n.created_at).toLocaleTimeString()}</div>
                    </div>
                  ))
                )}
              </div>
            </div>
          )}
        </div>

        {/* User Identity & Sign Out */}
        <div className="flex items-center gap-3 border-l border-slate-800 pl-4">
          <div className="text-right hidden sm:block">
            <div className="text-xs font-semibold text-white">{userName}</div>
            <div className="text-[10px] font-mono text-emerald-400 font-bold">{userRole}</div>
          </div>

          <button
            onClick={handleSignOut}
            title="Sign Out"
            className="p-1.5 text-slate-400 hover:text-red-400 rounded hover:bg-slate-900 transition-colors"
          >
            <LogOut className="h-4 w-4" />
          </button>
        </div>
      </div>
    </header>
  )
}
