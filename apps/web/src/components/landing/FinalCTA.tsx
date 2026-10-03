"use client";

import React, { useRef } from "react";
import gsap from "gsap";
import { useGSAP } from "@gsap/react";
import Link from "next/link";
import { ArrowRight } from "lucide-react";

export function FinalCTA() {
  const containerRef = useRef<HTMLDivElement>(null);

  useGSAP(() => {
    const prefersReducedMotion = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    if (prefersReducedMotion) {
      gsap.set(".cta-anim", { opacity: 1, y: 0 });
      return;
    }

    const tl = gsap.timeline({
      scrollTrigger: {
        trigger: containerRef.current,
        start: "top 80%",
        toggleActions: "play none none reverse"
      }
    });

    tl.fromTo(".cta-anim", 
      { opacity: 0, y: 20 },
      { opacity: 1, y: 0, duration: 0.8, stagger: 0.2, ease: "power2.out" }
    );
  }, { scope: containerRef });

  return (
    <section ref={containerRef} className="py-32 bg-[var(--color-brand-green-dark)] text-white">
      <div className="max-w-4xl mx-auto px-4 sm:px-6 lg:px-8 text-center">
        
        <div className="cta-anim flex flex-wrap justify-center items-center gap-2 text-[10px] font-mono font-semibold text-white/70 mb-8 uppercase tracking-widest">
          <span>SIGNAL</span>
          <ArrowRight className="w-3 h-3 text-white/50" />
          <span>VERIFIED OUTCOME</span>
          <ArrowRight className="w-3 h-3 text-white/50" />
          <span>MEMORY</span>
        </div>

        <h2 className="cta-anim text-4xl sm:text-5xl lg:text-6xl font-semibold tracking-tight mb-6">
          From fragmented signals<br/>
          to verified outcomes.
        </h2>
        
        <p className="cta-anim text-lg lg:text-xl text-white/80 mb-12 max-w-2xl mx-auto">
          OpsPilot is the operational intelligence and execution layer for the physical world.
        </p>

        <div className="cta-anim flex flex-col sm:flex-row justify-center gap-4">
          <Link href="/login" className="inline-flex items-center justify-center px-8 py-3.5 border border-transparent text-sm font-medium rounded-full text-[var(--color-brand-green-dark)] bg-white hover:bg-gray-100 transition-colors">
            See OpsPilot in Action
          </Link>
          <Link href="#platform" className="inline-flex items-center justify-center px-8 py-3.5 border border-white/20 text-sm font-medium rounded-full text-white bg-transparent hover:bg-white/10 transition-colors backdrop-blur-sm">
            Explore the Platform
          </Link>
        </div>

      </div>
    </section>
  );
}

export function Footer() {
  return (
    <footer className="py-16 bg-[#F7F8F6] border-t border-[var(--color-border)]">
      <div className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
        <div className="grid grid-cols-2 md:grid-cols-6 gap-8 mb-16">
          
          <div className="col-span-2">
            <h3 className="font-semibold text-lg tracking-tight text-[var(--color-content-primary)] mb-2">
              OpsPilot
            </h3>
            <p className="text-sm text-[var(--color-content-secondary)]">
              Operational Intelligence & Execution<br/>
              for the Physical World
            </p>
          </div>

          <div>
            <h4 className="text-xs font-mono font-semibold tracking-widest text-[var(--color-content-secondary)] uppercase mb-4">Product</h4>
            <ul className="space-y-3">
              <li><Link href="#overview" className="text-sm text-[var(--color-content-primary)] hover:text-[var(--color-brand-green-dark)] transition-colors">Overview</Link></li>
            </ul>
          </div>

          <div>
            <h4 className="text-xs font-mono font-semibold tracking-widest text-[var(--color-content-secondary)] uppercase mb-4">Platform</h4>
            <ul className="space-y-3">
              <li><Link href="#surfaces" className="text-sm text-[var(--color-content-primary)] hover:text-[var(--color-brand-green-dark)] transition-colors">Surfaces</Link></li>
            </ul>
          </div>

          <div>
            <h4 className="text-xs font-mono font-semibold tracking-widest text-[var(--color-content-secondary)] uppercase mb-4">Technology</h4>
            <ul className="space-y-3">
              <li><Link href="#foundation" className="text-sm text-[var(--color-content-primary)] hover:text-[var(--color-brand-green-dark)] transition-colors">Foundation</Link></li>
            </ul>
          </div>

          <div>
            <h4 className="text-xs font-mono font-semibold tracking-widest text-[var(--color-content-secondary)] uppercase mb-4">Demo</h4>
            <ul className="space-y-3">
              <li><Link href="/app" className="text-sm text-[var(--color-content-primary)] hover:text-[var(--color-brand-green-dark)] transition-colors">Request</Link></li>
            </ul>
          </div>

        </div>
        
        <div className="pt-8 border-t border-[var(--color-border)] flex flex-col md:flex-row justify-between items-center text-xs text-[var(--color-content-secondary)] gap-4">
          <p>© {new Date().getFullYear()} OpsPilot. Operational intelligence for the physical world.</p>
          <div className="flex gap-4">
            <Link href="/legal/privacy" className="hover:text-[var(--color-content-primary)]">Privacy Policy</Link>
            <Link href="/legal/terms" className="hover:text-[var(--color-content-primary)]">Terms of Service</Link>
            <Link href="/legal/cookies" className="hover:text-[var(--color-content-primary)]">Cookie Policy</Link>
            <Link href="/legal/accessibility" className="hover:text-[var(--color-content-primary)]">Accessibility</Link>
          </div>
        </div>
      </div>
    </footer>
  );
}
