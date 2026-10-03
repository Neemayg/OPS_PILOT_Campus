"use client";

import React, { useRef } from "react";
import gsap from "gsap";
import { ScrollTrigger } from "gsap/ScrollTrigger";
import { useGSAP } from "@gsap/react";
import { Check, Shield, FileText, Wrench, Settings, BrainCircuit } from "lucide-react";
import Image from "next/image";

if (typeof window !== "undefined") {
  gsap.registerPlugin(ScrollTrigger);
}

const STATES = [
  {
    id: "signal",
    label: "SIGNAL",
    title: "A human reports a problem.",
    render: () => (
      <div className="bg-[var(--color-brand-green-dark)] text-white border border-white/10 rounded-2xl p-8 shadow-2xl relative overflow-hidden">
        <div className="absolute top-0 left-0 w-2 h-full bg-[var(--color-brand-green)]"></div>
        <p className="text-xl font-medium italic mb-8 text-white/90">
          “AC se paani leak ho raha hai.”
        </p>
        <div className="flex flex-wrap gap-4 text-xs font-mono text-white/50 uppercase tracking-wider">
          <span className="bg-white/10 px-2 py-1 rounded border border-white/5">Block B</span>
          <span className="bg-white/10 px-2 py-1 rounded border border-white/5">Room 204</span>
          <span className="bg-white/10 px-2 py-1 rounded border border-white/5">AC-204</span>
          <span className="bg-white/10 px-2 py-1 rounded border border-white/5">HVAC</span>
        </div>
      </div>
    )
  },
  {
    id: "understand",
    label: "UNDERSTAND",
    title: "Raw text becomes structured data.",
    techLabel: "Hugging Face Transformers + Gemini",
    render: () => (
      <div className="bg-[var(--color-brand-green-dark)] text-white rounded-2xl p-8 shadow-2xl border border-white/10">
        <div className="grid grid-cols-2 gap-4">
          <DataCard label="LOCATION" value="Block B · Room 204" />
          <DataCard label="ASSET" value="AC-204" />
          <DataCard label="ISSUE" value="Water leakage" />
          <DataCard label="CATEGORY" value="HVAC" />
        </div>
        <div className="mt-6 flex justify-between items-center text-xs text-white/50 font-mono">
          <span>LANGUAGE: Hinglish / English</span>
          <span className="text-[var(--color-brand-green)] font-bold">Confidence: 98%</span>
        </div>
      </div>
    )
  },
  {
    id: "context",
    label: "CONTEXT",
    title: "The ticket is only one piece of the operation.",
    description: "OpsPilot reconstructs the operational context around it.",
    techLabel: "OKF + Operational Context Engine",
    render: () => (
      <div className="relative border border-white/10 rounded-2xl p-8 bg-[var(--color-brand-green-dark)] text-white shadow-2xl overflow-hidden">
        <div className="flex flex-col gap-8 relative z-10">
          <div className="flex justify-center">
            <span className="bg-[var(--color-brand-green)] text-black px-4 py-1.5 rounded-full text-sm font-bold shadow-md">OP-2048</span>
          </div>
          <div className="absolute left-1/2 top-10 bottom-0 w-[2px] bg-white/10 -translate-x-1/2 -z-10"></div>
          <div className="grid grid-cols-2 gap-x-16 gap-y-8">
            <ContextNode icon={<Settings className="w-4 h-4"/>} title="Asset History" value="AC-204 (Maintained 42d ago)" align="right" />
            <ContextNode icon={<Shield className="w-4 h-4"/>} title="Policy" value="Occupied room SLA: 2 hours" align="left" />
            <ContextNode icon={<Wrench className="w-4 h-4"/>} title="Team" value="HVAC Maintenance (Available)" align="right" />
            <ContextNode icon={<FileText className="w-4 h-4"/>} title="SOP" value="Water leakage mitigation" align="left" />
          </div>
        </div>
      </div>
    )
  },
  {
    id: "decide",
    label: "DECIDE",
    title: "Context resolves into a decision.",
    techLabel: "Laya Decision Intelligence",
    render: () => (
      <div className="bg-[var(--color-brand-green-dark)] text-white border-2 border-[var(--color-brand-green)] rounded-2xl p-8 shadow-2xl relative overflow-hidden">
        <div className="absolute top-0 right-0 p-4 opacity-5 text-[var(--color-brand-green)] pointer-events-none">
          <BrainCircuit className="w-40 h-40" />
        </div>
        <h4 className="text-xs font-mono font-bold text-[var(--color-brand-green)] tracking-widest mb-8">OPSPILOT DECISION</h4>
        <div className="grid grid-cols-2 gap-8 relative z-10">
          <div><span className="text-xs text-white/50 uppercase tracking-widest">Priority</span><p className="text-2xl font-bold text-red-400 mt-1">P1</p></div>
          <div><span className="text-xs text-white/50 uppercase tracking-widest">Team</span><p className="text-lg font-bold text-white mt-1">HVAC MAINTENANCE</p></div>
          <div><span className="text-xs text-white/50 uppercase tracking-widest">Technician</span><p className="text-lg font-bold text-white mt-1">Ravi Kumar</p></div>
          <div><span className="text-xs text-white/50 uppercase tracking-widest">Approval</span><p className="text-lg font-bold text-amber-400 mt-1">REQUIRED</p></div>
        </div>
      </div>
    )
  },
  {
    id: "govern",
    label: "GOVERN",
    title: "AI can recommend. Operations decides.",
    render: () => (
      <div className="bg-[var(--color-brand-green-dark)] text-white rounded-2xl shadow-2xl overflow-hidden border border-white/10">
        <div className="bg-white/5 px-6 py-4 border-b border-white/10">
          <p className="text-xs font-mono font-bold text-white/50 tracking-widest">POLICY CHECK</p>
        </div>
        <div className="p-8">
          <p className="text-base font-medium text-white mb-6">Occupied-room water leakage requires supervisor approval.</p>
          <div className="flex items-center gap-4">
            <div className="bg-[var(--color-brand-green)]/20 text-[var(--color-brand-green)] px-4 py-2 rounded-md text-xs font-bold uppercase tracking-wider flex items-center gap-2 border border-[var(--color-brand-green)]/30">
              <Check className="w-4 h-4" /> APPROVED
            </div>
            <div className="text-xs font-mono text-white/50">PRIYA SHARMA · 09:17 AM</div>
          </div>
        </div>
      </div>
    )
  },
  {
    id: "act",
    label: "ACT",
    title: "Digital workflows become physical execution.",
    render: () => (
      <div className="flex flex-col gap-6 relative">
        <div className="absolute left-10 top-10 bottom-10 w-[2px] bg-white/20 -z-10"></div>
        <div className="bg-white text-black border border-gray-200 rounded-xl p-6 w-[90%] relative self-start shadow-xl">
          <div className="text-[10px] text-gray-500 uppercase tracking-widest font-mono mb-3">Supervisor View</div>
          <div className="flex justify-between items-start">
            <div><p className="font-bold text-base text-gray-900">TASK-812</p><p className="text-xs text-gray-600 mt-1">Assigned to: Ravi Kumar</p></div>
            <span className="text-[10px] bg-gray-200 text-gray-700 font-bold px-3 py-1 rounded shadow-inner">ASSIGNED</span>
          </div>
        </div>
        <div className="bg-[var(--color-brand-green-dark)] text-white border border-white/10 rounded-2xl p-6 w-[90%] self-end shadow-2xl">
          <div className="text-[10px] text-white/50 uppercase tracking-widest font-mono mb-4">Mobile PWA</div>
          <h4 className="font-medium text-sm mb-4 tracking-wide">MY WORK</h4>
          <div className="bg-black/20 rounded-lg border border-white/5 p-5">
            <p className="font-bold text-base text-[var(--color-brand-green)]">TASK-812</p>
            <p className="text-xs text-white/70 mt-1 mb-5">Room 204 · AC-204</p>
            <button className="w-full bg-[var(--color-brand-green)] text-black py-3 rounded text-xs font-bold tracking-wider hover:bg-green-400 transition-colors shadow-lg">START WORK</button>
          </div>
        </div>
      </div>
    )
  },
  {
    id: "evidence",
    label: "EVIDENCE",
    title: "The system doesn't stop at 'done'.",
    description: "Evidence connects digital workflows to physical outcomes.",
    render: () => (
      <div className="bg-[var(--color-brand-green-dark)] text-white border border-white/10 rounded-2xl p-8 shadow-2xl">
        <div className="flex items-center justify-between mb-8">
          <span className="text-sm font-bold text-white tracking-wider">EVIDENCE ADDED</span>
          <span className="text-xs font-mono text-white/50">10:41 AM</span>
        </div>
        <div className="flex items-center gap-6 p-5 bg-white/5 rounded-lg border border-white/10 shadow-sm">
          <div className="w-20 h-20 bg-black/20 rounded-md overflow-hidden flex-shrink-0 relative border border-white/10">
            <div className="absolute inset-0 bg-[url('/ac-drain-evidence.jpg')] bg-cover bg-center"></div>
          </div>
          <div>
            <p className="text-base font-bold text-white mb-1">Drain line cleared.jpg</p>
            <p className="text-xs font-mono text-white/50">Ravi Kumar · AC-204</p>
          </div>
        </div>
      </div>
    )
  },
  {
    id: "verify",
    label: "VERIFY & OUTCOME",
    title: "Execution becomes evidence. Evidence enables verification.",
    render: () => (
      <div className="bg-[var(--color-brand-green-dark)] text-white border border-white/10 rounded-2xl p-8 relative overflow-hidden shadow-2xl">
        <div className="absolute top-0 left-0 w-2 h-full bg-[var(--color-brand-green)]"></div>
        <div className="flex items-center gap-4 mb-8">
          <div className="w-10 h-10 rounded-full bg-[var(--color-brand-green)]/20 flex items-center justify-center border border-[var(--color-brand-green)]/30">
            <Check className="w-5 h-5 text-[var(--color-brand-green)]" />
          </div>
          <h4 className="font-bold text-xl text-white tracking-tight">RESOLUTION CONFIRMED</h4>
        </div>
        <div className="space-y-5">
          <div className="flex justify-between text-sm border-b border-white/10 pb-4">
            <span className="text-white/50 uppercase text-xs tracking-wider font-mono">Incident</span>
            <span className="font-bold text-white">OP-2048 · AC-204</span>
          </div>
          <div className="flex justify-between text-sm border-b border-white/10 pb-4">
            <span className="text-white/50 uppercase text-xs tracking-wider font-mono">Action taken</span>
            <span className="font-bold text-white">Drain line cleared</span>
          </div>
          <div className="flex justify-between text-sm">
            <span className="text-white/50 uppercase text-xs tracking-wider font-mono">Verified by</span>
            <span className="font-bold text-[var(--color-brand-green)]">Priya Sharma · 10:47 AM</span>
          </div>
        </div>
      </div>
    )
  },
  {
    id: "outcome",
    label: "OPERATIONAL MEMORY",
    title: "The context of tomorrow.",
    description: "The memory of the operation is stored in the core graph.",
    render: () => (
      <div className="p-10 bg-black text-white rounded-2xl shadow-2xl border border-[var(--color-brand-green)]/30 relative overflow-hidden">
        <div className="absolute top-1/2 right-0 w-64 h-64 bg-[var(--color-brand-green)]/20 blur-[80px] rounded-full -translate-y-1/2 pointer-events-none"></div>
        <h4 className="font-bold text-2xl mb-6 text-[var(--color-brand-green)] tracking-tight">OP-2048 RESOLVED</h4>
        <div className="font-mono text-sm space-y-3 text-white/70">
          <p><span className="text-white/40">Action:</span> Drain line cleared</p>
          <p><span className="text-white/40">Verified by:</span> Priya Sharma</p>
          <p><span className="text-white/40">Time:</span> 10:47 AM</p>
          <p><span className="text-white/40">State:</span> <span className="text-[var(--color-brand-green)]">Archived to Core</span></p>
        </div>
      </div>
    )
  }
];

