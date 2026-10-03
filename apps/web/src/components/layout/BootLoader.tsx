"use client";

import React, { useRef, useState, useEffect } from "react";
import gsap from "gsap";
import { useGSAP } from "@gsap/react";

export function BootLoader({ children }: { children: React.ReactNode }) {
  const containerRef = useRef<HTMLDivElement>(null);
  const [bootComplete, setBootComplete] = useState(false);

  // Simple session storage check to prevent re-running if desired,
  // but since this is in the root layout, React state alone perfectly handles 
  // "first load only, skip on internal nav".
  
  useGSAP(() => {
    // 24. REDUCED MOTION Check
    const prefersReducedMotion = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    
    const tl = gsap.timeline({
      onComplete: () => {
        setBootComplete(true);
      }
    });

    if (prefersReducedMotion) {
      tl.to(".boot-overlay", { opacity: 0, duration: 0.5, delay: 0.2, ease: "power2.inOut" });
      return;
    }

    // Set initial states
    // The dash array length is made large enough to cover the whole path length.
    gsap.set(".network-path", { strokeDasharray: "1500", strokeDashoffset: "1500", opacity: 0 });
    gsap.set(".network-node", { opacity: 0, scale: 0, transformOrigin: "center" });
    gsap.set(".logo-stroke", { strokeDasharray: "800", strokeDashoffset: "800", opacity: 0 });
    gsap.set(".logo-fill", { opacity: 0 });
    gsap.set(".signal-pulse", { opacity: 0, scale: 0.5 });
    gsap.set(".progress-fill", { scaleX: 0, transformOrigin: "left" });

    // Timeline Master
    // 0.20: first signal points
    tl.to(".network-node", { opacity: 1, scale: 1, duration: 0.6, stagger: 0.1, ease: "back.out(2)" }, 0.2);
    
    // 0.40: network begins drawing
    tl.to(".network-path", { opacity: 1, strokeDashoffset: 0, duration: 1.8, stagger: 0.15, ease: "power2.out" }, 0.4);
    
    // Progress bar syncing (boot start)
    tl.to(".progress-fill", { scaleX: 0.35, duration: 0.6, ease: "power2.out" }, 0.3);

    // 1.00: central brand stroke begins
    tl.to(".logo-stroke", { opacity: 1, strokeDashoffset: 0, duration: 1.2, ease: "power2.inOut" }, 1.0);
    
    // Progress bar syncing (wordmark resolving)
    tl.to(".progress-fill", { scaleX: 0.75, duration: 0.8, ease: "power2.inOut" }, 1.1);

    // 1.60: OpsPilot resolves (fill fades in)
    tl.to(".logo-fill", { opacity: 1, duration: 0.8, ease: "power2.out" }, 1.6);
    
    // 1.80: signal pulse travels (just a subtle scale/opacity ping behind the logo)
    tl.to(".signal-pulse", { opacity: 0.15, scale: 1.8, duration: 0.8, ease: "power2.out" }, 1.8);
    tl.to(".signal-pulse", { opacity: 0, duration: 0.6, ease: "power2.in" }, 2.4);

    // 2.30: progress completes
    tl.to(".progress-fill", { scaleX: 1, duration: 0.3, ease: "power2.out" }, 2.3);

    // 2.60 - 3.20: exit transition
    // Wordmark and network scale out slightly while overlay fades to reveal hero
    tl.to(".boot-content", { scale: 1.05, opacity: 0, duration: 0.6, ease: "power2.inOut" }, 2.6);
    tl.to(".boot-overlay", { opacity: 0, duration: 0.6, ease: "power2.inOut" }, 2.8);

  }, { scope: containerRef });

  return (
    <>
      {children}
      
      {!bootComplete && (
        <div ref={containerRef} className="boot-overlay fixed inset-0 z-[9999] bg-[#030706] text-white flex items-center justify-center overflow-hidden pointer-events-none">
          
          <div className="boot-content relative w-full h-full flex flex-col items-center justify-center">
            
            {/* Background Network (SVG) */}
            <svg className="absolute inset-0 w-full h-full opacity-70" viewBox="0 0 1000 600" preserveAspectRatio="xMidYMid slice">
              <defs>
                <linearGradient id="net-grad" x1="0%" y1="0%" x2="100%" y2="100%">
                  <stop offset="0%" stopColor="#052e16" stopOpacity="0.2" />
                  <stop offset="50%" stopColor="#16a34a" stopOpacity="0.8" />
                  <stop offset="100%" stopColor="#14532d" stopOpacity="0.2" />
                </linearGradient>
                <linearGradient id="net-grad-2" x1="100%" y1="0%" x2="0%" y2="100%">
                  <stop offset="0%" stopColor="#052e16" stopOpacity="0.2" />
                  <stop offset="50%" stopColor="#22c55e" stopOpacity="0.6" />
                  <stop offset="100%" stopColor="#14532d" stopOpacity="0.2" />
                </linearGradient>
              </defs>
              
              {/* Primary paths */}
              <path className="network-path" d="M -100 300 Q 250 280 500 300" fill="none" stroke="url(#net-grad)" strokeWidth="1" />
              <path className="network-path" d="M 1100 300 Q 750 320 500 300" fill="none" stroke="url(#net-grad-2)" strokeWidth="1" />
              <path className="network-path" d="M 500 -100 Q 480 150 500 300" fill="none" stroke="url(#net-grad)" strokeWidth="1" />
              <path className="network-path" d="M 500 700 Q 520 450 500 300" fill="none" stroke="url(#net-grad-2)" strokeWidth="1" />
              
              <path className="network-path" d="M -100 100 Q 300 200 500 300" fill="none" stroke="url(#net-grad)" strokeWidth="0.5" />
              <path className="network-path" d="M 1100 100 Q 700 200 500 300" fill="none" stroke="url(#net-grad-2)" strokeWidth="0.5" />
              <path className="network-path" d="M -100 500 Q 300 400 500 300" fill="none" stroke="url(#net-grad)" strokeWidth="0.5" />
              <path className="network-path" d="M 1100 500 Q 700 400 500 300" fill="none" stroke="url(#net-grad-2)" strokeWidth="0.5" />

              {/* Occasional interesting routing / circuit behaviors */}
              <path className="network-path" d="M 200 400 L 300 400 L 400 350 L 500 300" fill="none" stroke="url(#net-grad)" strokeWidth="0.5" />
              <path className="network-path" d="M 800 200 L 700 200 L 600 250 L 500 300" fill="none" stroke="url(#net-grad-2)" strokeWidth="0.5" />
              <path className="network-path" d="M 300 150 L 400 150 L 450 220 L 500 300" fill="none" stroke="url(#net-grad)" strokeWidth="0.5" />
              
              {/* Nodes */}
              <circle className="network-node" cx="200" cy="400" r="1.5" fill="#22c55e" />
              <circle className="network-node" cx="300" cy="400" r="1.5" fill="#22c55e" />
              <circle className="network-node" cx="800" cy="200" r="1.5" fill="#22c55e" />
              <circle className="network-node" cx="700" cy="200" r="1.5" fill="#22c55e" />
              <circle className="network-node" cx="300" cy="150" r="1.5" fill="#22c55e" />
              <circle className="network-node" cx="400" cy="150" r="1.5" fill="#22c55e" />
              
              <circle className="network-node" cx="500" cy="300" r="3" fill="#4ade80" />
            </svg>

            {/* Central Brand Reveal */}
            <div className="relative flex items-center justify-center z-10">
              {/* Signal Pulse behind logo */}
              <div className="signal-pulse absolute w-48 h-48 bg-[#4ade80] rounded-full blur-2xl mix-blend-screen pointer-events-none"></div>
              
              {/* Logo SVG Text Mask/Draw */}
              <svg className="w-[180px] sm:w-[220px] h-[60px]" viewBox="0 0 220 60">
                <text 
                  x="50%" 
                  y="55%" 
                  dominantBaseline="middle" 
                  textAnchor="middle" 
                  className="font-sans font-semibold text-[44px] tracking-tight logo-stroke"
                  fill="none" 
                  stroke="#22c55e" 
                  strokeWidth="1.2"
                >
                  OpsPilot
                </text>
                <text 
                  x="50%" 
                  y="55%" 
                  dominantBaseline="middle" 
                  textAnchor="middle" 
                  className="font-sans font-semibold text-[44px] tracking-tight logo-fill"
                  fill="#ffffff"
                >
                  OpsPilot
                </text>
              </svg>
            </div>

            {/* Tiny Progress Bar */}
            <div className="absolute bottom-[10%] left-1/2 -translate-x-1/2 w-32 h-[1px] bg-white/5 overflow-hidden rounded-full">
              <div className="progress-fill w-full h-full bg-[var(--color-brand-green)]"></div>
            </div>

          </div>
        </div>
      )}
    </>
  );
}
