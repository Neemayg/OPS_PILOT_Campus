"use client";

import { motion } from "framer-motion";
import { Database, RotateCcw } from "lucide-react";

export function MemorySection() {
  return (
    <section className="py-32 bg-[var(--color-brand-green-dark)] text-white relative overflow-hidden">
      <div className="absolute inset-0 opacity-5 bg-[radial-gradient(circle_at_center,_var(--tw-gradient-stops))] from-white via-transparent to-transparent"></div>
      
      <div className="max-w-4xl mx-auto px-4 sm:px-6 lg:px-8 relative z-10 text-center">
        
        <motion.div
          initial={{ opacity: 0, y: 20 }}
          whileInView={{ opacity: 1, y: 0 }}
          viewport={{ once: true, margin: "-20% 0px" }}
          transition={{ duration: 0.8 }}
        >
          <h2 className="text-4xl md:text-5xl font-semibold tracking-tight mb-8">
            The next incident doesn't start from zero.
          </h2>
          <p className="text-xl text-white/70 mb-16 max-w-2xl mx-auto font-light">
            Every verified outcome becomes context for what happens next.
          </p>
        </motion.div>

        <motion.div
          initial={{ opacity: 0, scale: 0.95 }}
          whileInView={{ opacity: 1, scale: 1 }}
          viewport={{ once: true }}
          transition={{ duration: 0.8, delay: 0.2 }}
          className="bg-white/5 border border-white/10 rounded-2xl p-8 backdrop-blur-sm max-w-2xl mx-auto text-left"
        >
          <div className="flex items-center gap-3 mb-8 border-b border-white/10 pb-4">
            <Database className="w-5 h-5 text-[var(--color-brand-green-soft)]" />
            <span className="font-mono text-sm tracking-wider text-[var(--color-brand-green-soft)] uppercase">
              Operational Memory
            </span>
            <span className="ml-auto font-mono text-sm text-gray-400">AC-204</span>
          </div>

          <div className="space-y-6">
            <div>
              <p className="text-xs text-gray-400 font-mono mb-1">OP-2048</p>
              <p className="text-lg font-medium text-white">Water leakage — Resolved</p>
            </div>
            
            <div className="grid grid-cols-2 gap-4">
              <div>
                <p className="text-xs text-gray-400 font-mono mb-1">Action</p>
                <p className="text-sm text-gray-200">Drain line cleared</p>
              </div>
              <div>
                <p className="text-xs text-gray-400 font-mono mb-1">Verified by</p>
                <p className="text-sm text-gray-200">Priya Sharma · 10:47 AM</p>
              </div>
            </div>
          </div>
        </motion.div>

        {/* Memory Flywheel */}
        <motion.div
          initial={{ opacity: 0 }}
          whileInView={{ opacity: 1 }}
          viewport={{ once: true }}
          transition={{ duration: 1, delay: 0.6 }}
          className="mt-24 pt-16 border-t border-white/10"
        >
          <div className="flex flex-wrap justify-center items-center gap-4 text-xs font-mono text-gray-400 uppercase tracking-widest">
            <span>Real Event</span>
            <span className="text-[var(--color-brand-green-soft)]">→</span>
            <span>Context</span>
            <span className="text-[var(--color-brand-green-soft)]">→</span>
            <span>Decision</span>
            <span className="text-[var(--color-brand-green-soft)]">→</span>
            <span>Execution</span>
            <span className="text-[var(--color-brand-green-soft)]">→</span>
            <span>Outcome</span>
            <span className="text-[var(--color-brand-green-soft)]">→</span>
            <span className="text-white">Memory</span>
            <RotateCcw className="w-4 h-4 ml-2 text-[var(--color-brand-green-soft)]" />
          </div>
          <p className="text-sm text-gray-400 mt-8">
            Every deployment makes the operating system richer.
          </p>
        </motion.div>
        
      </div>
    </section>
  );
}
