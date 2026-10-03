"use client";

import React, { useRef, useEffect } from "react";
import gsap from "gsap";
import { useGSAP } from "@gsap/react";
import { ScrollTrigger } from "gsap/ScrollTrigger";
import { MotionPathPlugin } from "gsap/MotionPathPlugin";
import { Mic, Image as ImageIcon, MessageSquare, Activity, Monitor, Smartphone, Hexagon } from "lucide-react";
import Link from "next/link";
import Spline from '@splinetool/react-spline';

if (typeof window !== "undefined") {
  gsap.registerPlugin(ScrollTrigger, MotionPathPlugin);
}

import { useState } from "react";
import { Search, Command, X, ChevronRight, Book, LayoutDashboard, Mail } from "lucide-react";

// --- Search Modal ---
function SearchModal({ isOpen, onClose }: { isOpen: boolean; onClose: () => void }) {
  const inputRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    if (isOpen && inputRef.current) {
      setTimeout(() => inputRef.current?.focus(), 50);
    }
  }, [isOpen]);

  useEffect(() => {
    const handleKeyDown = (e: KeyboardEvent) => {
      if (e.key === 'Escape' && isOpen) onClose();
    };
    window.addEventListener('keydown', handleKeyDown);
    return () => window.removeEventListener('keydown', handleKeyDown);
  }, [isOpen, onClose]);

  if (!isOpen) return null;

  return (
    <div className="fixed inset-0 z-[100] flex items-start justify-center pt-[15vh] sm:pt-[20vh] px-4">
      {/* Backdrop */}
      <div 
        className="absolute inset-0 bg-[#080B09]/80 backdrop-blur-md animate-in fade-in duration-300" 
        onClick={onClose} 
      />
      
      {/* Modal */}
      <div className="relative w-full max-w-2xl bg-[#111613]/90 backdrop-blur-xl border border-white/10 rounded-2xl shadow-[0_0_50px_rgba(0,0,0,0.5)] overflow-hidden animate-in fade-in zoom-in-95 duration-200 slide-in-from-top-10">
        
        {/* Search Input */}
        <div className="flex items-center px-5 py-4 border-b border-white/10 bg-white/5">
          <Search className="w-5 h-5 text-white/50 mr-4" />
          <input
            ref={inputRef}
            type="text"
            placeholder="Search docs, features, or tickets..."
            className="flex-1 bg-transparent text-white text-lg placeholder:text-white/30 outline-none"
          />
          <button 
            onClick={onClose}
            className="flex items-center justify-center p-1.5 rounded-md hover:bg-white/10 transition-colors"
          >
            <span className="text-[10px] font-mono text-white/50 px-1">ESC</span>
          </button>
        </div>

        {/* Quick Links / Suggestions */}
        <div className="p-3 max-h-[60vh] overflow-y-auto">
          <div className="px-3 py-3 text-xs font-semibold text-[var(--color-brand-green)] uppercase tracking-widest">Quick Actions</div>
          
          <div className="flex flex-col gap-1">
            {[
              { title: "View Platform Documentation", subtitle: "Learn how OpsPilot connects to your existing tools.", icon: Book },
              { title: "Go to Application Dashboard", subtitle: "Access your active tickets and context engine.", icon: LayoutDashboard },
              { title: "Contact Sales", subtitle: "Talk to our team about Enterprise plans.", icon: Mail }
            ].map((item, i) => {
              const Icon = item.icon;
              return (
                <button key={i} className="flex items-center justify-between w-full p-3 rounded-xl hover:bg-white/5 transition-all group text-left border border-transparent hover:border-white/5">
                  <div className="flex items-center gap-4">
                    <div className="w-10 h-10 rounded-lg bg-white/5 border border-white/5 flex items-center justify-center shadow-inner group-hover:bg-[var(--color-brand-green)]/10 group-hover:border-[var(--color-brand-green)]/20 transition-all">
                      <Icon className="w-5 h-5 text-white/50 group-hover:text-[var(--color-brand-green)] transition-colors" />
                    </div>
                    <div>
                      <div className="text-sm font-medium text-white/90 group-hover:text-white transition-colors">{item.title}</div>
                      <div className="text-xs text-white/40 mt-0.5">{item.subtitle}</div>
                    </div>
                  </div>
                  <ChevronRight className="w-4 h-4 text-white/20 group-hover:text-[var(--color-brand-green)] transition-colors transform group-hover:translate-x-1" />
                </button>
              );
            })}
          </div>
        </div>
        
        {/* Footer */}
        <div className="px-5 py-3 border-t border-white/10 bg-[#0A0D0B] flex items-center justify-between">
          <div className="flex items-center gap-6 text-[10px] text-white/40 font-medium">
            <span className="flex items-center gap-1.5"><Command className="w-3 h-3"/> K to search</span>
            <span className="flex items-center gap-1.5">↑↓ to navigate</span>
            <span className="flex items-center gap-1.5">↵ to select</span>
          </div>
          <div className="text-[10px] font-mono text-[var(--color-brand-green)] tracking-widest">OPSPILOT SYSTEM</div>
        </div>
      </div>
    </div>
  );
}

