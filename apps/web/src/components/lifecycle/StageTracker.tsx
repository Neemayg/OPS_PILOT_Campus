"use client"

import { Check } from "lucide-react"
import type { LifecycleIncident, LifecycleStage } from "@/domain/api/client"

const STEPS: { key: LifecycleStage[]; label: string }[] = [
  { key: ["RECEIVED"], label: "Reported" },
  { key: ["TRIAGED", "ESCALATED"], label: "Triaged" },
  { key: ["DISPATCHED"], label: "Assigned" },
  { key: ["ACCEPTED"], label: "Accepted" },
  { key: ["IN_PROGRESS"], label: "Working" },
  { key: ["AWAITING_VERIFICATION"], label: "Verifying" },
  { key: ["RESOLVED"], label: "Resolved" },
]

export function stageIndex(stage: LifecycleStage): number {
  return Math.max(0, STEPS.findIndex((s) => s.key.includes(stage)))
}

export function StageTracker({ stage }: { stage: LifecycleStage }) {
  const current = stageIndex(stage)
  return (
    <ol className="flex items-center w-full gap-1" aria-label="Progress">
      {STEPS.map((s, i) => {
        const done = i < current || stage === "RESOLVED"
        const active = i === current && stage !== "RESOLVED"
        return (
          <li key={s.label} className="flex-1 min-w-0">
            <div
              className={`h-1.5 rounded-full ${done ? "bg-[var(--color-brand-green)]" : active ? "bg-amber-400" : "bg-[var(--color-border)]"}`}
            />
            <div className={`mt-1.5 flex items-center gap-1 text-[10px] font-mono truncate ${done ? "text-[var(--color-brand-green-dark)]" : active ? "text-amber-700 font-bold" : "text-[var(--color-content-muted)]"}`}>
              {done && <Check className="h-3 w-3 shrink-0" />}
              <span className="truncate">{s.label}</span>
            </div>
          </li>
        )
      })}
    </ol>
  )
}

export function formatEta(inc: LifecycleIncident): string | null {
  const eta = inc.field?.eta_at
  if (!eta) return null
  const d = new Date(eta)
  const mins = Math.round((d.getTime() - Date.now()) / 60000)
  const clock = d.toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" })
  if (inc.stage === "ACCEPTED") {
    return mins > 0 ? `Arriving by ${clock} (~${mins} min)` : `Expected at ${clock}`
  }
  return `ETA was ${clock}`
}

export function priorityTone(p?: string | null): string {
  switch ((p || "").toUpperCase()) {
    case "CRITICAL": return "bg-red-100 text-red-800 border-red-300"
    case "HIGH": return "bg-amber-100 text-amber-900 border-amber-300"
    case "NORMAL": return "bg-blue-50 text-blue-800 border-blue-200"
    default: return "bg-[var(--color-soft-surface)] text-[var(--color-content-secondary)] border-[var(--color-border)]"
  }
}
