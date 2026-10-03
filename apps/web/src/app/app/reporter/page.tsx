"use client";

import { useEffect, useState } from "react";
import Link from "next/link";
import { motion } from "framer-motion";
import { Card, CardContent } from "@/components/ui/card";
import { Button } from "@/components/ui/button";
import { Badge } from "@/components/ui/badge";
import { 
  PlusCircle, 
  Clock, 
  CheckCircle2, 
  AlertCircle, 
  FileText, 
  Bell,
  RefreshCw,
  ArrowRight
} from "lucide-react";
import { IncidentApi, BackendIncident, NotificationsApi, NotificationItem, AuthApi } from "@/domain/api/client";

export default function ReporterDashboard() {
  const [incidents, setIncidents] = useState<BackendIncident[]>([]);
  const [notifications, setNotifications] = useState<NotificationItem[]>([]);
  const [loading, setLoading] = useState(true);

  const loadData = async () => {
    setLoading(true);
    try {
      const [user, incRes, notifRes] = await Promise.all([
        AuthApi.getCurrentUser().catch(() => null),
        IncidentApi.listIncidents(),
        NotificationsApi.list().catch(() => [])
      ]);
      const userId = user?.id || "reporter-teacher";
      const myIncidents = (incRes || []).filter(i => 
        !i.reporter_id || i.reporter_id === userId || i.reporter_id === "reporter-teacher" || i.reporter_id.includes(userId)
      );
      setIncidents(myIncidents);
      setNotifications(notifRes || []);
    } catch (e) {
      console.error("Failed to load reporter data", e);
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    loadData();
  }, []);

  const openIncidents = incidents.filter(i => i.status === "reported" || i.status === "OPEN" || i.status === "NEW");
  const inProgressIncidents = incidents.filter(i => i.status === "in_progress" || i.status === "IN_PROGRESS");
  const resolvedIncidents = incidents.filter(i => i.status === "resolved" || i.status === "RESOLVED" || i.status === "closed" || i.status === "CLOSED");

  return (
    <div className="max-w-6xl mx-auto space-y-6">
      {/* Header */}
      <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-4 border-b border-[var(--color-border)] pb-5">
        <div>
          <div className="flex items-center gap-2 mb-1">
            <span className="inline-flex items-center px-2.5 py-0.5 rounded-full text-[10px] font-mono font-medium bg-[var(--color-brand-green-soft)] text-[var(--color-brand-green-dark)] border border-[var(--color-brand-green)]/20">
              REPORTER PORTAL
            </span>
            <span className="text-xs text-[var(--color-content-secondary)] font-mono">Academic & Staff Intake</span>
          </div>
          <h1 className="text-2xl font-bold tracking-tight text-[var(--color-content-primary)]">My Issue Reports</h1>
          <p className="text-[var(--color-content-secondary)] text-sm mt-0.5">Submit problems, track real-time resolution status, and confirm fixes.</p>
        </div>
        <div className="flex items-center gap-2">
          <Button onClick={loadData} variant="outline" className="border-[var(--color-border)] text-[var(--color-content-secondary)] hover:bg-[var(--color-soft-surface)] text-xs">
            <RefreshCw className="h-3.5 w-3.5 mr-1.5" /> Refresh
          </Button>
          <Link href="/app/reporter/report">
            <Button className="bg-[var(--color-content-primary)] hover:bg-black text-white flex items-center gap-2 text-xs font-medium px-4 py-2 rounded-lg">
              <PlusCircle className="h-4 w-4" />
              Report an Issue
            </Button>
          </Link>
        </div>
      </div>

      {/* Status Metrics Cards */}
      <div className="grid grid-cols-1 sm:grid-cols-3 gap-4">
        <Card className="bg-[var(--color-surface)] border border-[var(--color-border)] p-5 rounded-xl shadow-xs">
          <CardContent className="p-0 flex items-center justify-between">
            <div>
              <p className="text-xs text-[var(--color-content-secondary)] font-mono font-medium uppercase">UNDER REVIEW</p>
              <p className="text-3xl font-bold text-blue-700 mt-1">{openIncidents.length}</p>
            </div>
            <div className="p-3 rounded-lg bg-blue-50 text-blue-600">
              <AlertCircle className="h-6 w-6" />
            </div>
          </CardContent>
        </Card>

        <Card className="bg-[var(--color-surface)] border border-[var(--color-border)] p-5 rounded-xl shadow-xs">
          <CardContent className="p-0 flex items-center justify-between">
            <div>
              <p className="text-xs text-[var(--color-content-secondary)] font-mono font-medium uppercase">TECHNICIAN WORKING</p>
              <p className="text-3xl font-bold text-amber-700 mt-1">{inProgressIncidents.length}</p>
            </div>
            <div className="p-3 rounded-lg bg-amber-50 text-amber-600">
              <Clock className="h-6 w-6" />
            </div>
          </CardContent>
        </Card>

        <Card className="bg-[var(--color-surface)] border border-[var(--color-border)] p-5 rounded-xl shadow-xs">
          <CardContent className="p-0 flex items-center justify-between">
            <div>
              <p className="text-xs text-[var(--color-content-secondary)] font-mono font-medium uppercase">RESOLVED / VERIFIED</p>
              <p className="text-3xl font-bold text-[var(--color-brand-green-dark)] mt-1">{resolvedIncidents.length}</p>
            </div>
            <div className="p-3 rounded-lg bg-[var(--color-brand-green-soft)] text-[var(--color-brand-green-dark)]">
              <CheckCircle2 className="h-6 w-6" />
            </div>
          </CardContent>
        </Card>
      </div>

      {/* Notifications Alert Banner */}
      {notifications.length > 0 && (
        <Card className="bg-[var(--color-brand-green-soft)] border border-[var(--color-brand-green)]/20 p-4 rounded-xl">
          <div className="flex items-start gap-3">
            <Bell className="h-5 w-5 text-[var(--color-brand-green-dark)] mt-0.5 shrink-0" />
            <div className="flex-1">
              <span className="text-[10px] font-mono font-bold text-[var(--color-brand-green-dark)] uppercase block">RECENT NOTIFICATION</span>
              <p className="text-sm font-semibold text-[var(--color-content-primary)] mt-0.5">{notifications[0].title}</p>
              <p className="text-xs text-[var(--color-content-secondary)] mt-0.5">{notifications[0].message}</p>
            </div>
          </div>
        </Card>
      )}

      {/* Incident List */}
      <div className="space-y-4">
        <h2 className="text-lg font-semibold text-[var(--color-content-primary)] tracking-tight">Submitted Reports</h2>
        {loading ? (
          <div className="text-[var(--color-content-secondary)] text-sm py-12 text-center font-mono">Loading submitted reports...</div>
        ) : incidents.length === 0 ? (
          <Card className="bg-[var(--color-surface)] border border-[var(--color-border)] p-12 text-center rounded-xl">
            <FileText className="h-10 w-10 text-[var(--color-content-muted)] mx-auto mb-3" />
            <p className="text-[var(--color-content-primary)] font-medium text-base">No issues reported yet</p>
            <p className="text-xs text-[var(--color-content-secondary)] mt-1 max-w-sm mx-auto">Report a facility problem, leak, or electrical fault to get started.</p>
            <Link href="/app/reporter/report" className="inline-block mt-4">
              <Button className="bg-[var(--color-content-primary)] text-white text-xs font-medium px-4 py-2 rounded-lg">
                Report First Issue
              </Button>
            </Link>
          </Card>
        ) : (
          incidents.map((inc) => (
            <motion.div key={inc.id} initial={{ opacity: 0, y: 5 }} animate={{ opacity: 1, y: 0 }}>
              <Card className="bg-[var(--color-surface)] border border-[var(--color-border)] p-5 rounded-xl shadow-xs hover:border-[var(--color-brand-green)]/30 transition-all">
                <div className="flex flex-col md:flex-row md:items-center justify-between gap-4">
                  <div className="space-y-2">
                    <div className="flex items-center gap-2">
                      <Badge className="bg-[var(--color-soft-surface)] text-[var(--color-content-primary)] border border-[var(--color-border)] font-mono text-xs">
                        {inc.id.startsWith("OP-") ? inc.id : `OPS-2026-${inc.id}`}
                      </Badge>
                      <Badge className="bg-[var(--color-brand-green-soft)] text-[var(--color-brand-green-dark)] text-[10px] font-mono border border-[var(--color-brand-green)]/20">
                        {inc.location_id || "Main Campus"}
                      </Badge>
                    </div>
                    <h3 className="font-semibold text-[var(--color-content-primary)] text-sm">{inc.raw_signal || inc.signal}</h3>
                    <p className="text-xs text-[var(--color-content-secondary)] font-mono">Reported on {new Date(inc.created_at).toLocaleString()}</p>
                  </div>

                  {/* Public Status Timeline for Reporter */}
                  <div className="flex items-center gap-2 text-xs font-mono bg-[var(--color-soft-surface)] px-4 py-2.5 rounded-lg border border-[var(--color-border)]">
                    <span className={inc.status === "reported" ? "text-[var(--color-brand-green-dark)] font-bold" : "text-[var(--color-content-muted)]"}>1. Received</span>
                    <span className="text-[var(--color-content-muted)]">→</span>
                    <span className={inc.status === "in_progress" ? "text-amber-700 font-bold" : "text-[var(--color-content-muted)]"}>2. Assigned</span>
                    <span className="text-[var(--color-content-muted)]">→</span>
                    <span className={inc.status === "resolved" || inc.status === "CLOSED" ? "text-emerald-700 font-bold" : "text-[var(--color-content-muted)]"}>3. Resolved</span>
                  </div>
                </div>
              </Card>
            </motion.div>
          ))
        )}
      </div>
    </div>
  );
}