export function OperationalStory() {
  const containerRef = useRef<HTMLDivElement>(null);
  const rightColumnRef = useRef<HTMLDivElement>(null);

  useGSAP(() => {
    const mm = gsap.matchMedia();

    // Desktop: Pinned scroll-driven narrative with Master Timeline
    mm.add("(min-width: 1024px)", () => {
      const prefersReducedMotion = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
      
      if (prefersReducedMotion) {
        gsap.set(".desktop-state-card", { autoAlpha: 1, y: 0 });
        return;
      }
      
      const cards = gsap.utils.toArray(".desktop-state-card") as HTMLElement[];
      
      // Initialize cards: autoAlpha handles both opacity and visibility securely for scrub timelines
      if (cards.length > 0) {
        gsap.set(cards, { autoAlpha: 0, y: 100, scale: 0.95 });
        gsap.set(cards[0], { autoAlpha: 1, y: 0, scale: 1 });
      }

      // Master Timeline
      const tl = gsap.timeline({
        scrollTrigger: {
          trigger: containerRef.current,
          start: "center center",
          end: "+=6000",
          pin: true,
          scrub: 1,
          anticipatePin: 1
        }
      });

      // Animate progress bar
      tl.to(".story-progress-bar", {
        width: "100%",
        ease: "none",
        duration: STATES.length 
      }, 0);

      // Sequence the states cinematically
      cards.forEach((card: HTMLElement, i: number) => {
        if (i === 0) return;

        // Fade out previous card securely
        tl.fromTo(cards[i - 1], 
          { autoAlpha: 1, y: 0, scale: 1 },
          { autoAlpha: 0, y: -100, scale: 0.95, duration: 1, ease: "power2.inOut" }, 
          (i - 1)
        );
        
        // Fade in current card overlapping slightly
        tl.fromTo(card, 
          { autoAlpha: 0, y: 100, scale: 0.95 },
          { autoAlpha: 1, y: 0, scale: 1, duration: 1, ease: "power2.out" }, 
          (i - 1) + 0.5
        );

        const internals = card.querySelectorAll(".story-internal > *");
        if (internals.length > 0) {
          tl.fromTo(internals, 
            { opacity: 0, y: 20 },
            { opacity: 1, y: 0, duration: 0.5, stagger: 0.1, ease: "power2.out" },
            (i - 1) + 0.7
          );
        }
      });
    });

    // Mobile: Natural vertical scroll
    mm.add("(max-width: 1023px)", () => {
      const prefersReducedMotion = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
      if (prefersReducedMotion) return;

      const cards = gsap.utils.toArray(".mobile-state-card") as HTMLElement[];
      cards.forEach((card) => {
        gsap.fromTo(card, 
          { opacity: 0, y: 50 },
          {
            opacity: 1,
            y: 0,
            duration: 0.8,
            ease: "power2.out",
            scrollTrigger: {
              trigger: card,
              start: "top bottom-=100",
              toggleActions: "play none none reverse"
            }
          }
        );
      });
    });

    return () => mm.revert();
  }, { scope: containerRef });

  return (
    <section ref={containerRef} className="pt-16 pb-8 lg:pt-20 lg:pb-8 bg-[var(--color-canvas)] relative overflow-hidden">
      
      <div className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 relative z-10 w-full">
        
        <div className="text-center max-w-2xl mx-auto mb-12 lg:mb-16">
          <div className="flex items-center justify-center gap-3 mb-3">
            <span className="text-xs font-mono tracking-widest text-[var(--color-brand-green)] font-semibold uppercase">
              02 · The Solution
            </span>
          </div>
          <h2 className="text-2xl lg:text-4xl font-medium text-[var(--color-content-primary)] tracking-tight leading-snug">
            <span className="text-[1.1em] font-bold text-[var(--color-brand-green)]">One signal.</span><br className="lg:hidden" /> An entire operation around it.
          </h2>
        </div>

        <div className="grid grid-cols-1 lg:grid-cols-12 gap-8 lg:gap-16 items-start">
          
          {/* LEFT: Persistent Identity (Desktop) / Header (Mobile) */}
          <div className="lg:col-span-4 lg:sticky lg:top-40 relative z-10 w-full">
            <div className="hidden lg:block w-full h-1 bg-gray-200 rounded-full mb-8 overflow-hidden">
              <div className="story-progress-bar h-full bg-[var(--color-brand-green)] w-0 rounded-full"></div>
            </div>

            <div className="bg-white border border-[var(--color-border)] rounded-2xl p-6 lg:p-8 shadow-xl">
              <div className="flex items-center gap-3 mb-8">
                <span className="text-[10px] font-mono text-[var(--color-brand-green-dark)] uppercase tracking-widest font-bold">INCIDENT</span>
              </div>
              <h3 className="text-3xl lg:text-4xl font-semibold text-[var(--color-content-primary)] mb-8 tracking-tight">
                OP-2048
              </h3>
              <div className="space-y-4 text-sm border-b border-[var(--color-border)] pb-8 mb-8">
                <div className="flex justify-between items-center">
                  <span className="text-[var(--color-content-secondary)] font-mono text-xs uppercase tracking-wider">Location</span>
                  <span className="font-medium text-[var(--color-content-primary)]">Block B · Room 204</span>
                </div>
                <div className="flex justify-between items-center">
                  <span className="text-[var(--color-content-secondary)] font-mono text-xs uppercase tracking-wider">Asset</span>
                  <span className="font-medium text-[var(--color-content-primary)]">AC-204</span>
                </div>
                <div className="flex justify-between items-center">
                  <span className="text-[var(--color-content-secondary)] font-mono text-xs uppercase tracking-wider">Priority</span>
                  <span className="font-medium text-[var(--color-content-primary)]">P1</span>
                </div>
              </div>
              
              <div className="flex items-center gap-3 text-[10px] text-[var(--color-content-secondary)] font-mono uppercase tracking-widest">
                <div className="w-2 h-2 rounded-full bg-[var(--color-brand-green)] animate-pulse shadow-[0_0_8px_rgba(34,197,94,0.5)]"></div>
                OpsPilot live sync
              </div>
            </div>
          </div>

          {/* RIGHT: Evolving Operational State */}
          <div ref={rightColumnRef} className="lg:col-span-8 relative w-full">
            
            {/* Desktop Pinned Cards Container */}
            <div className="hidden lg:grid relative w-full items-start">
              {STATES.map((state, index) => (
                <div key={state.id} className="desktop-state-card w-full" style={{ gridArea: "1 / 1" }}>
                  <StoryBlock 
                    label={`STATE 0${index + 1} · ${state.label}`}
                    title={state.title}
                    description={state.description}
                    techLabel={state.techLabel}
                  >
                    {state.render()}
                  </StoryBlock>
                </div>
              ))}
            </div>

            {/* Mobile Stacked Cards */}
            <div className="lg:hidden space-y-12 w-full">
              {STATES.map((state, index) => (
                <div key={state.id} className="mobile-state-card w-full">
                  <StoryBlock 
                    label={`STATE 0${index + 1} · ${state.label}`}
                    title={state.title}
                    description={state.description}
                    techLabel={state.techLabel}
                  >
                    {state.render()}
                  </StoryBlock>
                </div>
              ))}
            </div>

          </div>
        </div>
      </div>
    </section>
  );
}

