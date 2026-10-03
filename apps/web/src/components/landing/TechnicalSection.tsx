"use client";

import React, { useRef, useState, useEffect } from "react";
import gsap from "gsap";
import { useGSAP } from "@gsap/react";

export function TechnicalSection() {
  const containerRef = useRef<HTMLDivElement>(null);
  const [activeIndex, setActiveIndex] = useState(0);

  const stack = [
    { label: "UNDERSTAND", tech: "Hugging Face Transformers · Gemini", desc: "NLP / extraction pipelines, multimodal understanding and generation" },
    { label: "CONTEXT", tech: "Open Knowledge Format · Operational Context Engine", desc: "structured operational knowledge, context assembly / relationships" },
    { label: "DECIDE", tech: "Laya", desc: "typed operational decisions" },
    { label: "GOVERN", tech: "Policy Engine", desc: "governance constraints" },
    { label: "EXECUTE", tech: "Workflow Engine", desc: "execution orchestration" },
    { label: "REMEMBER", tech: "Operational Memory", desc: "verified operational history and future context" },
  ];

  const frameworks = ["Next.js", "React", "TypeScript", "Tailwind CSS", "FastAPI", "Python", "PostgreSQL", "Rust", "PWA"];

  useEffect(() => {
    const timer = setInterval(() => {
      setActiveIndex((prev) => (prev + 1) % stack.length);
    }, 4000);
    return () => clearInterval(timer);
  }, [stack.length]);

  useGSAP(() => {
    const prefersReducedMotion = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    if (prefersReducedMotion) {
      gsap.set(".tech-anim", { opacity: 1, y: 0 });
      return;
    }

    const tl = gsap.timeline({
      scrollTrigger: {
        trigger: containerRef.current,
        start: "top 80%",
        toggleActions: "play none none reverse"
      }
    });

    tl.fromTo(".tech-header", 
      { opacity: 0, y: 20 },
      { opacity: 1, y: 0, duration: 0.8, ease: "power2.out" }
    )
    .fromTo(".tech-row",
      { opacity: 0, y: 15 },
      { opacity: 1, y: 0, duration: 0.6, stagger: 0.1, ease: "power2.out" },
      "-=0.4"
    )
    .fromTo(".tech-pill",
      { opacity: 0, scale: 0.9 },
      { opacity: 1, scale: 1, duration: 0.4, stagger: 0.05, ease: "back.out(1.2)" },
      "-=0.2"
    );

  }, { scope: containerRef });

  return (
    <section ref={containerRef} className="py-24 lg:py-32 bg-[var(--color-brand-green-dark)] relative overflow-hidden">
      <style>
        {`
          @keyframes tech-progress {
            0% { width: 0%; }
            100% { width: 100%; }
          }
        `}
      </style>
      
      {/* Background visual flair */}
      <div className="absolute top-0 left-1/2 -translate-x-1/2 w-full max-w-[1000px] h-px bg-gradient-to-r from-transparent via-white/20 to-transparent"></div>
      
      <div className="max-w-4xl mx-auto px-4 sm:px-6 lg:px-8 relative z-10">
        
        <div className="tech-header tech-anim mb-16 text-left">
          <span className="text-xs font-mono font-semibold text-white/50 tracking-widest uppercase mb-4 block">
            05 · TECHNICAL FOUNDATION
          </span>
          <h2 className="text-3xl lg:text-4xl font-semibold text-white tracking-tight leading-tight">
            Different responsibilities.<br/>
            One operational <span className="text-[1.1em] font-bold text-[var(--color-brand-green)]">system.</span>
          </h2>
        </div>

        <div className="space-y-2">
          {stack.map((item, i) => {
            const isActive = i === activeIndex;
            return (
              <div 
                key={i} 
                className={`tech-row tech-anim flex flex-col md:flex-row md:items-start py-6 px-4 md:px-6 border border-transparent gap-2 md:gap-8 transition-all duration-500 rounded-xl cursor-pointer ${isActive ? 'bg-white/[0.08] scale-[1.02] shadow-sm border-white/20' : 'border-b border-white/10 hover:bg-white/5'}`}
                onClick={() => setActiveIndex(i)}
              >
                <div className="w-full md:w-48 flex-shrink-0 pt-1 relative">
                  <span className={`text-xs font-mono font-bold tracking-wider transition-colors duration-500 ${isActive ? 'text-[#34D399]' : 'text-white/50'}`}>
                    {item.label}
                  </span>
                  {isActive && (
                    <div className="absolute -bottom-3 left-0 w-[80%] h-[3px] bg-[#34D399]/20 rounded overflow-hidden">
                      <div className="h-full bg-[#34D399] rounded" style={{ animation: "tech-progress 4s linear forwards" }}></div>
                    </div>
                  )}
                </div>
                <div>
                  <p className={`text-lg font-bold mb-1 transition-colors duration-500 ${isActive ? 'text-white' : 'text-white/70'}`}>
                    {item.tech}
                  </p>
                  <p className={`text-sm transition-colors duration-500 ${isActive ? 'text-white/90' : 'text-white/50'}`}>
                    {item.desc}
                  </p>
                </div>
              </div>
            );
          })}
        </div>

        <div className="mt-16 flex flex-wrap gap-3">
          {frameworks.map((fw, i) => (
            <span key={i} className="tech-pill tech-anim px-4 py-2 bg-white/10 border border-white/20 rounded-full text-[11px] font-mono tracking-wider font-semibold text-white uppercase shadow-sm">
              {fw}
            </span>
          ))}
        </div>

      </div>
    </section>
  );
}
