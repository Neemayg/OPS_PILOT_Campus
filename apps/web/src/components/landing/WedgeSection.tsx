"use client";

import { motion } from "framer-motion";
import { ArrowRight } from "lucide-react";

export function WedgeSection() {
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
    <section className="py-32 px-4 sm:px-6 lg:px-8 bg-[var(--color-surface)] border-t border-[var(--color-border)]">
      <div className="max-w-4xl mx-auto text-center space-y-16">
        
        <div className="space-y-6">
          <h2 className="text-4xl font-semibold text-[var(--color-content-primary)] tracking-tight">
            We start where operational complexity is everywhere.
          </h2>
          <p className="text-xl text-[var(--color-content-secondary)] leading-relaxed max-w-3xl mx-auto">
            A campus is a miniature physical-world operating environment: buildings, rooms, assets, people, maintenance, vendors, safety, SLAs, and constant frontline signals.
          </p>
        </div>

        <div className="flex flex-wrap justify-center items-center gap-y-4 gap-x-3 text-lg font-medium text-[var(--color-content-secondary)]">
          {industries.map((industry, i) => (
            <motion.div
              key={industry}
              initial={{ opacity: 0, y: 10 }}
              whileInView={{ opacity: 1, y: 0 }}
              viewport={{ once: true }}
              transition={{ duration: 0.5, delay: i * 0.15 }}
              className="flex items-center"
            >
              <span className={i === 0 ? "text-[var(--color-content-primary)] font-semibold" : ""}>
                {industry}
              </span>
              {i < industries.length - 1 && (
                <ArrowRight className="mx-3 h-4 w-4 text-[var(--color-border)]" />
              )}
            </motion.div>
          ))}
        </div>

        <motion.div 
          initial={{ opacity: 0 }}
          whileInView={{ opacity: 1 }}
          viewport={{ once: true }}
          transition={{ duration: 0.8, delay: 0.6 }}
          className="pt-12"
        >
          <p className="text-2xl font-medium text-[var(--color-content-primary)]">
            Campus is our laboratory.<br/>
            <span className="text-[var(--color-content-secondary)]">The physical world is the market.</span>
          </p>
        </motion.div>
        
      </div>
    </section>
  );
}
