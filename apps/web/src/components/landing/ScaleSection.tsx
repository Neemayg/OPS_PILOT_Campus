"use client";

import React, { useRef } from "react";
import gsap from "gsap";
import { useGSAP } from "@gsap/react";

export function ScaleSection() {
  const containerRef = useRef<HTMLDivElement>(null);

  const industries = [
    "Campus",
    "Facilities",
    "Hospitality",
    "Healthcare",
    "Manufacturing",
    "Logistics",
    "Infrastructure"
  ];

  useGSAP(() => {
    const prefersReducedMotion = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    if (prefersReducedMotion) {
      gsap.set(".scale-anim", { opacity: 1, y: 0 });
      return;
    }

    const tl = gsap.timeline({
      scrollTrigger: {
        trigger: containerRef.current,
        start: "top 80%",
        toggleActions: "play none none reverse"
      }
    });

    tl.fromTo(".scale-header", 
      { opacity: 0, y: 20 },
      { opacity: 1, y: 0, duration: 0.8, ease: "power2.out" }
    )
    .fromTo(".scale-item",
      { opacity: 0, y: 10 },
      { opacity: 1, y: 0, duration: 0.6, stagger: 0.1, ease: "power2.out" },
      "-=0.4"
    );

  }, { scope: containerRef });

  return (
    <section ref={containerRef} className="py-24 lg:py-32 bg-[var(--color-canvas)] border-t border-[var(--color-border)]">
      <div className="max-w-5xl mx-auto px-4 sm:px-6 lg:px-8 text-center">
        
        <div className="scale-header scale-anim mb-16">
          <h2 className="text-2xl lg:text-3xl font-semibold text-[var(--color-brand-green-dark)] tracking-tight leading-tight">
            We start on campus. <br/>
            The system is built for the physical world.
          </h2>
        </div>

        <div className="flex flex-wrap justify-center items-center gap-x-8 gap-y-4">
          {industries.map((ind, i) => (
            <div key={ind} className="scale-item scale-anim">
              <span className={`text-lg lg:text-xl font-medium ${i === 0 ? 'text-[var(--color-brand-green-dark)] font-semibold' : 'text-[var(--color-content-secondary)]'}`}>
                {ind}
              </span>
            </div>
          ))}
        </div>

      </div>
    </section>
  );
}