function StoryBlock({ label, title, description, techLabel, children }: { label: string; title?: string; description?: string; techLabel?: string; children: React.ReactNode }) {
  return (
    <div className="story-internal w-full">
      <div className="mb-8">
        <div className="flex flex-wrap items-center gap-4 mb-4">
          <span className="text-xs font-mono font-bold text-[var(--color-content-secondary)] tracking-widest uppercase">
            {label}
          </span>
        </div>
        {title && (
          <h3 className="text-2xl lg:text-3xl font-medium text-[var(--color-content-primary)] tracking-tight leading-tight">
            {title}
          </h3>
        )}
        {description && (
          <p className="text-base text-[var(--color-content-secondary)] mt-3 leading-relaxed">
            {description}
          </p>
        )}
        {techLabel && (
          <div className="mt-4 inline-block border border-[var(--color-border)] bg-white rounded-full px-4 py-1.5 shadow-sm">
            <p className="text-[10px] font-mono text-[var(--color-brand-green-dark)] font-bold tracking-widest uppercase">{techLabel}</p>
          </div>
        )}
      </div>
      <div className="w-full">
        {children}
      </div>
    </div>
  );
}

function DataCard({ label, value }: { label: string; value: string }) {
  return (
    <div className="bg-black/20 border border-white/10 rounded-lg p-4">
      <p className="text-[10px] font-mono text-white/50 mb-2 uppercase tracking-widest font-bold">{label}</p>
      <p className="text-sm font-bold text-white">{value}</p>
    </div>
  );
}

function ContextNode({ icon, title, value, align }: { icon: React.ReactNode; title: string; value: string; align: 'left' | 'right' }) {
  return (
    <div className={`flex flex-col ${align === 'right' ? 'items-end text-right' : 'items-start text-left'}`}>
      <div className="flex items-center gap-2 mb-2">
        {align === 'left' && <span className="text-white/50">{icon}</span>}
        <span className="text-xs font-mono font-bold text-white/50 tracking-wider uppercase">{title}</span>
        {align === 'right' && <span className="text-white/50">{icon}</span>}
      </div>
      <div className="text-sm font-bold text-black border border-[var(--color-brand-green)] bg-[var(--color-brand-green)] px-4 py-2 rounded-full shadow-sm">
        {value}
      </div>
    </div>
  );
}
