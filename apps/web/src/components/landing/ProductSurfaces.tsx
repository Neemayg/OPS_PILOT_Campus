"use client";

import React, { useRef } from "react";
import gsap from "gsap";
import { useGSAP } from "@gsap/react";

export function ProductSurfaces() {
  const containerRef = useRef<HTMLDivElement>(null);

  useGSAP(() => {
    const prefersReducedMotion = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    if (prefersReducedMotion) {
      gsap.set(".surface-anim", { opacity: 1, y: 0 });
      return;
    }

    const tl = gsap.timeline({
      scrollTrigger: {
        trigger: containerRef.current,
        start: "top 80%",
        toggleActions: "play none none reverse"
      }
    });

    tl.fromTo(".surface-header", 
      { opacity: 0, y: 20 },
      { opacity: 1, y: 0, duration: 0.8, ease: "power2.out" }
    )
    .fromTo(".surface-card",
      { opacity: 0, y: 30 },
      { opacity: 1, y: 0, duration: 0.8, stagger: 0.2, ease: "power2.out" },
      "-=0.4"
    );

  }, { scope: containerRef });

  return (
    <section ref={containerRef} className="pt-8 pb-24 lg:pt-12 lg:pb-32 bg-[var(--color-canvas)]">
      <div className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
        
        <div className="surface-header surface-anim mb-16 max-w-2xl text-left">
          <span className="text-xs font-mono font-semibold text-[var(--color-content-secondary)] tracking-widest uppercase mb-4 block">
            04 · PRODUCT SURFACES
          </span>
          <h2 className="text-3xl lg:text-4xl font-semibold tracking-tight text-[var(--color-content-primary)] mb-6 leading-tight">
            One operational system.<br/>
            <span className="text-[1.1em] font-bold text-[var(--color-brand-green)]">Three ways</span> to work.
          </h2>
        </div>

        <div className="grid grid-cols-1 lg:grid-cols-3 gap-8">
          
          {/* Main Web Surface */}
          <div className="surface-card surface-anim flex flex-col">
            <div className="flex-grow bg-[var(--color-surface)] border border-[var(--color-border)] rounded-xl p-4 md:p-6 mb-4 relative overflow-hidden h-[340px] shadow-sm flex flex-col items-center justify-center bg-gray-50/50">
              
              {/* Macbook Frame */}
              <div className="w-full max-w-sm bg-white border border-gray-200 rounded-lg shadow-xl overflow-hidden flex flex-col h-48">
                {/* Macbook Header */}
                <div className="h-6 bg-gray-100 border-b border-gray-200 flex items-center px-3 gap-1.5 flex-shrink-0">
                  <div className="w-2.5 h-2.5 rounded-full bg-red-400"></div>
                  <div className="w-2.5 h-2.5 rounded-full bg-amber-400"></div>
                  <div className="w-2.5 h-2.5 rounded-full bg-green-400"></div>
                </div>
                {/* Macbook Content */}
                <div className="flex-grow flex flex-col">
                  <div className="flex border-b border-[var(--color-border)] bg-[#fdfdfc] text-[9px] font-mono text-[var(--color-content-secondary)] uppercase">
                    <div className="px-3 py-2 bg-[var(--color-brand-green-dark)] text-white font-semibold">Incident</div>
                    <div className="px-3 py-2 border-l border-[var(--color-border)]">Context</div>
                    <div className="px-3 py-2 border-l border-[var(--color-border)]">Decision</div>
                    <div className="px-3 py-2 border-l border-[var(--color-border)]">Task</div>
                  </div>
                  <div className="p-4 bg-white flex-grow">
                    <p className="text-sm font-semibold text-[var(--color-content-primary)] mb-1">OP-2048 · Room 204</p>
                    <p className="text-xs text-[var(--color-content-secondary)]">AC-204 · Priority P1 · Ravi Kumar</p>
                  </div>
                </div>
              </div>

            </div>
            <p className="text-xs font-mono font-semibold text-[var(--color-content-secondary)] uppercase tracking-wider">
              WEB PWA — Supervisor / Operations
            </p>
          </div>

          {/* Mobile Surface */}
          <div className="surface-card surface-anim flex flex-col">
            <div className="flex-grow bg-[var(--color-surface)] border border-[var(--color-border)] rounded-xl p-4 md:p-6 mb-4 relative overflow-hidden h-[340px] shadow-sm flex flex-col items-center justify-center bg-gray-50/50">
              
              {/* iPhone Frame */}
              <div className="w-[160px] h-[300px] bg-[var(--color-brand-green-dark)] rounded-[32px] shadow-2xl border-[6px] border-gray-900 p-3 flex flex-col gap-3 text-white relative overflow-hidden">
                {/* Dynamic Island / Notch */}
                <div className="absolute top-0 left-1/2 -translate-x-1/2 w-16 h-4 bg-gray-900 rounded-b-xl z-10"></div>
                
                {/* iPhone Content */}
                <div className="mt-5">
                  <p className="text-[9px] text-white/70 font-mono tracking-wider mb-1">TASK-812</p>
                  <p className="text-xs font-semibold leading-tight">AC-204<br/>Room 204</p>
                </div>
                <div className="mt-auto flex flex-col gap-2 pb-1">
                  <button className="w-full bg-[var(--color-brand-green)] py-2 rounded-lg text-[10px] font-bold hover:bg-opacity-90 text-black">
                    Start Work
                  </button>
                  <button className="w-full bg-white/10 py-2 rounded-lg text-[10px] font-bold border border-white/20 hover:bg-white/20">
                    Evidence
                  </button>
                </div>
              </div>

            </div>
            <p className="text-xs font-mono font-semibold text-[var(--color-content-secondary)] uppercase tracking-wider">
              MOBILE PWA — Technician / Field Work
            </p>
          </div>

          {/* CLI Surface */}
          <div className="surface-card surface-anim flex flex-col">
            <div className="flex-grow bg-[var(--color-surface)] border border-[var(--color-border)] rounded-xl p-4 md:p-6 mb-4 relative overflow-hidden h-[340px] shadow-sm flex flex-col items-center justify-center bg-gray-50/50">
              
              {/* Terminal Frame */}
              <div className="w-full max-w-sm bg-[#0A0D0B] rounded-lg shadow-xl overflow-hidden flex flex-col h-48 border border-gray-800">
                {/* Terminal Header */}
                <div className="h-6 bg-[#1A1D1B] border-b border-gray-800 flex items-center px-3 gap-1.5 flex-shrink-0">
                  <div className="w-2.5 h-2.5 rounded-full bg-gray-600"></div>
                  <div className="w-2.5 h-2.5 rounded-full bg-gray-600"></div>
                  <div className="w-2.5 h-2.5 rounded-full bg-gray-600"></div>
                </div>
                {/* Terminal Content */}
                <div className="flex-grow p-4 text-[10px] sm:text-[11px] font-mono leading-relaxed text-[var(--color-brand-green-soft)] opacity-90 overflow-hidden">
                  <span className="text-gray-500">$</span> opspilot replay OP-2048<br/>
                  <br/>
                  <span className="text-gray-400">09:14</span> SIGNAL_RECEIVED<br/>
                  <span className="text-gray-400">09:15</span> CONTEXT_ASSEMBLED<br/>
                  <span className="text-gray-400">09:15</span> DECISION_GENERATED<br/>
                  <span className="text-gray-400">09:17</span> APPROVED<br/>
                  <span className="text-gray-400">09:26</span> WORK_STARTED<br/>
                  <span className="text-gray-400">09:41</span> EVIDENCE_ADDED<br/>
                  <span className="text-gray-400">09:47</span> RESOLUTION_CONFIRMED
                </div>
              </div>

            </div>
            <p className="text-xs font-mono font-semibold text-[var(--color-content-secondary)] uppercase tracking-wider">
              RUST CLI — Operator / Control Plane
            </p>
          </div>

        </div>

      </div>
    </section>
  );
}
