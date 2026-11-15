"use client"

import { useCallback, useEffect, useState } from "react"
import { Server, Loader2, Check, X } from "lucide-react"
import { getApiBaseUrl, setApiBaseUrl } from "@/domain/api/client"

type Status = "checking" | "ok" | "down"

async function ping(url: string): Promise<boolean> {
  try {
    const res = await fetch(`${url.replace(/\/+$/, "")}/health`, { signal: AbortSignal.timeout(5000) })
    return res.ok
  } catch {
    return false
  }
}

/**
 * Lets the hosted (Vercel) app point at whichever backend is running:
 * this laptop (localhost) or a public tunnel link to it.
 */
export function BackendConnection() {
  const [url, setUrl] = useState("")
  const [draft, setDraft] = useState("")
  const [status, setStatus] = useState<Status>("checking")
  const [open, setOpen] = useState(false)
  const [msg, setMsg] = useState<string | null>(null)

  const check = useCallback(async (u: string) => {
    setStatus("checking")
    setStatus((await ping(u)) ? "ok" : "down")
  }, [])

  useEffect(() => {
    const u = getApiBaseUrl()
    // eslint-disable-next-line react-hooks/set-state-in-effect -- read browser-only setting after mount
    setUrl(u)
    setDraft(u)
    void check(u)
  }, [check])

  const save = async (value: string | null) => {
    setMsg(null)
    const candidate = value ?? "http://localhost:8000"
    if (!/^https?:\/\//.test(candidate.trim())) {
      setMsg("Enter a full address starting with https:// or http://")
      return
    }
    setStatus("checking")
    const ok = await ping(candidate)
    if (!ok) {
      setStatus("down")
      setMsg("Could not reach a backend at that address. Is it running?")
      return
    }
    setApiBaseUrl(value)
    const u = getApiBaseUrl()
    setUrl(u)
    setDraft(u)
    setStatus("ok")
    setMsg("Connected. Sign in to continue.")
  }

  return (
    <div className="fixed bottom-4 right-4 z-50 max-w-[calc(100vw-2rem)]">
      {!open ? (
        <button
          onClick={() => setOpen(true)}
          className="flex items-center gap-2 rounded-full border border-white/15 bg-black/70 px-3 py-1.5 text-[11px] font-mono text-white/80 backdrop-blur hover:bg-black/80"
          aria-label="Backend connection settings"
        >
          <span className={`h-2 w-2 rounded-full ${status === "ok" ? "bg-emerald-400" : status === "down" ? "bg-red-400" : "bg-amber-300 animate-pulse"}`} />
          Backend {status === "ok" ? "connected" : status === "down" ? "offline" : "checking…"}
        </button>
      ) : (
        <div className="w-[340px] max-w-full rounded-xl border border-white/15 bg-[#0b0f0e]/95 p-4 text-white shadow-xl backdrop-blur space-y-3">
          <div className="flex items-center justify-between">
            <p className="flex items-center gap-2 text-sm font-medium"><Server className="h-4 w-4" /> Backend connection</p>
            <button onClick={() => setOpen(false)} className="text-white/60 hover:text-white" aria-label="Close"><X className="h-4 w-4" /></button>
          </div>
          <p className="text-[11px] text-white/60">
            Current: <span className="font-mono text-white/90 break-all">{url}</span>{" "}
            {status === "ok" ? <Check className="inline h-3.5 w-3.5 text-emerald-400" /> : status === "down" ? <X className="inline h-3.5 w-3.5 text-red-400" /> : <Loader2 className="inline h-3.5 w-3.5 animate-spin" />}
          </p>
          <input
            value={draft}
            onChange={(e) => setDraft(e.target.value)}
            placeholder="https://your-tunnel.trycloudflare.com"
            className="w-full rounded-lg border border-white/15 bg-black/40 px-3 py-2 text-xs font-mono text-white placeholder:text-white/30 focus:outline-none focus:border-emerald-400"
            aria-label="Backend address"
          />
          <div className="flex flex-wrap gap-2">
            <button onClick={() => save(draft)} className="rounded-lg bg-emerald-500 px-3 py-1.5 text-xs font-medium text-black hover:bg-emerald-400">Save & test</button>
            <button onClick={() => save(null)} className="rounded-lg border border-white/15 px-3 py-1.5 text-xs text-white/80 hover:bg-white/10">This laptop (localhost)</button>
          </div>
          {msg && <p className={`text-[11px] ${status === "ok" ? "text-emerald-300" : "text-red-300"}`}>{msg}</p>}
          <p className="text-[10px] text-white/40">Tip: run <span className="font-mono">scripts/dev/share-backend.sh</span> on the laptop to get a public link for phones.</p>
        </div>
      )}
    </div>
  )
}
