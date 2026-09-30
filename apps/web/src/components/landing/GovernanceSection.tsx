"use client";

import { motion } from "framer-motion";

export function GovernanceSection() {
  const principles = [
    {
      title: "TRACEABLE",
      description: "Important actions leave events."
    },
    {
      title: "GOVERNED",
      description: "Policies constrain consequential workflows."
    },
    {
      title: "HUMAN-CONTROLLED",
      description: "People can approve, reject, override, or request rework."
    },
    {
      title: "EVIDENCE-BACKED",
      description: "Completion is not resolution until verification."
    }
  ];

  return (
    <section className="py-32 bg-[var(--color-surface)] border-t border-[var(--color-border)]">
      <div className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
        
        <div className="mb-20">
          <h2 className="text-4xl font-semibold text-[var(--color-content-primary)] tracking-tight">
            Intelligence without losing control.
          </h2>
        </div>

        <div className="grid grid-cols-1 md:grid-cols-2 gap-16">
          <div className="grid grid-cols-1 sm:grid-cols-2 gap-8">
            {principles.map((p, i) => (
              <motion.div
                key={i}
                initial={{ opacity: 0, y: 10 }}
                whileInView={{ opacity: 1, y: 0 }}
                viewport={{ once: true }}
                transition={{ duration: 0.5, delay: i * 0.1 }}
                className="border-t-2 border-[var(--color-content-primary)] pt-4"
              >
                <h4 className="text-xs font-mono font-bold tracking-wider text-[var(--color-content-primary)] mb-2">
                  {p.title}
                </h4>
                <p className="text-sm text-[var(--color-content-secondary)] leading-relaxed">
                  {p.description}
                </p>
              </motion.div>
            ))}
          </div>

          <div className="flex flex-col justify-center gap-4 text-xs font-mono font-medium text-[var(--color-content-secondary)]">
            <SequenceItem text="UNDERSTAND" />
            <SequenceItem text="DECIDE" />
            <SequenceItem text="POLICY" highlight />
            <SequenceItem text="HUMAN APPROVAL" highlight />
            <SequenceItem text="EXECUTE" />
            <SequenceItem text="EVIDENCE" />
            <SequenceItem text="VERIFY" highlight />
          </div>
        </div>

      </div>
    </section>
  );
}

function SequenceItem({ text, highlight = false }: { text: string; highlight?: boolean }) {
  return (
    <div className={`px-4 py-2 border ${highlight ? 'border-[var(--color-content-primary)] text-[var(--color-content-primary)] bg-[var(--color-soft-surface)]' : 'border-[var(--color-border)]'} rounded max-w-xs text-center`}>
      {text}
    </div>
  );
}
