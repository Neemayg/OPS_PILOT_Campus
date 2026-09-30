"use client";

import { motion } from "framer-motion";

export function AnalyticsSection() {
  const metrics = [
    "TIME TO RESPONSE",
    "TIME TO RESOLUTION",
    "SLA COMPLIANCE",
    "REWORK RATE",
    "REPEAT INCIDENTS",
    "VERIFICATION RATE",
    "ASSET RELIABILITY"
  ];

  return (
    <section className="py-32 bg-[var(--color-surface)] border-t border-[var(--color-border)]">
      <div className="max-w-4xl mx-auto px-4 sm:px-6 lg:px-8 text-center">
        
        <div className="mb-16">
          <h2 className="text-4xl font-semibold text-[var(--color-content-primary)] tracking-tight">
            Measure the operation, not just the ticket.
          </h2>
        </div>

        <div className="flex flex-wrap justify-center gap-4 max-w-2xl mx-auto">
          {metrics.map((metric, i) => (
            <motion.div
              key={i}
              initial={{ opacity: 0, scale: 0.95 }}
              whileInView={{ opacity: 1, scale: 1 }}
              viewport={{ once: true }}
              transition={{ duration: 0.4, delay: i * 0.1 }}
              className="px-4 py-2 bg-[var(--color-soft-surface)] border border-[var(--color-border)] rounded-full text-xs font-mono font-semibold tracking-wider text-[var(--color-content-secondary)]"
            >
              {metric}
            </motion.div>
          ))}
        </div>

      </div>
    </section>
  );
}
