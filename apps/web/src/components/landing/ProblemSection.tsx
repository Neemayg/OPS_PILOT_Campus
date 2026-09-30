"use client";

import { motion } from "framer-motion";

export function ProblemSection() {
  const questions = [
    "Who responds?",
    "How urgent?",
    "Which asset?",
    "What does its history say?",
    "Which SOP applies?",
    "Who is available?",
    "Who approves?",
    "Did the fix actually work?"
  ];

  return (
    <section className="py-32 px-4 sm:px-6 lg:px-8 max-w-7xl mx-auto border-t border-[var(--color-border)]">
      <div className="grid grid-cols-1 lg:grid-cols-2 gap-16 lg:gap-24">
        
        {/* Sticky Header Side */}
        <div>
          <div className="sticky top-32">
            <h2 className="text-4xl font-semibold text-[var(--color-content-primary)] tracking-tight mb-6">
              A signal is not an operation.
            </h2>
            <p className="text-xl text-[var(--color-content-secondary)] leading-relaxed">
              A report takes seconds. Coordinating everything around it takes much longer.
            </p>
          </div>
        </div>

        {/* Scroll Reveal Side */}
        <div className="space-y-16">
          <div className="bg-[var(--color-surface)] border border-[var(--color-border)] rounded-xl p-8 shadow-sm">
            <span className="text-sm font-mono text-[var(--color-brand-green)] font-medium mb-4 block">SIGNAL</span>
            <div className="text-lg text-[var(--color-content-primary)] font-medium italic mb-8">
              "AC se paani leak ho raha hai."
            </div>

            <div className="space-y-4 border-l-2 border-[var(--color-border)] pl-6 ml-2">
              {questions.map((q, i) => (
                <motion.div
                  key={i}
                  initial={{ opacity: 0, x: -10 }}
                  whileInView={{ opacity: 1, x: 0 }}
                  viewport={{ once: true, margin: "-10% 0px" }}
                  transition={{ duration: 0.5, delay: i * 0.1 }}
                  className="flex items-center gap-4 text-[var(--color-content-secondary)]"
                >
                  <span className="w-4 h-[1px] bg-[var(--color-border)] block"></span>
                  <p className="text-base font-medium">{q}</p>
                </motion.div>
              ))}
            </div>
          </div>

          <motion.div 
            initial={{ opacity: 0, y: 20 }}
            whileInView={{ opacity: 1, y: 0 }}
            viewport={{ once: true }}
            transition={{ duration: 0.6 }}
            className="pt-8"
          >
            <p className="text-2xl font-medium text-[var(--color-content-primary)] leading-tight">
              Most operational systems record the incident. <br />
              <span className="text-[var(--color-content-secondary)]">The harder problem is coordinating everything around it.</span>
            </p>
          </motion.div>
        </div>

      </div>
    </section>
  );
}
