"use client";

import { motion } from "framer-motion";
import { ArrowDown } from "lucide-react";

export function ScaleSection() {
  const industries = [
    "Campus",
    "Facilities",
    "Hospitality",
    "Healthcare",
    "Manufacturing",
    "Logistics",
    "Infrastructure"
  ];

  return (
    <section className="py-32 bg-[var(--color-canvas)] border-t border-[var(--color-border)]">
      <div className="max-w-4xl mx-auto px-4 sm:px-6 lg:px-8 text-center">
        
        <div className="mb-20">
          <h2 className="text-4xl font-semibold text-[var(--color-content-primary)] tracking-tight">
            Built for one campus.<br/>
            <span className="text-[var(--color-content-secondary)]">Designed for the physical world.</span>
          </h2>
        </div>

        <div className="flex flex-col items-center gap-4 mb-20">
          {industries.map((ind, i) => (
            <motion.div key={ind} className="flex flex-col items-center">
              <motion.div
                initial={{ opacity: 0, y: -10 }}
                whileInView={{ opacity: 1, y: 0 }}
                viewport={{ once: true }}
                transition={{ duration: 0.4, delay: i * 0.1 }}
                className={`text-xl font-medium ${i === 0 ? 'text-[var(--color-content-primary)] font-semibold' : 'text-[var(--color-content-secondary)]'}`}
              >
                {ind}
              </motion.div>
              {i < industries.length - 1 && (
                <motion.div
                  initial={{ opacity: 0 }}
                  whileInView={{ opacity: 1 }}
                  viewport={{ once: true }}
                  transition={{ duration: 0.4, delay: i * 0.1 + 0.1 }}
                >
                  <ArrowDown className="w-4 h-4 text-[var(--color-border)] my-2" />
                </motion.div>
              )}
            </motion.div>
          ))}
        </div>

        <motion.div
          initial={{ opacity: 0 }}
          whileInView={{ opacity: 1 }}
          viewport={{ once: true }}
          transition={{ duration: 0.8 }}
          className="max-w-2xl mx-auto text-lg text-[var(--color-content-secondary)]"
        >
          The operating model stays the same: signals, context, decisions, actions, evidence, outcomes, memory.
        </motion.div>

      </div>
    </section>
  );
}