// --- Navigation ---
function HeroNav() {
  const [isSearchOpen, setIsSearchOpen] = useState(false);
  const [scrolled, setScrolled] = useState(false);

  useEffect(() => {
    const handleScroll = () => {
      setScrolled(window.scrollY > 20);
    };
    window.addEventListener("scroll", handleScroll, { passive: true });
    return () => window.removeEventListener("scroll", handleScroll);
  }, []);

  useEffect(() => {
    const handleKeyDown = (e: KeyboardEvent) => {
      if ((e.metaKey || e.ctrlKey) && e.key === 'k') {
        e.preventDefault();
        setIsSearchOpen(true);
      }
    };
    window.addEventListener('keydown', handleKeyDown);
    return () => window.removeEventListener('keydown', handleKeyDown);
  }, []);

  return (
    <>
      <nav className={`fixed top-0 left-0 right-0 z-50 transition-all duration-500 ease-out ${scrolled ? 'py-4' : 'py-6'}`}>
        <div className="w-full mx-auto px-4 md:px-8 flex justify-center">
          <div className={`flex justify-between items-center w-full transition-all duration-500 ease-out overflow-hidden ${
            scrolled 
              ? 'max-w-4xl bg-[#0A0D0B]/60 backdrop-blur-xl border border-white/10 rounded-full px-4 py-1.5 shadow-[0_8px_30px_rgba(0,0,0,0.4)]' 
              : 'max-w-[1600px] bg-transparent border-transparent rounded-full px-2 py-2 shadow-none'
          }`}>
            
            {/* Logo */}
            <div className="flex items-center gap-2.5">
              <div className="w-6 h-6 rounded-md bg-[var(--color-brand-green)] flex items-center justify-center shadow-[0_0_15px_rgba(34,197,94,0.4)]">
                <Hexagon className="w-3.5 h-3.5 text-[#0A0D0B] fill-[#0A0D0B]" />
              </div>
              <Link href="/" className="font-bold text-base tracking-tight text-white hover:text-[var(--color-brand-green)] transition-colors">
                OpsPilot
              </Link>
            </div>

            {/* Links & Search (Desktop) */}
            <div className="hidden md:flex items-center gap-1.5">
              <div className="flex items-center px-3 py-1 gap-6">
                {['Product', 'How It Works', 'Platform'].map((item) => (
                  <Link 
                    key={item} 
                    href={`#${item.toLowerCase().replace(/ /g, '-')}`} 
                    className="text-xs font-medium text-white/70 hover:text-white transition-colors relative group py-1"
                  >
                    {item}
                    <span className="absolute -bottom-1 left-0 w-0 h-[1.5px] bg-[var(--color-brand-green)] transition-all group-hover:w-full rounded-full"></span>
                  </Link>
                ))}
              </div>

              <div className="w-px h-5 bg-white/10 mx-2"></div>

              {/* Search Trigger */}
              <button 
                onClick={() => setIsSearchOpen(true)}
                className="flex items-center gap-2 px-2.5 py-1.5 rounded-full bg-white/5 border border-white/5 hover:bg-white/10 hover:border-white/10 transition-all group ml-1 mr-2"
              >
                <Search className="w-3.5 h-3.5 text-white/40 group-hover:text-white/70 transition-colors" />
                <span className="text-xs text-white/40 group-hover:text-white/70 w-24 text-left transition-colors">Search...</span>
                <div className="flex items-center gap-0.5 px-1.5 py-0.5 rounded-[4px] bg-[#080B09] border border-white/10 shadow-inner">
                  <Command className="w-[10px] h-[10px] text-white/50" />
                  <span className="text-[9px] font-mono text-white/50 font-medium leading-none">K</span>
                </div>
              </button>

              <Link 
                href="/login" 
                className="inline-flex items-center justify-center px-4 py-2 text-xs font-semibold rounded-full text-[#0A0D0B] bg-[var(--color-brand-green)] hover:bg-[#2dd46b] transition-all shadow-[0_0_15px_rgba(34,197,94,0.2)] hover:shadow-[0_0_20px_rgba(34,197,94,0.4)] transform hover:-translate-y-0.5 duration-200"
              >
                Go to App
              </Link>
            </div>
            
            {/* Mobile Search Trigger */}
            <div className="md:hidden flex items-center gap-3">
              <button onClick={() => setIsSearchOpen(true)} className="p-1.5 bg-white/5 border border-white/10 rounded-full">
                <Search className="w-3.5 h-3.5 text-white/70" />
              </button>
            </div>
            
          </div>
        </div>
      </nav>

      <SearchModal isOpen={isSearchOpen} onClose={() => setIsSearchOpen(false)} />
    </>
  );
}

