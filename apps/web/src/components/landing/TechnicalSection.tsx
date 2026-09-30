"use client";

import { motion } from "framer-motion";

export function TechnicalSection() {
  const stack = [
    { label: "UNDERSTAND", tech: "Hugging Face Transformers + Gemini" },
    { label: "CONTEXT", tech: "OKF + Operational Context Engine" },
    { label: "DECIDE", tech: "Laya Decision Intelligence" },
    { label: "GOVERN", tech: "Policy Engine" },
    { label: "EXECUTE", tech: "Workflow Engine" },
    { label: "REMEMBER", tech: "Operational Memory" },
  ];

  const frameworks = ["Next.js", "React", "TypeScript", "Tailwind CSS", "FastAPI", "Python", "PostgreSQL", "Rust", "PWA"];

  return (
    <section className="py-32 bg-[var(--color-surface)] border-t border-[var(--color-border)]">
      <div className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
        
        <div className="mb-20 text-center max-w-3xl mx-auto">
          <h2 className="text-4xl font-semibold text-[var(--color-content-primary)] tracking-tight">
            Different responsibilities.<br/>
            <span className="text-[var(--color-content-secondary)]">One operating loop.</span>
          </h2>
        </div>

        <div className="grid grid-cols-1 lg:grid-cols-2 gap-16 items-center">
          
          <div className="space-y-6 border-l border-[var(--color-border)] pl-6">
            {stack.map((item, i) => (
              <motion.div
                key={i}
                initial={{ opacity: 0, x: -10 }}
                whileInView={{ opacity: 1, x: 0 }}
                viewport={{ once: true }}
                transition={{ duration: 0.4, delay: i * 0.1 }}
                className="flex flex-col"
              >
                <span className="text-xs font-mono font-bold tracking-wider text-[var(--color-content-secondary)] mb-1">
                  {item.label}
                </span>
                <span className="text-lg font-medium text-[var(--color-content-primary)]">
                  {item.tech}
                </span>
              </motion.div>
            ))}
          </div>

          <div className="bg-[var(--color-soft-surface)] rounded-2xl p-8 lg:p-12 border border-[var(--color-border)]">
            <h3 className="text-sm font-semibold tracking-widest text-[var(--color-content-secondary)] uppercase mb-8">
              Technical Foundation
            </h3>
            <div className="flex flex-wrap gap-3">
              {frameworks.map((fw, i) => (
                <span key={i} className="px-3 py-1 bg-white border border-[var(--color-border)] rounded-md text-sm font-medium text-[var(--color-content-primary)] shadow-sm">
                  {fw}
                </span>
              ))}
            </div>
            
            <div className="mt-12 pt-8 border-t border-[var(--color-border)] text-center">
              <button className="text-sm font-medium text-[var(--color-brand-green)] hover:text-[var(--color-brand-green-dark)] underline underline-offset-4 decoration-[var(--color-border)] transition-colors">
                View Architecture
              </button>
            </div>
          </div>

        </div>

      </div>
    </section>
  );
}
