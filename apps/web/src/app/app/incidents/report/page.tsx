"use client"

import { useState, useRef, useEffect } from "react"
import { useRouter } from "next/navigation"
import Link from "next/link"
import { ChevronRight, Mic, Camera, AlertTriangle, Loader2, X, Image as ImageIcon, CheckCircle } from "lucide-react"

import { Button } from "@/components/ui/button"
import { Card } from "@/components/ui/card"
import { Textarea } from "@/components/ui/textarea"
import { Input } from "@/components/ui/input"
import { IncidentApi, isApiError } from "@/domain/api/client"

export default function ReportIncidentPage() {
  const router = useRouter()

  const [description, setDescription]   = useState("")
  const [reporter, setReporter]         = useState("Aisha Khan")
  const [isSubmitting, setIsSubmitting] = useState(false)
  const [error, setError]               = useState<string | null>(null)

  // Voice recording state
  const [isListening, setIsListening]   = useState(false)
  const [voiceNotice, setVoiceNotice]   = useState<string | null>(null)
  const recognitionRef                  = useRef<any>(null)

  // Photo attachment state
  const [photoFile, setPhotoFile]       = useState<File | null>(null)
  const [photoPreview, setPhotoPreview] = useState<string | null>(null)
  const fileInputRef                    = useRef<HTMLInputElement>(null)
  const baseTextRef                     = useRef<string>("")

  // Initialize SpeechRecognition if available
  useEffect(() => {
    if (typeof window !== "undefined") {
      const SpeechRecognition = (window as any).SpeechRecognition || (window as any).webkitSpeechRecognition
      if (SpeechRecognition) {
        const recognition = new SpeechRecognition()
        recognition.continuous = true
        recognition.interimResults = true
        recognition.lang = "en-US"

        recognition.onresult = (event: any) => {
          let finalTranscript = ""
          let interimTranscript = ""
          for (let i = 0; i < event.results.length; i++) {
            const res = event.results[i]
            if (res.isFinal) {
              finalTranscript += res[0].transcript + " "
            } else {
              interimTranscript += res[0].transcript
            }
          }
          const base = baseTextRef.current ? baseTextRef.current + " " : ""
          const fullText = base + finalTranscript + interimTranscript
          setDescription(fullText.trim())
        }

        recognition.onerror = () => {
          setIsListening(false)
          setVoiceNotice("Voice input interrupted or permission denied.")
        }

        recognition.onend = () => {
          setIsListening(false)
        }

        recognitionRef.current = recognition
      }
    }
  }, [])

  const toggleVoiceInput = () => {
    setVoiceNotice(null)
    if (!recognitionRef.current) {
      setVoiceNotice("Browser Speech Recognition is not supported. Please type or use your device dictation.")
      return
    }

    if (isListening) {
      recognitionRef.current.stop()
      setIsListening(false)
    } else {
      try {
        baseTextRef.current = description.trim()
        recognitionRef.current.start()
        setIsListening(true)
      } catch {
        setIsListening(false)
      }
    }
  }

  const handlePhotoSelect = (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0]
    if (file) {
      setPhotoFile(file)
      const reader = new FileReader()
      reader.onloadend = () => {
        setPhotoPreview(reader.result as string)
      }
      reader.readAsDataURL(file)
    }
  }

  const removePhoto = () => {
    setPhotoFile(null)
    setPhotoPreview(null)
    if (fileInputRef.current) fileInputRef.current.value = ""
  }

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault()
    setIsSubmitting(true)
    setError(null)

    try {
      // Build natural language signal with photo note if attached
      let finalSignal = description.trim()
      if (photoFile) {
        finalSignal += ` [Attached Photo: ${photoFile.name}]`
      }

      // POST to Rust backend — snake_case body
      const incident = await IncidentApi.create(finalSignal, reporter)
      
      // Navigate to understanding page for the new incident
      router.push(`/app/incidents/${incident.id}`)
    } catch (err) {
      if (isApiError(err)) {
        setError(
          err.status === 503
            ? "The backend is temporarily unavailable. Please try again."
            : err.status === 422
              ? "Invalid input. Please check the incident description."
              : `Backend error (${err.status}): ${err.message}`
        )
      } else {
        setError("Could not reach the OpsPilot backend. Is it running on port 8000?")
      }
      setIsSubmitting(false)
    }
  }

  return (
    <div className="max-w-3xl mx-auto space-y-8">
      {/* Breadcrumb */}
      <nav className="flex items-center text-small text-content-secondary gap-2 mb-4">
        <Link href="/app/incidents" className="hover:text-content-primary transition-colors">Incidents</Link>
        <ChevronRight className="h-4 w-4" />
        <span className="text-content-primary font-medium">Report incident</span>
      </nav>

      {/* Header */}
      <div>
        <h1 className="text-h1 font-semibold text-content-primary">Report an incident</h1>
        <p className="text-body text-content-secondary mt-1">
          Turn a frontline signal into a verified operational record.
        </p>
      </div>

      {/* Error Banner */}
      {error && (
        <div className="flex items-start gap-3 p-4 rounded-lg border border-red-200 bg-red-50">
          <AlertTriangle className="h-5 w-5 text-red-500 shrink-0 mt-0.5" />
          <div>
            <p className="text-small font-medium text-red-800">Submission failed</p>
            <p className="text-small text-red-600 mt-1">{error}</p>
          </div>
        </div>
      )}

      {/* Main Form */}
      <form onSubmit={handleSubmit}>
        <Card className="border-border shadow-sm p-6 space-y-8">

          <div className="space-y-4">
            <div>
              <h2 className="text-h3 font-semibold">Describe the issue...</h2>
              <p className="text-small text-content-secondary">
                Share what happened and where. Gemini will extract the structured signal.
              </p>
            </div>

            <div className="space-y-3">
              <Textarea
                placeholder="Describe the incident (e.g. AC Unit 204 leaking water heavily)..."
                value={description}
                onChange={(e) => setDescription(e.target.value)}
                className="bg-surface border-border min-h-[140px] text-body"
                required
                disabled={isSubmitting}
              />

              {/* Input controls: Voice & Photo */}
              <div className="flex flex-wrap items-center gap-2">
                <Button
                  type="button"
                  variant={isListening ? "destructive" : "outline"}
                  size="sm"
                  onClick={toggleVoiceInput}
                  disabled={isSubmitting}
                  className="bg-canvas border-border text-content-primary shadow-sm h-8"
                >
                  <Mic className={`h-4 w-4 mr-2 ${isListening ? "animate-pulse text-red-500" : "text-content-secondary"}`} />
                  {isListening ? "Listening… Click to stop" : "Use Voice"}
                </Button>

                <input
                  type="file"
                  ref={fileInputRef}
                  accept="image/*"
                  onChange={handlePhotoSelect}
                  className="hidden"
                />

                <Button
                  type="button"
                  variant="outline"
                  size="sm"
                  onClick={() => fileInputRef.current?.click()}
                  disabled={isSubmitting}
                  className="bg-canvas border-border text-content-primary shadow-sm h-8"
                >
                  <Camera className="h-4 w-4 mr-2 text-content-secondary" />
                  {photoFile ? "Change Photo" : "Add Photo"}
                </Button>
              </div>

              {voiceNotice && (
                <p className="text-caption text-yellow-700 bg-yellow-50 p-2 rounded border border-yellow-200">
                  {voiceNotice}
                </p>
              )}
            </div>

            {/* Photo Attachment Preview Card */}
            {photoPreview ? (
              <div className="bg-canvas border border-border rounded-control p-4 flex items-center justify-between gap-4">
                <div className="flex items-center gap-3 min-w-0">
                  <img src={photoPreview} alt="Attached preview" className="w-12 h-12 rounded object-cover border border-border shrink-0" />
                  <div className="min-w-0">
                    <p className="text-small font-medium text-content-primary truncate">{photoFile?.name}</p>
                    <p className="text-caption text-content-secondary">
                      {photoFile?.size ? `${(photoFile.size / 1024).toFixed(1)} KB` : "Photo attached"}
                    </p>
                  </div>
                </div>
                <Button type="button" variant="ghost" size="sm" onClick={removePhoto} title="Remove attachment">
                  <X className="h-4 w-4 text-content-muted hover:text-error" />
                </Button>
              </div>
            ) : (
              <div className="bg-canvas border border-border rounded-control p-4 text-small text-content-secondary flex items-center gap-2">
                <ImageIcon className="h-4 w-4 text-content-muted" />
                No photo attachment added.
              </div>
            )}
          </div>

          <div className="space-y-2">
            <label htmlFor="reporter" className="text-small font-medium text-content-primary block">
              Reporter Persona
            </label>
            <Input
              id="reporter"
              value={reporter}
              onChange={(e) => setReporter(e.target.value)}
              className="max-w-md"
              disabled={isSubmitting}
              required
            />
          </div>

          <div className="pt-4 border-t border-border flex items-center justify-between">
            <Button type="button" variant="ghost" onClick={() => router.back()} disabled={isSubmitting}>
              Cancel
            </Button>
            <Button type="submit" disabled={isSubmitting || !description.trim()}>
              {isSubmitting ? (
                <>
                  <Loader2 className="h-4 w-4 mr-2 animate-spin" />
                  Reporting…
                </>
              ) : (
                "Report Incident"
              )}
            </Button>
          </div>
        </Card>
      </form>

      {/* What happens next */}
      <div className="pt-4">
        <h3 className="text-small font-semibold mb-6">What happens next</h3>
        <div className="flex flex-col md:flex-row gap-6 md:gap-4 md:items-start text-small text-content-secondary">
          <div className="flex-1 flex gap-3">
            <div className="w-6 h-6 rounded-full bg-brand-green-soft text-brand-green-dark flex items-center justify-center font-medium text-caption shrink-0">1</div>
            <div>Gemini understands your signal</div>
          </div>
          <div className="flex-1 flex gap-3">
            <div className="w-6 h-6 rounded-full bg-brand-green-soft text-brand-green-dark flex items-center justify-center font-medium text-caption shrink-0">2</div>
            <div>OpsPilot assembles operational context</div>
          </div>
          <div className="flex-1 flex gap-3">
            <div className="w-6 h-6 rounded-full bg-brand-green-soft text-brand-green-dark flex items-center justify-center font-medium text-caption shrink-0">3</div>
            <div>Laya generates a decision, policy gates it</div>
          </div>
          <div className="flex-1 flex gap-3">
            <div className="w-6 h-6 rounded-full bg-brand-green-soft text-brand-green-dark flex items-center justify-center font-medium text-caption shrink-0">4</div>
            <div>A supervisor reviews and assigns</div>
          </div>
        </div>
      </div>
    </div>
  )
}
