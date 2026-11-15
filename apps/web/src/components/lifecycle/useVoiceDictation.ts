"use client"

import { useCallback, useEffect, useRef, useState } from "react"
import { LifecycleApi } from "@/domain/api/client"

type Mode = "idle" | "listening" | "recording" | "transcribing"

/* eslint-disable @typescript-eslint/no-explicit-any */
function getRecognitionCtor(): any {
  if (typeof window === "undefined") return null
  const w = window as any
  return w.SpeechRecognition || w.webkitSpeechRecognition || null
}

/**
 * Voice-to-text for the reporter.
 * 1. Live dictation with the browser Speech API (Chrome / Edge / Safari).
 * 2. If that is unavailable or fails, record audio and transcribe it on the
 *    backend (needs GEMINI_API_KEY there).
 */
export function useVoiceDictation(lang: string, onFinalText: (text: string) => void) {
  const [mode, setMode] = useState<Mode>("idle")
  const [interim, setInterim] = useState("")
  const [error, setError] = useState<string | null>(null)
  const [liveSupported] = useState(() => !!getRecognitionCtor())
  const recRef = useRef<any>(null)
  const mediaRef = useRef<MediaRecorder | null>(null)
  const chunksRef = useRef<Blob[]>([])
  const onTextRef = useRef(onFinalText)
  useEffect(() => {
    onTextRef.current = onFinalText
  }, [onFinalText])

  const startRecording = useCallback(async () => {
    setError(null)
    try {
      const stream = await navigator.mediaDevices.getUserMedia({ audio: true })
      const mime = MediaRecorder.isTypeSupported("audio/webm") ? "audio/webm" : ""
      const rec = new MediaRecorder(stream, mime ? { mimeType: mime } : undefined)
      chunksRef.current = []
      rec.ondataavailable = (e) => e.data.size > 0 && chunksRef.current.push(e.data)
      rec.onstop = async () => {
        stream.getTracks().forEach((t) => t.stop())
        const blob = new Blob(chunksRef.current, { type: rec.mimeType || "audio/webm" })
        setMode("transcribing")
        try {
          const b64: string = await new Promise((resolve, reject) => {
            const r = new FileReader()
            r.onload = () => resolve(String(r.result))
            r.onerror = () => reject(r.error)
            r.readAsDataURL(blob)
          })
          const res = await LifecycleApi.transcribe(b64, blob.type)
          const text = (res.transcript || "").trim()
          if (text) onTextRef.current(text)
          else setError("No speech was recognised in the recording.")
        } catch (e) {
          setError((e as Error)?.message || "Could not transcribe the recording.")
        } finally {
          setMode("idle")
        }
      }
      mediaRef.current = rec
      rec.start()
      setMode("recording")
    } catch (e) {
      setError((e as Error)?.name === "NotAllowedError" ? "Microphone permission was denied." : (e as Error)?.message || "Microphone unavailable.")
      setMode("idle")
    }
  }, [])

  const start = useCallback(() => {
    setError(null)
    setInterim("")
    const Ctor = getRecognitionCtor()
    if (!Ctor) {
      void startRecording()
      return
    }
    const rec = new Ctor()
    rec.lang = lang
    rec.continuous = true
    rec.interimResults = true
    rec.onresult = (event: any) => {
      let finalText = ""
      let interimText = ""
      for (let i = event.resultIndex; i < event.results.length; i++) {
        const r = event.results[i]
        if (r.isFinal) finalText += r[0].transcript
        else interimText += r[0].transcript
      }
      if (finalText.trim()) onTextRef.current(finalText.trim())
      setInterim(interimText)
    }
    rec.onerror = (event: any) => {
      recRef.current = null
      setInterim("")
      if (event.error === "not-allowed" || event.error === "service-not-allowed") {
        setError("Microphone permission was denied.")
        setMode("idle")
      } else if (event.error === "no-speech" || event.error === "aborted") {
        setMode("idle")
      } else {
        // e.g. "network": the browser's speech service is unreachable, so record instead.
        setError("Live dictation unavailable here; recording for server transcription instead. Tap stop when done.")
        void startRecording()
      }
    }
    rec.onend = () => {
      if (recRef.current === rec) {
        recRef.current = null
        setInterim("")
        setMode((m) => (m === "listening" ? "idle" : m))
      }
    }
    recRef.current = rec
    rec.start()
    setMode("listening")
  }, [lang, startRecording])

  const stop = useCallback(() => {
    if (recRef.current) {
      const r = recRef.current
      recRef.current = null
      r.stop()
      setMode("idle")
      setInterim("")
    }
    if (mediaRef.current && mediaRef.current.state === "recording") {
      mediaRef.current.stop()
      mediaRef.current = null
    }
  }, [])

  useEffect(() => () => stop(), [stop])

  return { mode, interim, error, liveSupported, start, stop }
}
