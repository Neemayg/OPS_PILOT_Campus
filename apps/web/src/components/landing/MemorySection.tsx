"use client";

import React, { useRef, useState, useEffect } from "react";
import gsap from "gsap";
import { ScrollTrigger } from "gsap/ScrollTrigger";
import { useGSAP } from "@gsap/react";

if (typeof window !== "undefined") {
  gsap.registerPlugin(ScrollTrigger);
}

export function MemorySection() {
  const containerRef = useRef<HTMLDivElement>(null);
  const waveContainerRef = useRef<HTMLDivElement>(null);
  const pathRef = useRef<SVGPathElement>(null);
  const dotRefs = useRef<(HTMLDivElement | null)[]>([]);
  const [pathData, setPathData] = useState("");

  const nodes = [
    "REAL EVENT",
    "CONTEXT",
    "DECISION",
    "ACTION",
    "EVIDENCE",
    "VERIFIED OUTCOME",
    "OPERATIONAL MEMORY",
    "BETTER FUTURE CONTEXT"
  ];

  useGSAP(() => {
    const prefersReducedMotion = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    if (prefersReducedMotion) {
      gsap.set(".mem-anim", { opacity: 1, y: 0, scale: 1 });
      return;
    }

    const tl = gsap.timeline({
      scrollTrigger: {
        trigger: containerRef.current,
        start: "top 80%",
        toggleActions: "play none none reverse"
      }
    });

    tl.fromTo(".mem-header", 
      { opacity: 0, y: 20 },
      { opacity: 1, y: 0, duration: 0.8, ease: "power2.out" }
    )
    .fromTo(".mem-card",
      { opacity: 0, scale: 0.95 },
      { opacity: 1, scale: 1, duration: 0.8, ease: "power2.out" },
      "-=0.4"
    )
    .fromTo(".mem-flywheel",
      { opacity: 0 },
      { opacity: 1, duration: 1, ease: "none" },
      "-=0.2"
    );
  }, { scope: containerRef });

  useEffect(() => {
    const updatePath = () => {
      if (!waveContainerRef.current) return;
      const container = waveContainerRef.current;
      const containerRect = container.getBoundingClientRect();
      
      let d = "";
      dotRefs.current.forEach((dot, index) => {
        if (!dot) return;
        const rect = dot.getBoundingClientRect();
        // Center of the dot relative to the SVG container
        const x = rect.left - containerRect.left + rect.width / 2;
        const y = rect.top - containerRect.top + rect.height / 2;
        
        if (index === 0) {
          d += `M ${x} ${y} `;
        } else {
          const prevDot = dotRefs.current[index - 1]!;
          const prevRect = prevDot.getBoundingClientRect();
          const prevX = prevRect.left - containerRect.left + prevRect.width / 2;
          const prevY = prevRect.top - containerRect.top + prevRect.height / 2;
          
          const isDesktop = window.innerWidth >= 1024;
          
          if (isDesktop) {
            const midX = (prevX + x) / 2;
            const amplitude = index % 2 === 0 ? 25 : -25;
            d += `Q ${midX} ${prevY + amplitude}, ${x} ${y} `;
          } else {
            const midY = (prevY + y) / 2;
            const amplitude = index % 2 === 0 ? 25 : -25;
            d += `Q ${prevX + amplitude} ${midY}, ${x} ${y} `;
          }
        }
      });
      setPathData(d);
    };

    // Small delay to ensure DOM is fully rendered and flex layouts are settled
    setTimeout(updatePath, 100);
    window.addEventListener("resize", updatePath);
    return () => window.removeEventListener("resize", updatePath);
  }, []);

  useGSAP(() => {
    if (!pathData || !pathRef.current) return;
    const length = pathRef.current.getTotalLength();
    
    // Set initial state
    gsap.set(pathRef.current, { strokeDasharray: length, strokeDashoffset: length });
    
    // Animate on scroll
    gsap.to(pathRef.current, {
      strokeDashoffset: 0,
      ease: "none",
      scrollTrigger: {
        trigger: waveContainerRef.current,
        start: "top 75%",
        end: "bottom 25%",
        scrub: 1,
      }
    });
    
    // Also animate the dots lighting up as the wave hits them
    dotRefs.current.forEach((dot, i) => {
      if (!dot) return;
      gsap.fromTo(dot, 
        { scale: 0.8, backgroundColor: "var(--color-border)" },
        {
          scale: 1.5,
          backgroundColor: "var(--color-brand-green-dark)",
          ease: "back.out(2)",
          scrollTrigger: {
            trigger: waveContainerRef.current,
            start: "top 75%",
            end: "bottom 25%",
            scrub: 1,
            // Calculate a rough percentage along the timeline for each dot
            onUpdate: (self) => {
              const progress = self.progress;
              const threshold = i / (nodes.length - 1);
              if (progress >= threshold) {
                gsap.to(dot, { scale: 1.2, backgroundColor: "var(--color-brand-green-dark)", duration: 0.2 });
              } else {
                gsap.to(dot, { scale: 0.8, backgroundColor: "#D1D5DB", duration: 0.2 }); // gray-300
              }
            }
          }
        }
      );
    });

  }, [pathData]);

  return (
    <section ref={containerRef} className="pt-8 pb-8 lg:pt-8 lg:pb-8 bg-[#F7F8F6] relative overflow-hidden">
      
      <div className="max-w-6xl mx-auto px-4 sm:px-6 lg:px-8 relative z-10 text-center">
        
        <div className="mem-header mem-anim mb-16 max-w-2xl mx-auto text-left lg:text-center">
          <span className="text-xs font-mono font-semibold text-[var(--color-content-secondary)] tracking-widest uppercase mb-4 block">
            03 · THE DIFFERENTIATOR
          </span>
          <h2 className="text-3xl lg:text-4xl font-semibold tracking-tight text-[var(--color-content-primary)] mb-6 leading-tight">
            The next incident doesn&apos;t start from <span className="text-[1.1em] font-bold text-[var(--color-brand-green)]">zero.</span>
          </h2>
          <p className="text-lg text-[var(--color-content-secondary)] font-normal lg:hidden">
            OpsPilot accumulates structured operational history and verified outcomes that become context for the next decision.
          </p>
        </div>

        <div className="flex flex-col lg:flex-row gap-12 items-center text-left mb-12 lg:mb-16">
          <div className="mem-card mem-anim bg-white border border-[var(--color-border)] rounded-xl p-8 shadow-sm flex-1 w-full relative max-w-xl mx-auto">
            <div className="absolute top-0 right-0 p-4">
              <span className="bg-[var(--color-brand-green-dark)] text-white text-[10px] font-bold px-2 py-1 rounded-full uppercase">Resolved</span>
            </div>
            
            <div className="mb-4">
              <p className="text-xs text-[var(--color-content-secondary)] font-mono uppercase tracking-wider mb-2">AC-204 · OPERATIONAL MEMORY</p>
              <h3 className="text-xl font-semibold text-[var(--color-content-primary)] mb-1">OP-2048</h3>
              <p className="text-sm text-[var(--color-content-secondary)]">Water leakage</p>
            </div>
            
            <div className="border-t border-[var(--color-border)] pt-4 space-y-2 mt-4">
              <div className="flex gap-2 text-sm">
                <span className="text-[var(--color-content-secondary)]">Action:</span>
                <span className="font-medium text-[var(--color-content-primary)]">Drain line cleared</span>
              </div>
              <div className="flex gap-2 text-sm">
                <span className="text-[var(--color-content-secondary)]">Evidence:</span>
                <span className="font-medium text-[var(--color-content-primary)]">2 photos</span>
              </div>
              <div className="flex gap-2 text-sm">
                <span className="text-[var(--color-content-secondary)]">Verified by:</span>
                <span className="font-medium text-[var(--color-content-primary)]">Priya Sharma · 10:47 AM</span>
              </div>
            </div>
          </div>
          
          <div className="flex-1 hidden lg:block">
            <p className="text-xl text-[var(--color-content-secondary)] leading-relaxed max-w-lg">
              OpsPilot does not merely record incidents. It accumulates structured operational history and verified outcomes that become context for the next decision — so AC-204&apos;s next incident starts with everything that was already learned.
            </p>
          </div>
        </div>

        {/* Memory Flywheel */}
        <div className="mem-flywheel mem-anim relative pt-12 pb-0" ref={waveContainerRef}>
          
          {/* Animated Wave Background */}
          <svg className="absolute inset-0 w-full h-full pointer-events-none z-0" style={{ overflow: "visible" }}>
            {pathData && (
              <path 
                ref={pathRef}
                d={pathData} 
                fill="none" 
                stroke="var(--color-brand-green)" 
                strokeWidth="3"
                strokeLinecap="round"
                strokeLinejoin="round"
                className="opacity-80 drop-shadow-[0_0_8px_rgba(34,197,94,0.4)]"
              />
            )}
          </svg>

          {/* Nodes */}
          <div className="flex flex-col lg:flex-row justify-between items-center relative z-10 w-full lg:h-40 py-10 lg:py-0 gap-16 lg:gap-0">
            {nodes.map((node, i) => {
              const isTop = i % 2 === 0;
              return (
                <div key={i} className="relative w-full lg:w-28 h-16 lg:h-full flex justify-center group">
                  <div 
                    ref={el => { dotRefs.current[i] = el; }}
                    className={`absolute w-3 h-3 rounded-full transition-colors duration-300 z-10
                      lg:left-1/2 lg:-translate-x-1/2
                      top-1/2 -translate-y-1/2 lg:top-1/2 lg:-translate-y-1/2
                      ${isTop ? 'left-[20%]' : 'left-[80%]'}
                    `}
                  ></div>
                  <span 
                    className={`absolute text-[9px] font-mono font-bold transition-colors duration-300 w-32
                      top-1/2 -translate-y-1/2
                      lg:left-1/2 lg:right-auto lg:-translate-x-1/2 lg:text-center
                      ${isTop 
                        ? 'left-[calc(20%+24px)] text-left lg:top-[calc(50%-22px)]' 
                        : 'right-[calc(20%+24px)] left-auto text-right lg:top-[calc(50%+28px)]'
                      }
                      ${i === nodes.length - 1 ? 'text-[var(--color-brand-green-dark)]' : 'text-[var(--color-content-secondary)] group-hover:text-[var(--color-content-primary)]'}
                    `}
                  >
                    {node}
                  </span>
                </div>
              );
            })}
          </div>

          <div className="mt-8">
            <p className="text-base lg:text-lg font-medium text-[var(--color-content-primary)]">
              Every closed loop adds context to the next decision.
            </p>
          </div>
        </div>
        
      </div>
    </section>
  );
}