// --- Operational Field (SVG Visualization) ---
function OperationalField() {
  const svgRef = useRef<HTMLDivElement>(null);

  useGSAP(() => {
    const prefersReducedMotion = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    if (prefersReducedMotion) return;

    const tl = gsap.timeline({ delay: 0.5 });

    // Initial state: hide elements
    gsap.set(".op-signal-node, .op-core, .op-output-node, .op-label", { opacity: 0 });
    gsap.set(".op-path", { strokeDasharray: "1000", strokeDashoffset: "1000" });
    gsap.set(".op-pulse-dot", { opacity: 0, scale: 0 });

    // 1. Reveal signal nodes (inputs)
    tl.to(".op-signal-node", { opacity: 1, duration: 0.6, stagger: 0.1, ease: "power2.out" })
      .to(".op-label-input", { opacity: 1, duration: 0.4, stagger: 0.1 }, "-=0.4");

    // 2. Draw paths to core
    tl.to(".op-path-input", { strokeDashoffset: 0, duration: 1.2, ease: "power2.inOut", stagger: 0.1 }, "-=0.2");

    // 3. Signal pulses travel to core
    tl.to(".op-pulse-dot-in", {
      opacity: 1,
      scale: 1,
      duration: 0.2,
      stagger: 0.1
    }, "-=1.0");

    tl.to(".op-pulse-dot-in", {
      motionPath: {
        path: (index: number, target: any) => target.getAttribute("data-path") || "",
        align: (index: number, target: any) => target.getAttribute("data-path") || "",
        alignOrigin: [0.5, 0.5],
      } as any,
      duration: 1.2,
      ease: "power1.inOut",
      stagger: 0.1
    }, "-=1.0");

    tl.to(".op-pulse-dot-in", { opacity: 0, scale: 0, duration: 0.2, stagger: 0.1 }, "-=0.2");

    // 4. Core activates
    tl.to(".op-core", { opacity: 1, duration: 0.5, scale: 1.05, ease: "back.out(1.5)" }, "-=0.3")
      .to(".op-core", { scale: 1, duration: 0.3, ease: "power2.out" });
    
    // Core breathing
    gsap.to(".op-core-glow", {
      opacity: 0.8,
      scale: 1.1,
      duration: 2,
      repeat: -1,
      yoyo: true,
      ease: "sine.inOut"
    });

    // 5. Draw paths to outputs
    tl.to(".op-path-output", { strokeDashoffset: 0, duration: 1, ease: "power2.inOut" }, "-=0.2");

    // 6. Signal pulses travel to outputs
    tl.to(".op-pulse-dot-out", {
      opacity: 1,
      scale: 1,
      duration: 0.2,
      stagger: 0.1
    }, "-=0.8");

    tl.to(".op-pulse-dot-out", {
      motionPath: {
        path: (index: number, target: any) => target.getAttribute("data-path") || "",
        align: (index: number, target: any) => target.getAttribute("data-path") || "",
        alignOrigin: [0.5, 0.5],
      } as any,
      duration: 1,
      ease: "power1.inOut",
      stagger: 0.1
    }, "-=0.8");

    tl.to(".op-pulse-dot-out", { opacity: 0, scale: 0, duration: 0.2, stagger: 0.1 }, "-=0.2");

    // 7. Output surfaces activate
    tl.to(".op-output-node", { opacity: 1, duration: 0.6, stagger: 0.1, ease: "power2.out" }, "-=0.4")
      .to(".op-label-output", { opacity: 1, duration: 0.4, stagger: 0.1 }, "-=0.4");

    // Continuous ambient pulse on inputs
    gsap.to(".op-signal-node", {
      boxShadow: "0 0 15px rgba(255,255,255,0.1)",
      duration: 2,
      repeat: -1,
      yoyo: true,
      stagger: 0.3,
      ease: "sine.inOut",
      delay: 2
    });

  }, { scope: svgRef });

  return (
    <div className="w-full h-full relative flex items-center justify-center min-h-[400px]">
      <div ref={svgRef} className="w-full max-w-[800px] aspect-[8/5] relative">
        
        {/* Background Atmosphere */}
        <div className="absolute top-1/2 left-1/2 -translate-x-1/2 -translate-y-1/2 w-[80%] h-[80%] bg-[var(--color-brand-green)]/5 blur-[120px] rounded-full pointer-events-none"></div>

        <svg viewBox="0 0 800 500" className="w-full h-full overflow-visible absolute inset-0 pointer-events-none">
          
          <defs>
            <linearGradient id="line-grad-in" x1="0%" y1="0%" x2="100%" y2="0%">
              <stop offset="0%" stopColor="rgba(255,255,255,0.1)" />
              <stop offset="100%" stopColor="var(--color-brand-green)" stopOpacity="0.5" />
            </linearGradient>
            <linearGradient id="line-grad-out" x1="0%" y1="0%" x2="100%" y2="0%">
              <stop offset="0%" stopColor="var(--color-brand-green)" stopOpacity="0.5" />
              <stop offset="100%" stopColor="rgba(255,255,255,0.1)" />
            </linearGradient>
            
            {/* Input Paths */}
            <path id="path-voice" d="M150 100 C 250 100, 300 250, 400 250" />
            <path id="path-photo" d="M150 200 C 250 200, 300 250, 400 250" />
            <path id="path-message" d="M150 300 C 250 300, 300 250, 400 250" />
            <path id="path-sensor" d="M150 400 C 250 400, 300 250, 400 250" />
            
            {/* Output Paths */}
            <path id="path-web" d="M400 250 C 500 250, 550 150, 650 150" />
            <path id="path-mobile" d="M400 250 C 500 250, 550 350, 650 350" />
          </defs>

          {/* Render Paths */}
          <g className="op-path op-path-input" fill="none" stroke="url(#line-grad-in)" strokeWidth="2" strokeDasharray="4 4">
            <use href="#path-voice" />
            <use href="#path-photo" />
            <use href="#path-message" />
            <use href="#path-sensor" />
          </g>

          <g className="op-path op-path-output" fill="none" stroke="url(#line-grad-out)" strokeWidth="2">
            <use href="#path-web" />
            <use href="#path-mobile" />
          </g>

          {/* Pulse Dots */}
          <circle className="op-pulse-dot op-pulse-dot-in" r="4" fill="var(--color-brand-green)" data-path="#path-voice" />
          <circle className="op-pulse-dot op-pulse-dot-in" r="4" fill="var(--color-brand-green)" data-path="#path-photo" />
          <circle className="op-pulse-dot op-pulse-dot-in" r="4" fill="var(--color-brand-green)" data-path="#path-message" />
          <circle className="op-pulse-dot op-pulse-dot-in" r="4" fill="var(--color-brand-green)" data-path="#path-sensor" />
          
          <circle className="op-pulse-dot op-pulse-dot-out" r="4" fill="white" data-path="#path-web" />
          <circle className="op-pulse-dot op-pulse-dot-out" r="4" fill="white" data-path="#path-mobile" />

        </svg>

        {/* HTML Overlay for Nodes (better for icons and layout) */}
        <div className="absolute inset-0 w-full h-full pointer-events-none">
          
          {/* Inputs */}
          <div className="absolute left-[18.75%] top-[20%] -translate-x-1/2 -translate-y-1/2 flex items-center gap-4">
            <div className="op-signal-node w-12 h-12 rounded-xl bg-white/5 border border-white/10 flex items-center justify-center backdrop-blur-md">
              <Mic className="w-5 h-5 text-white/70" />
            </div>
            <span className="op-label op-label-input text-xs font-mono text-white/50 tracking-widest absolute left-16">VOICE</span>
          </div>

          <div className="absolute left-[18.75%] top-[40%] -translate-x-1/2 -translate-y-1/2 flex items-center gap-4">
            <div className="op-signal-node w-12 h-12 rounded-xl bg-white/5 border border-white/10 flex items-center justify-center backdrop-blur-md">
              <ImageIcon className="w-5 h-5 text-white/70" />
            </div>
            <span className="op-label op-label-input text-xs font-mono text-white/50 tracking-widest absolute left-16">PHOTO</span>
          </div>

          <div className="absolute left-[18.75%] top-[60%] -translate-x-1/2 -translate-y-1/2 flex items-center gap-4">
            <div className="op-signal-node w-12 h-12 rounded-xl bg-white/5 border border-white/10 flex items-center justify-center backdrop-blur-md">
              <MessageSquare className="w-5 h-5 text-white/70" />
            </div>
            <span className="op-label op-label-input text-xs font-mono text-white/50 tracking-widest absolute left-16">MESSAGE</span>
          </div>

          <div className="absolute left-[18.75%] top-[80%] -translate-x-1/2 -translate-y-1/2 flex items-center gap-4">
            <div className="op-signal-node w-12 h-12 rounded-xl bg-white/5 border border-white/10 flex items-center justify-center backdrop-blur-md">
              <Activity className="w-5 h-5 text-white/70" />
            </div>
            <span className="op-label op-label-input text-xs font-mono text-white/50 tracking-widest absolute left-16">SENSOR</span>
          </div>

          {/* Core */}
          <div className="absolute left-[50%] top-[50%] -translate-x-1/2 -translate-y-1/2">
            <div className="op-core relative w-24 h-24 flex items-center justify-center">
              <div className="op-core-glow absolute inset-0 bg-[var(--color-brand-green)]/20 blur-xl rounded-full"></div>
              <div className="relative w-full h-full bg-[#0d1310] border border-[var(--color-brand-green)]/30 rounded-2xl flex items-center justify-center shadow-[0_0_30px_rgba(34,197,94,0.1)] backdrop-blur-xl z-10 overflow-hidden">
                <div className="absolute inset-0 bg-gradient-to-br from-[var(--color-brand-green)]/10 to-transparent"></div>
                <Hexagon className="w-10 h-10 text-[var(--color-brand-green)] fill-[var(--color-brand-green)]/10" />
              </div>
              <span className="absolute -bottom-8 left-1/2 -translate-x-1/2 text-[10px] font-mono text-[var(--color-brand-green)] tracking-widest font-bold whitespace-nowrap">OPSPILOT CORE</span>
            </div>
          </div>

          {/* Outputs */}
          <div className="absolute left-[81.25%] top-[30%] -translate-x-1/2 -translate-y-1/2">
            <div className="op-output-node w-32 h-20 rounded-lg bg-white/5 border border-white/10 flex flex-col items-center justify-center gap-2 backdrop-blur-md relative overflow-hidden">
              <div className="absolute top-0 left-0 w-full h-1 bg-white/10"></div>
              <Monitor className="w-5 h-5 text-white/80" />
              <span className="op-label op-label-output text-[10px] font-mono text-white/60 tracking-wider">WEB PWA</span>
            </div>
          </div>

          <div className="absolute left-[81.25%] top-[70%] -translate-x-1/2 -translate-y-1/2">
             <div className="op-output-node w-20 h-32 rounded-lg bg-white/5 border border-white/10 flex flex-col items-center justify-center gap-2 backdrop-blur-md relative overflow-hidden">
              <div className="absolute top-0 left-1/2 -translate-x-1/2 w-4 h-1 bg-white/10 rounded-b-md mt-1"></div>
              <Smartphone className="w-5 h-5 text-white/80" />
              <span className="op-label op-label-output text-[10px] font-mono text-white/60 tracking-wider mt-2">MOBILE</span>
            </div>
          </div>

        </div>
      </div>
    </div>
  );
}

