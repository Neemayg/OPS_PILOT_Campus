"use client";

import { motion } from "framer-motion";
import { Menu } from "lucide-react";
import Link from "next/link";
import { ProblemSection } from "@/components/ProblemSection";
import { WedgeSection } from "@/components/WedgeSection";
import { OperationalStory } from "@/components/OperationalStory";
import { MemorySection } from "@/components/MemorySection";
import { GovernanceSection } from "@/components/GovernanceSection";
import { ProductSurfaces } from "@/components/ProductSurfaces";
import { TechnicalSection } from "@/components/TechnicalSection";
import { AnalyticsSection } from "@/components/AnalyticsSection";
import { ScaleSection } from "@/components/ScaleSection";
import { FinalCTA, Footer } from "@/components/FinalCTA";

export default function LandingPage() {
  return (
    <div className="min-h-screen bg-[var(--color-background)] selection:bg-[var(--color-brand)] selection:text-white">
      {/* Navigation */}
      <nav className="fixed top-0 inset-x-0 z-50 bg-[var(--color-background)]/80 backdrop-blur-md border-b border-[var(--color-border-color)]">
        <div className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
          <div className="flex justify-between h-16 items-center">
            <div className="flex items-center">
              <Link href="/" className="font-semibold text-lg tracking-tight text-[var(--color-primary)]">
                OpsPilot
              </Link>
            </div>
            
            <div className="hidden md:flex space-x-8 items-center">
              <Link href="#product" className="text-sm font-medium text-[var(--color-secondary)] hover:text-[var(--color-primary)] transition-colors">Product</Link>
              <Link href="#how-it-works" className="text-sm font-medium text-[var(--color-secondary)] hover:text-[var(--color-primary)] transition-colors">How It Works</Link>
              <Link href="#platform" className="text-sm font-medium text-[var(--color-secondary)] hover:text-[var(--color-primary)] transition-colors">Platform</Link>
              <Link href="#technology" className="text-sm font-medium text-[var(--color-secondary)] hover:text-[var(--color-primary)] transition-colors">Technology</Link>
              <Link href="/app" className="text-sm font-medium bg-[var(--color-primary)] text-white px-4 py-2 rounded-md hover:bg-black transition-colors">
                Launch App
              </Link>
            </div>

            <div className="md:hidden flex items-center">
              <button className="text-[var(--color-secondary)] hover:text-[var(--color-primary)]">
                <Menu className="h-6 w-6" />
              </button>
            </div>
          </div>
        </div>
      </nav>

      {/* Hero Section */}
      <main className="pt-32 pb-16 px-4 sm:px-6 lg:px-8 max-w-7xl mx-auto">
        <div className="grid grid-cols-1 lg:grid-cols-12 gap-12 lg:gap-8 items-center">
          
          <div className="lg:col-span-7 space-y-8">
            <motion.div
              initial={{ opacity: 0, y: 10 }}
              animate={{ opacity: 1, y: 0 }}
              transition={{ duration: 0.5, delay: 0.2 }}
            >
              <p className="text-xs font-mono text-[var(--color-brand)] font-semibold tracking-wider uppercase mb-4">
                Operational Intelligence for the Physical World
              </p>
              <h1 className="text-5xl sm:text-6xl font-semibold text-[var(--color-primary)] leading-[1.1] tracking-tight">
                Operations don't break at the incident. <br className="hidden sm:block" />
                <span className="text-[var(--color-secondary)]">They break between the signal and the outcome.</span>
              </h1>
            </motion.div>

            <motion.p
              initial={{ opacity: 0, y: 10 }}
              animate={{ opacity: 1, y: 0 }}
              transition={{ duration: 0.5, delay: 0.4 }}
              className="text-lg text-[var(--color-secondary)] max-w-xl leading-relaxed"
            >
              OpsPilot turns fragmented operational signals into contextual decisions, executable work, and verified outcomes.
            </motion.p>

            <motion.div
              initial={{ opacity: 0, y: 10 }}
              animate={{ opacity: 1, y: 0 }}
              transition={{ duration: 0.5, delay: 0.6 }}
              className="flex flex-col sm:flex-row gap-4 pt-4"
            >
              <Link href="/app" className="inline-flex items-center justify-center px-6 py-3 border border-transparent text-sm font-medium rounded-md text-white bg-[var(--color-primary)] hover:bg-black transition-colors">
                See OpsPilot in Action
              </Link>
              <Link href="#platform" className="inline-flex items-center justify-center px-6 py-3 border border-[var(--color-border-color)] text-sm font-medium rounded-md text-[var(--color-primary)] bg-[var(--color-surface)] hover:bg-[var(--color-soft-surface)] transition-colors">
                Explore the Platform
              </Link>
            </motion.div>
          </div>

          <div className="lg:col-span-5 flex justify-center lg:justify-end">
            <motion.div
              initial={{ opacity: 0, scale: 0.95 }}
              animate={{ opacity: 1, scale: 1 }}
              transition={{ duration: 0.7, delay: 0.8, ease: [0.16, 1, 0.3, 1] }}
              className="w-full max-w-md bg-[var(--color-surface)] border border-[var(--color-border-color)] rounded-xl shadow-sm p-6"
            >
              <div className="flex justify-between items-center mb-6">
                <div className="flex items-center gap-3">
                  <span className="inline-flex h-8 w-8 items-center justify-center rounded-md bg-[var(--color-soft-green)] text-[var(--color-brand-dark)] text-sm font-medium">
                    OP
                  </span>
                  <div>
                    <p className="text-sm font-medium text-[var(--color-primary)]">OP-2048</p>
                    <p className="text-xs text-[var(--color-muted)]">BLOCK B · ROOM 204</p>
                  </div>
                </div>
                <span className="inline-flex items-center px-2.5 py-0.5 rounded-full text-xs font-medium bg-[var(--color-background)] text-[var(--color-secondary)] border border-[var(--color-border-color)]">
                  SIGNAL RECEIVED
                </span>
              </div>
              
              <div className="bg-[var(--color-soft-surface)] rounded-lg p-4 mb-4">
                <p className="text-lg font-medium text-[var(--color-primary)] italic">
                  “AC se paani leak ho raha hai.”
                </p>
              </div>

              <div className="flex items-center justify-between text-xs text-[var(--color-muted)] font-mono border-t border-[var(--color-border-color)] pt-4 mt-2">
                <span>09:14 AM</span>
                <span className="flex items-center gap-2 text-[var(--color-brand)]">
                  <span className="relative flex h-2 w-2">
                    <span className="animate-ping absolute inline-flex h-full w-full rounded-full bg-[var(--color-brand)] opacity-75"></span>
                    <span className="relative inline-flex rounded-full h-2 w-2 bg-[var(--color-brand)]"></span>
                  </span>
                  Processing
                </span>
              </div>
            </motion.div>
          </div>
        </div>
      </main>

      <ProblemSection />
      <WedgeSection />
      <OperationalStory />
      <MemorySection />
      <GovernanceSection />
      <ProductSurfaces />
      <TechnicalSection />
      <AnalyticsSection />
      <ScaleSection />
      <FinalCTA />
      <Footer />

    </div>
  );
}
