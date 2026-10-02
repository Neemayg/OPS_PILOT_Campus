"use client"

import { useEffect, useState } from "react"
import { Card, CardContent } from "@/components/ui/card"
import { Button } from "@/components/ui/button"
import { Badge } from "@/components/ui/badge"
import { ShieldCheck, ShieldAlert, Cpu, Mail, MessageSquare, PhoneCall, HardDrive, RefreshCw, CheckCircle2, AlertTriangle } from "lucide-react"
import { RoleGuard } from "@/components/layout/RoleGuard"

interface IntegrationItem {
  category: string
  name: string
  provider: string
  status: string
  is_configured: boolean
  last_activity?: string
  details: string
}

interface OverviewData {
  identity: IntegrationItem
  email: IntegrationItem
  whatsapp: IntegrationItem
  sms: IntegrationItem
  equipment: IntegrationItem
  storage: IntegrationItem
}

export default function AdminIntegrationsPage() {
  return (
    <RoleGuard allowedRoles={["ADMIN"]}>
      <AdminIntegrationsContent />
    </RoleGuard>
  )
}

function AdminIntegrationsContent() {
  const [data, setData] = useState<OverviewData | null>(null)
  const [loading, setLoading] = useState(true)

  useEffect(() => {
    async function loadIntegrations() {
      try {
        const token = localStorage.getItem("opspilot_session_token") || "sess-admin-demo"
        const res = await fetch("/api/v1/admin/integrations", {
          headers: {
            Authorization: `Bearer ${token}`,
          },
        })
        if (res.ok) {
          const json = await res.json()
          setData(json)
        }
      } catch (e) {
        console.error("Failed to load integrations status", e)
      } finally {
        setLoading(false)
      }
    }
    loadIntegrations()
  }, [])

  const getStatusBadge = (status: string, configured: boolean) => {
    if (status === "CONNECTED" || status === "READ_ONLY") {
      return <Badge className="bg-emerald-600/20 text-emerald-400 border border-emerald-500/30 flex items-center gap-1"><CheckCircle2 className="h-3 w-3" /> {status}</Badge>
    }
    if (status === "LOCAL") {
      return <Badge className="bg-sky-600/20 text-sky-400 border border-sky-500/30">LOCAL / DEV</Badge>
    }
    return <Badge className="bg-amber-600/20 text-amber-400 border border-amber-500/30 flex items-center gap-1"><AlertTriangle className="h-3 w-3" /> NOT CONFIGURED</Badge>
  }

  const items = data ? [data.identity, data.email, data.whatsapp, data.sms, data.equipment, data.storage] : []

  return (
    <div className="min-h-screen bg-slate-950 text-slate-100 p-6">
      <div className="max-w-7xl mx-auto space-y-6">
        {/* Header */}
        <div className="flex flex-col md:flex-row md:items-center justify-between gap-4 border-b border-slate-800 pb-5">
          <div>
            <div className="flex items-center gap-2 mb-1">
              <Badge className="bg-red-600 text-white font-mono text-[10px]">ADMIN GOVERNANCE</Badge>
              <span className="text-xs text-slate-400 font-mono">Integration Boundaries & Provider Status</span>
            </div>
            <h1 className="text-2xl font-bold text-white">Integration Control Center</h1>
            <p className="text-slate-400 text-sm">Honest status reporting for SSO, Email, WhatsApp, SMS, Hardware BMS, and Evidence Object Storage.</p>
          </div>
          <Button variant="outline" className="border-slate-800 text-slate-300 hover:bg-slate-800 text-xs">
            <RefreshCw className="h-3.5 w-3.5 mr-1.5" /> Refresh Status
          </Button>
        </div>

        {/* Grid */}
        {loading ? (
          <div className="p-8 text-center text-slate-500 font-mono">Loading integration boundary statuses...</div>
        ) : (
          <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4">
            {items.map((item, idx) => (
              <Card key={idx} className="bg-slate-900/60 border-slate-800">
                <CardContent className="p-5 space-y-3">
                  <div className="flex items-center justify-between">
                    <span className="text-[10px] font-mono text-slate-400 uppercase tracking-wider">{item.category}</span>
                    {getStatusBadge(item.status, item.is_configured)}
                  </div>
                  <div>
                    <h3 className="text-base font-semibold text-white">{item.name}</h3>
                    <p className="text-xs text-slate-400 font-mono mt-0.5">Provider: {item.provider}</p>
                  </div>
                  <div className="bg-slate-950/70 rounded p-3 text-xs text-slate-300 font-mono border border-slate-800/80">
                    {item.details}
                  </div>
                </CardContent>
              </Card>
            ))}
          </div>
        )}
      </div>
    </div>
  )
}