function HeroBackground() {
  return (
    <div className="absolute inset-0 z-0 pointer-events-none overflow-hidden bg-[#080B09]">
      {/* Spline Canvas Layer */}
      <div className="absolute inset-0 w-full h-full opacity-80 lg:opacity-100">
        <Spline scene="https://prod.spline.design/NAZFj-Z8H97Wh9ok/scene.splinecode" />
      </div>
      
      {/* Deep green color tint overlay to mask native Spline colors into OpsPilot brand palette */}
      <div className="absolute inset-0 bg-[#002b15] mix-blend-color opacity-90"></div>
      
      {/* Radial vignette centering the energy on the right side */}
      <div className="absolute inset-0 bg-[radial-gradient(circle_at_75%_50%,transparent_0%,#080B09_70%)]"></div>
      
      {/* Left side intense gradient to protect editorial text - Made more transparent so dots bleed through */}
      <div className="absolute top-0 left-0 bottom-0 w-full lg:w-[60%] bg-gradient-to-r from-[#080B09]/80 via-[#080B09]/40 to-transparent"></div>

      {/* Top gradient for nav protection */}
      <div className="absolute top-0 left-0 right-0 h-32 bg-gradient-to-b from-[#080B09]/90 to-transparent"></div>
      
      {/* Bottom fade for smooth transition to problem section */}
      <div className="absolute bottom-0 left-0 right-0 h-48 bg-gradient-to-t from-[#080B09] via-[#080B09]/80 to-transparent"></div>
    </div>
  );
}

