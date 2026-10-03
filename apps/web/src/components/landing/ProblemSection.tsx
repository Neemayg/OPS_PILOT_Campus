"use client";

import React, { useRef } from "react";
import gsap from "gsap";
import { useGSAP } from "@gsap/react";
import { Mic, MessageSquare, Phone, Activity, Camera, Mail, FileText } from "lucide-react";

export function ProblemSection() {
  const containerRef = useRef<HTMLDivElement>(null);

  useGSAP(() => {
    const prefersReducedMotion = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    if (prefersReducedMotion) {
      gsap.set(".prob-signal", { opacity: 1 });
      gsap.set(".prob-line", { strokeDashoffset: 0 });
      gsap.set(".prob-center", { opacity: 1, scale: 1 });
      gsap.set(".prob-pill", { opacity: 1, y: 0 });
      gsap.set(".prob-text", { opacity: 1, y: 0 });
      return;
    }

    const tl = gsap.timeline({
      scrollTrigger: {
        trigger: containerRef.current,
        start: "top center",
        toggleActions: "play none none reverse"
      }
    });

    // 1. Center OP-2048 pulses in first
    tl.fromTo(".prob-center",
      { opacity: 0, scale: 0.5 },
      { opacity: 1, scale: 1, duration: 0.8, ease: "elastic.out(1, 0.5)" }
    );
    
    // Center glow continuous
    gsap.to(".prob-center-glow", {
      opacity: 0.5,
      scale: 1.2,
      duration: 2,
      repeat: -1,
      yoyo: true,
      ease: "sine.inOut"
    });

    // 2. Lines draw from center to outer signals
    tl.fromTo(".prob-line",
      { strokeDashoffset: 400 },
      { strokeDashoffset: 0, duration: 1, ease: "power2.inOut", stagger: 0.05 },
      "-=0.2"
    );

    // 3. Signals appear as lines reach them
    tl.fromTo(".prob-signal", 
      { opacity: 0, scale: 0.8, y: 20 },
      { opacity: 1, scale: 1, y: 0, duration: 0.6, stagger: 0.1, ease: "back.out(1.2)" },
      "-=0.6"
    );

    // 4. Context Pills appear expanding outward
    tl.fromTo(".prob-pill",
      { opacity: 0, scale: 0.8 },
      { opacity: 1, scale: 1, duration: 0.4, stagger: 0.05, ease: "power2.out" },
      "-=0.2"
    );

    // 5. Final text
    tl.fromTo(".prob-text",
      { opacity: 0, y: 20 },
      { opacity: 1, y: 0, duration: 0.8, ease: "power2.out" },
      "+=0.2"
    );

  }, { scope: containerRef });

  return (
    <section ref={containerRef} className="pt-16 pb-8 lg:pt-20 lg:pb-8 bg-[var(--color-canvas)] overflow-hidden">
      <div className="max-w-[1200px] mx-auto px-4 sm:px-6 lg:px-8 flex flex-col items-center text-center">
        
        {/* Title */}
        <div className="mb-8">
          <div className="flex items-center justify-center gap-3 mb-6">
            <span className="text-xs font-mono tracking-widest text-[var(--color-brand-green)] font-semibold uppercase">
              01 · The Problem
            </span>
          </div>
          <h2 className="text-3xl lg:text-5xl font-semibold text-[var(--color-content-primary)] tracking-tight leading-tight max-w-4xl mx-auto">
            The physical world generates signals.<br/>
            Operations has to connect <span className="text-[1.1em] font-bold text-[var(--color-brand-green)]">them.</span>
          </h2>
        </div>

        {/* Large Visual Scene */}
        <div className="relative w-full h-[450px] lg:h-[500px] max-w-5xl mx-auto flex items-center justify-center -mt-8 -mb-12">
          
          <svg className="absolute inset-0 w-full h-full pointer-events-none" viewBox="0 0 1000 600" preserveAspectRatio="xMidYMid meet">
            <style>
              {`
                .prob-line {
                  stroke-dasharray: 400;
                  stroke-dashoffset: 400;
                }
              `}
            </style>
            <defs>
              <linearGradient id="prob-grad" x1="0%" y1="0%" x2="100%" y2="0%">
                <stop offset="0%" stopColor="var(--color-border)" stopOpacity="0.2" />
                <stop offset="100%" stopColor="var(--color-brand-green)" stopOpacity="0.6" />
              </linearGradient>
            </defs>
            {/* Lines from center (500, 300) to outer signals */}
            <path d="M 500 300 Q 350 150 200 150" fill="none" stroke="url(#prob-grad)" strokeWidth="1.5" className="prob-line" />
            <path d="M 500 300 Q 300 300 150 300" fill="none" stroke="url(#prob-grad)" strokeWidth="1.5" className="prob-line" />
            <path d="M 500 300 Q 350 450 200 450" fill="none" stroke="url(#prob-grad)" strokeWidth="1.5" className="prob-line" />
            
            <path d="M 500 300 Q 650 150 800 150" fill="none" stroke="url(#prob-grad)" strokeWidth="1.5" className="prob-line" />
            <path d="M 500 300 Q 700 300 850 300" fill="none" stroke="url(#prob-grad)" strokeWidth="1.5" className="prob-line" />
            <path d="M 500 300 Q 650 450 800 450" fill="none" stroke="url(#prob-grad)" strokeWidth="1.5" className="prob-line" />
            
            <path d="M 500 300 Q 500 200 500 100" fill="none" stroke="url(#prob-grad)" strokeWidth="1.5" className="prob-line" />
          </svg>

          {/* Signals Layout (Absolute positioned based on % to match SVG) */}
          <div className="absolute top-[25%] left-[20%] -translate-x-1/2 -translate-y-1/2 prob-signal bg-white border border-[var(--color-border)] px-4 py-2 rounded-full flex items-center gap-2 shadow-sm text-sm font-medium text-[var(--color-content-secondary)]">
            <Mic className="w-4 h-4" /> Voice
          </div>
          
          <div className="absolute top-[50%] left-[15%] -translate-x-1/2 -translate-y-1/2 prob-signal bg-white border border-[var(--color-border)] px-4 py-2 rounded-full flex items-center gap-2 shadow-sm text-sm font-medium text-[var(--color-content-secondary)]">
            <MessageSquare className="w-4 h-4" /> Message
          </div>
          
          <div className="absolute top-[75%] left-[20%] -translate-x-1/2 -translate-y-1/2 prob-signal bg-white border border-[var(--color-border)] px-4 py-2 rounded-full flex items-center gap-2 shadow-sm text-sm font-medium text-[var(--color-content-secondary)]">
            <Phone className="w-4 h-4" /> Phone
          </div>

          <div className="absolute top-[25%] left-[80%] -translate-x-1/2 -translate-y-1/2 prob-signal bg-white border border-[var(--color-border)] px-4 py-2 rounded-full flex items-center gap-2 shadow-sm text-sm font-medium text-[var(--color-content-secondary)]">
            <Activity className="w-4 h-4" /> Sensor
          </div>
          
          <div className="absolute top-[50%] left-[85%] -translate-x-1/2 -translate-y-1/2 prob-signal bg-white border border-[var(--color-border)] px-4 py-2 rounded-full flex items-center gap-2 shadow-sm text-sm font-medium text-[var(--color-content-secondary)]">
            <Camera className="w-4 h-4" /> Photo
          </div>
          
          <div className="absolute top-[75%] left-[80%] -translate-x-1/2 -translate-y-1/2 prob-signal bg-white border border-[var(--color-border)] px-4 py-2 rounded-full flex items-center gap-2 shadow-sm text-sm font-medium text-[var(--color-content-secondary)]">
            <Mail className="w-4 h-4" /> Email
          </div>

          <div className="absolute top-[16%] left-[50%] -translate-x-1/2 -translate-y-1/2 prob-signal bg-white border border-[var(--color-border)] px-4 py-2 rounded-full flex items-center gap-2 shadow-sm text-sm font-medium text-[var(--color-content-secondary)]">
            <FileText className="w-4 h-4" /> Document
          </div>

          {/* Center OP-2048 */}
          <div className="absolute top-[50%] left-[50%] -translate-x-1/2 -translate-y-1/2">
             <div className="prob-center-glow absolute inset-0 bg-[var(--color-brand-green)] blur-2xl rounded-full opacity-20"></div>
             <div className="prob-center relative bg-[var(--color-brand-green-dark)] text-white px-6 py-3 rounded-full shadow-lg text-lg font-mono font-semibold tracking-wider z-10 border border-[var(--color-brand-green)]">
                OP-2048
             </div>
          </div>
          
          {/* Context Pills (Orbiting the center loosely) */}
          <div className="absolute top-[35%] left-[40%] -translate-x-1/2 -translate-y-1/2 prob-pill border border-[var(--color-border)] bg-white text-[var(--color-content-secondary)] px-3 py-1 rounded-full text-xs font-mono shadow-sm z-20">person</div>
          <div className="absolute top-[65%] left-[40%] -translate-x-1/2 -translate-y-1/2 prob-pill border border-[var(--color-border)] bg-white text-[var(--color-content-secondary)] px-3 py-1 rounded-full text-xs font-mono shadow-sm z-20">place</div>
          <div className="absolute top-[35%] left-[60%] -translate-x-1/2 -translate-y-1/2 prob-pill border border-[var(--color-border)] bg-white text-[var(--color-content-secondary)] px-3 py-1 rounded-full text-xs font-mono shadow-sm z-20">asset</div>
          <div className="absolute top-[65%] left-[60%] -translate-x-1/2 -translate-y-1/2 prob-pill border border-[var(--color-border)] bg-white text-[var(--color-content-secondary)] px-3 py-1 rounded-full text-xs font-mono shadow-sm z-20">team</div>
          <div className="absolute top-[40%] left-[50%] -translate-x-1/2 -translate-y-1/2 prob-pill border border-[var(--color-border)] bg-white text-[var(--color-content-secondary)] px-3 py-1 rounded-full text-xs font-mono shadow-sm z-20">SOP</div>
          <div className="absolute top-[60%] left-[50%] -translate-x-1/2 -translate-y-1/2 prob-pill border border-[var(--color-border)] bg-white text-[var(--color-content-secondary)] px-3 py-1 rounded-full text-xs font-mono shadow-sm z-20">policy</div>
          
        </div>

        {/* Conclusion Text */}
        <div className="prob-text mt-0">
          <p className="text-xl lg:text-2xl font-semibold text-[var(--color-content-primary)] tracking-tight">
            The ticket isn&apos;t the problem.
          </p>
          <p className="text-xl lg:text-2xl font-semibold text-[var(--color-brand-green)] tracking-tight mt-1">
            The missing context is.
          </p>
        </div>

      </div>
    </section>
  );
}
