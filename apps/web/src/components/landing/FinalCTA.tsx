"use client";

import { motion } from "framer-motion";
import Link from "next/link";
import { Check } from "lucide-react";

export function FinalCTA() {
  const states = [
    "UNDERSTOOD",
    "CONTEXTUALIZED",
    "DECIDED",
    "APPROVED",
    "EXECUTED",
    "VERIFIED",
    "REMEMBERED"
  ];

  return (
    <section className="py-32 bg-[var(--color-brand-green-dark)] text-white">
      <div className="max-w-4xl mx-auto px-4 sm:px-6 lg:px-8 text-center">
        
        <div className="mb-12 flex justify-center">
          <span className="inline-flex h-8 w-8 items-center justify-center rounded-md bg-[var(--color-brand-green-soft)] text-[var(--color-brand-green-dark)] text-sm font-bold">
            OP
          </span>
        </div>

        <div className="flex flex-wrap justify-center gap-x-4 gap-y-2 text-xs font-mono font-medium text-[var(--color-brand-green-soft)] mb-20 opacity-80 uppercase tracking-widest">
          {states.map((s, i) => (
            <motion.span 
              key={s}
              initial={{ opacity: 0 }}
              whileInView={{ opacity: 1 }}
              viewport={{ once: true }}
              transition={{ duration: 0.3, delay: i * 0.1 }}
              className="flex items-center gap-1"
            >
              <Check className="w-3 h-3" /> {s}
            </motion.span>
          ))}
        </div>

        <motion.div
          initial={{ opacity: 0, y: 20 }}
          whileInView={{ opacity: 1, y: 0 }}
          viewport={{ once: true }}
          transition={{ duration: 0.8 }}
        >
          <h2 className="text-4xl sm:text-5xl lg:text-6xl font-semibold tracking-tight mb-6">
            From fragmented signals<br/>
            to verified outcomes.
          </h2>
          <p className="text-xl text-white/70 mb-12 max-w-2xl mx-auto">
            OpsPilot is the operational intelligence and execution layer for the physical world.
          </p>

          <div className="flex flex-col sm:flex-row justify-center gap-4">
            <Link href="/app" className="inline-flex items-center justify-center px-8 py-4 border border-transparent text-base font-medium rounded-md text-[var(--color-brand-green-dark)] bg-white hover:bg-gray-100 transition-colors">
              See OpsPilot in Action
            </Link>
            <Link href="#platform" className="inline-flex items-center justify-center px-8 py-4 border border-white/20 text-base font-medium rounded-md text-white bg-transparent hover:bg-white/5 transition-colors">
              Explore the Platform
            </Link>
          </div>
        </motion.div>

      </div>
    </section>
  );
}

export function Footer() {
  return (
    <footer className="py-12 bg-[var(--color-canvas)] border-t border-[var(--color-border)]">
      <div className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
        <div className="flex flex-col md:flex-row justify-between items-center gap-6">
          
          <div className="text-center md:text-left">
            <h3 className="font-semibold text-lg tracking-tight text-[var(--color-content-primary)] mb-1">
              OpsPilot
            </h3>
            <p className="text-sm text-[var(--color-content-secondary)]">
              Operational Intelligence & Execution<br/>
              for the Physical World.
            </p>
          </div>

          <div className="flex flex-wrap justify-center gap-x-8 gap-y-4 text-sm font-medium text-[var(--color-content-secondary)]">
            <Link href="#product" className="hover:text-[var(--color-content-primary)] transition-colors">Product</Link>
            <Link href="#how-it-works" className="hover:text-[var(--color-content-primary)] transition-colors">How It Works</Link>
            <Link href="#platform" className="hover:text-[var(--color-content-primary)] transition-colors">Platform</Link>
            <Link href="#technology" className="hover:text-[var(--color-content-primary)] transition-colors">Technology</Link>
            <Link href="/app" className="hover:text-[var(--color-content-primary)] transition-colors">Launch App</Link>
            <Link href="#architecture" className="hover:text-[var(--color-content-primary)] transition-colors">Architecture</Link>
          </div>

        </div>
      </div>
    </footer>
  );
}