// --- Main Hero Component ---
export function HeroSection() {
  const containerRef = useRef<HTMLDivElement>(null);
  const mainRef = useRef<HTMLElement>(null);
  const transitionOverlayRef = useRef<HTMLDivElement>(null);

  useGSAP(() => {
    const prefersReducedMotion = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    
    if (prefersReducedMotion) {
      gsap.set(".hero-reveal, .hero-fade", { opacity: 1, y: 0 });
      return;
    }

    // Entrance Animation (Line-level reveal for typography)
    const tl = gsap.timeline();

    gsap.set(".hero-reveal", { opacity: 0, y: 30 });
    gsap.set(".hero-fade", { opacity: 0 });

    tl.to(".hero-fade", { opacity: 1, duration: 1, ease: "power2.out", delay: 0.1 })
      .to(".hero-reveal", { opacity: 1, y: 0, duration: 1, stagger: 0.15, ease: "power3.out" }, "-=0.6");

    // Scroll Transition Setup (into ProblemSection) - Fade out content slightly
    gsap.to(mainRef.current, {
      scrollTrigger: {
        trigger: containerRef.current,
        start: "top top",
        end: "bottom top",
        scrub: true,
      },
      y: -50,
      opacity: 0,
      ease: "none"
    });

    // Localized greyish white transition at the bottom
    gsap.fromTo(transitionOverlayRef.current, 
      { opacity: 0 },
      {
        opacity: 1,
        scrollTrigger: {
          trigger: containerRef.current,
          start: "top top",
          end: "bottom top",
          scrub: true,
        },
        ease: "none"
      }
    );

  }, { scope: containerRef });

  return (
    <div ref={containerRef} className="relative min-h-[100svh] bg-[#080B09] flex flex-col font-sans overflow-hidden">
      <HeroBackground />
      <HeroNav />

      {/* Main Content Area (Protected by Nav Safe Area) */}
      <main ref={mainRef} className="relative z-10 flex-grow flex items-center pt-[100px] pb-16 px-4 sm:px-6 lg:px-12 w-full max-w-[1600px] mx-auto">
        <div className="w-full grid grid-cols-1 lg:grid-cols-12 gap-12 lg:gap-8 items-center h-full">
          
          {/* Left Column: Editorial */}
          <div className="lg:col-span-5 xl:col-span-4 flex flex-col justify-center h-full relative z-20">
            
            {/* Headline */}
            <div className="mb-8">
              <h2 className="hero-reveal text-sm sm:text-base font-semibold text-white/60 tracking-widest uppercase mb-4 leading-relaxed">
                WHEN THE PHYSICAL WORLD CHANGES,
              </h2>
              <h1 className="hero-reveal font-semibold leading-[1.05] tracking-tight">
                <span className="text-6xl sm:text-7xl lg:text-8xl text-[#2dd46b] drop-shadow-[0_0_15px_rgba(34,197,94,0.25)]">OpsPilot</span><br className="hidden sm:block lg:hidden" /> 
                <span className="text-4xl sm:text-5xl lg:text-6xl text-white"> knows<br className="sm:hidden lg:block"/>what happens next.</span>
              </h1>
            </div>

            {/* Supporting Copy */}
            <p className="hero-reveal text-base lg:text-lg text-white/60 max-w-md leading-relaxed mb-12">
              OpsPilot turns fragmented operational signals into contextual decisions, executable work, and verified outcomes.
            </p>

            {/* Actions */}
            <div className="hero-reveal flex flex-col sm:flex-row gap-4 items-start sm:items-center">
              <Link href="/login" className="inline-flex items-center justify-center px-7 py-3.5 text-sm font-medium rounded-sm text-black bg-white hover:bg-gray-100 transition-colors transform hover:-translate-y-0.5 duration-200">
                See OpsPilot in Action
              </Link>
              <Link href="#platform" className="inline-flex items-center justify-center px-7 py-3.5 border border-white/10 text-sm font-medium rounded-sm text-white bg-transparent hover:bg-white/5 transition-colors transform hover:-translate-y-0.5 duration-200">
                Explore the System
              </Link>
            </div>

          </div>

          {/* Right Column: Operational Field */}
          <div className="lg:col-span-7 xl:col-span-8 relative z-10 w-full h-[50vh] lg:h-full flex items-center justify-center">
            <OperationalField />
          </div>

        </div>
      </main>
      
      {/* Dark gradient fade at the bottom for smooth transition to problem section */}
      <div className="absolute bottom-0 left-0 right-0 h-40 bg-gradient-to-b from-transparent to-[#080B09] z-20 pointer-events-none"></div>

      {/* GSAP-controlled grey transition overlay for handoff to next section */}
      <div ref={transitionOverlayRef} className="absolute bottom-0 left-0 right-0 h-[40vh] bg-gradient-to-t from-[var(--color-canvas)] to-transparent z-30 pointer-events-none opacity-0"></div>
    </div>
  );
}
