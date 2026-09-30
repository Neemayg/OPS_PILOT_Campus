"use client";

import { motion } from "framer-motion";
import { Check, Shield, FileText, Wrench, Settings, BrainCircuit } from "lucide-react";

export function OperationalStory() {
  return (
    <section className="py-32 bg-[var(--color-canvas)] relative">
      <div className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
        
        <div className="text-center max-w-3xl mx-auto mb-24">
          <h2 className="text-4xl font-semibold text-[var(--color-content-primary)] tracking-tight">
            Watch one incident become an outcome.
          </h2>
        </div>

        <div className="grid grid-cols-1 lg:grid-cols-12 gap-8 lg:gap-16">
          
          {/* LEFT: Persistent Identity */}
          <div className="lg:col-span-4 hidden lg:block">
            <div className="sticky top-32 bg-[var(--color-surface)] border border-[var(--color-border)] rounded-xl p-6 shadow-sm">
              <div className="flex items-center justify-between mb-4">
                <span className="text-sm font-mono font-semibold text-[var(--color-content-primary)]">OP-2048</span>
                <span className="inline-flex items-center px-2 py-0.5 rounded text-[10px] font-medium bg-[var(--color-brand-green-soft)] text-[var(--color-brand-green-dark)]">
                  ACTIVE
                </span>
              </div>
              <h3 className="text-base font-semibold text-[var(--color-content-primary)] mb-1">
                AC leaking in Room 204
              </h3>
              <div className="text-sm text-[var(--color-content-secondary)] space-y-1 mb-6">
                <p>Block B · Floor 2</p>
                <p>AC-204</p>
              </div>
              
              <div className="pt-4 border-t border-[var(--color-border)]">
                <div className="flex items-center gap-2 text-xs text-[var(--color-content-secondary)] font-mono">
                  <div className="w-1.5 h-1.5 rounded-full bg-[var(--color-brand-green)]"></div>
                  OpsPilot tracking event...
                </div>
              </div>
            </div>
          </div>

          {/* RIGHT: Evolving Operational State */}
          <div className="lg:col-span-8 space-y-32">
            
            {/* 1. SIGNAL */}
            <StoryBlock 
              label="SIGNAL" 
              title="A human reports a problem."
            >
              <div className="bg-[var(--color-surface)] border border-[var(--color-border)] rounded-lg p-6">
                <p className="text-lg font-medium text-[var(--color-content-primary)] italic mb-6">
                  “AC se paani leak ho raha hai.”
                </p>
                <div className="flex gap-4 text-xs font-mono text-[var(--color-content-secondary)] uppercase tracking-wider">
                  <span>Block B</span>
                  <span>Room 204</span>
                  <span>AC-204</span>
                  <span>HVAC</span>
                </div>
              </div>
            </StoryBlock>

            {/* 2. UNDERSTAND */}
            <StoryBlock 
              label="UNDERSTAND" 
              title="Raw text becomes structured data."
              techLabel="Hugging Face Transformers + Gemini"
            >
              <div className="grid grid-cols-2 gap-4">
                <DataCard label="LOCATION" value="Block B · Room 204" />
                <DataCard label="ASSET" value="AC-204" />
                <DataCard label="ISSUE" value="Water leakage" />
                <DataCard label="CATEGORY" value="HVAC" />
              </div>
              <div className="mt-4 flex justify-between items-center text-xs text-[var(--color-content-secondary)] font-mono">
                <span>LANGUAGE: Hinglish / English</span>
                <span className="text-[var(--color-brand-green)]">Confidence: High</span>
              </div>
            </StoryBlock>

            {/* 3. CONTEXT */}
            <StoryBlock 
              label="CONTEXT" 
              title="The ticket is only one piece of the operation."
              description="OpsPilot reconstructs the operational context around it."
              techLabel="OKF + Operational Context Engine"
            >
              <div className="relative border border-[var(--color-border)] rounded-lg p-6 bg-[var(--color-surface)] overflow-hidden">
                <div className="flex flex-col gap-6 relative z-10">
                  <div className="flex justify-center">
                    <span className="bg-[var(--color-content-primary)] text-white px-3 py-1 rounded text-sm font-medium">OP-2048</span>
                  </div>
                  
                  {/* Lines simulation */}
                  <div className="absolute left-1/2 top-8 bottom-0 w-[1px] bg-[var(--color-border)] -translate-x-1/2 -z-10"></div>
                  
                  <div className="grid grid-cols-2 gap-x-12 gap-y-6">
                    <ContextNode icon={<Settings className="w-4 h-4"/>} title="Asset History" value="AC-204 (Last maintained: 42d ago)" align="right" />
                    <ContextNode icon={<Shield className="w-4 h-4"/>} title="Policy" value="Occupied room SLA: 2 hours" align="left" />
                    <ContextNode icon={<Wrench className="w-4 h-4"/>} title="Team" value="HVAC Maintenance (Available)" align="right" />
                    <ContextNode icon={<FileText className="w-4 h-4"/>} title="SOP" value="Water leakage mitigation protocol" align="left" />
                  </div>
                </div>
              </div>
            </StoryBlock>

            {/* 4. DECIDE */}
            <StoryBlock 
              label="DECIDE" 
              title="Context resolves into a decision."
              techLabel="Laya Decision Intelligence"
            >
              <div className="bg-[var(--color-surface)] border border-[var(--color-brand-green)] rounded-lg p-6 shadow-sm relative overflow-hidden">
                <div className="absolute top-0 right-0 p-4 opacity-10 text-[var(--color-brand-green)]">
                  <BrainCircuit className="w-24 h-24" />
                </div>
                <h4 className="text-xs font-mono font-semibold text-[var(--color-brand-green)] tracking-wider mb-6">OPSPILOT DECISION</h4>
                
                <div className="grid grid-cols-2 gap-6 relative z-10">
                  <div>
                    <span className="text-xs text-[var(--color-content-secondary)] uppercase">Priority</span>
                    <p className="text-lg font-semibold text-[var(--color-error)]">P1</p>
                  </div>
                  <div>
                    <span className="text-xs text-[var(--color-content-secondary)] uppercase">Team</span>
                    <p className="text-base font-semibold text-[var(--color-content-primary)]">HVAC MAINTENANCE</p>
                  </div>
                  <div>
                    <span className="text-xs text-[var(--color-content-secondary)] uppercase">Technician</span>
                    <p className="text-base font-semibold text-[var(--color-content-primary)]">Ravi Kumar</p>
                  </div>
                  <div>
                    <span className="text-xs text-[var(--color-content-secondary)] uppercase">Approval</span>
                    <p className="text-base font-semibold text-[var(--color-warning)]">REQUIRED</p>
                  </div>
                </div>
              </div>
            </StoryBlock>

            {/* 5. GOVERN */}
            <StoryBlock 
              label="GOVERN" 
              title="AI can recommend. Operations decides."
            >
              <div className="border border-[var(--color-border)] bg-[var(--color-surface)] rounded-lg overflow-hidden">
                <div className="bg-[var(--color-soft-surface)] px-4 py-3 border-b border-[var(--color-border)]">
                  <p className="text-xs font-mono font-medium text-[var(--color-content-secondary)]">POLICY CHECK</p>
                </div>
                <div className="p-6">
                  <p className="text-sm font-medium text-[var(--color-content-primary)] mb-4">
                    Occupied-room water leakage requires supervisor approval.
                  </p>
                  <div className="flex items-center gap-3">
                    <div className="bg-green-100 text-green-800 px-3 py-1 rounded text-xs font-bold uppercase tracking-wider flex items-center gap-1">
                      <Check className="w-3 h-3" /> Approved
                    </div>
                    <div className="text-xs font-mono text-[var(--color-content-secondary)]">
                      PRIYA SHARMA · 09:17 AM
                    </div>
                  </div>
                </div>
              </div>
            </StoryBlock>

            {/* 6. ACT */}
            <StoryBlock 
              label="ACT" 
              title="Digital workflows become physical execution."
            >
              <div className="flex flex-col gap-4">
                <div className="bg-[var(--color-surface)] border border-[var(--color-border)] rounded-lg p-5 w-[85%] relative self-start shadow-sm">
                  <div className="text-[10px] text-[var(--color-content-secondary)] uppercase tracking-widest font-mono mb-2">Supervisor View</div>
                  <div className="flex justify-between items-start">
                    <div>
                      <p className="font-semibold text-sm text-[var(--color-content-primary)]">TASK-812</p>
                      <p className="text-xs text-[var(--color-content-secondary)] mt-1">Assigned to: Ravi Kumar</p>
                    </div>
                    <span className="text-[10px] bg-[var(--color-soft-surface)] border border-[var(--color-border)] px-2 py-1 rounded">ASSIGNED</span>
                  </div>
                </div>

                <div className="bg-[var(--color-content-primary)] text-white rounded-xl p-5 w-[85%] self-end shadow-md">
                  <div className="text-[10px] text-gray-400 uppercase tracking-widest font-mono mb-2">Mobile / Technician View</div>
                  <h4 className="font-medium text-sm mb-4">MY WORK</h4>
                  <div className="bg-white/10 rounded border border-white/20 p-4">
                    <p className="font-semibold text-sm">TASK-812</p>
                    <p className="text-xs text-gray-300 mt-1 mb-4">Room 204 · AC-204</p>
                    <button className="w-full bg-white text-black py-2 rounded text-xs font-semibold hover:bg-gray-100 transition-colors">
                      START WORK
                    </button>
                  </div>
                </div>
              </div>
            </StoryBlock>

            {/* 7. EVIDENCE */}
            <StoryBlock 
              label="EVIDENCE" 
              title="The system doesn't stop at 'done'."
              description="Evidence connects digital workflows to physical outcomes."
            >
              <div className="bg-[var(--color-surface)] border border-[var(--color-border)] rounded-lg p-6">
                <div className="flex items-center justify-between mb-6">
                  <span className="text-sm font-semibold text-[var(--color-content-primary)]">EVIDENCE ADDED</span>
                  <span className="text-xs font-mono text-[var(--color-content-secondary)]">10:41 AM</span>
                </div>
                <div className="flex items-center gap-4 p-4 bg-[var(--color-soft-surface)] rounded border border-[var(--color-border)]">
                  <div className="w-16 h-16 bg-[var(--color-border)] rounded overflow-hidden flex-shrink-0">
                    <img src="/ac-drain-evidence.jpg" alt="Drain line cleared" className="w-full h-full object-cover" />
                  </div>
                  <div>
                    <p className="text-sm font-medium text-[var(--color-content-primary)]">Drain line cleared.jpg</p>
                    <p className="text-xs text-[var(--color-content-secondary)] mt-1">Uploaded by Ravi Kumar · AC-204</p>
                  </div>
                </div>
              </div>
            </StoryBlock>

            {/* 8. VERIFY & OUTCOME */}
            <StoryBlock 
              label="VERIFY & OUTCOME" 
              title="Execution becomes evidence. Evidence enables verification."
            >
              <div className="border border-[var(--color-border)] bg-[var(--color-surface)] rounded-lg p-6 relative overflow-hidden">
                <div className="absolute top-0 left-0 w-1 h-full bg-green-500"></div>
                <div className="flex items-center gap-3 mb-6">
                  <div className="w-8 h-8 rounded-full bg-green-100 flex items-center justify-center">
                    <Check className="w-4 h-4 text-green-700" />
                  </div>
                  <h4 className="font-semibold text-lg text-[var(--color-content-primary)]">RESOLUTION CONFIRMED</h4>
                </div>
                <div className="space-y-4">
                  <div className="flex justify-between text-sm border-b border-[var(--color-border)] pb-3">
                    <span className="text-[var(--color-content-secondary)]">Incident</span>
                    <span className="font-medium text-[var(--color-content-primary)]">OP-2048 · AC-204</span>
                  </div>
                  <div className="flex justify-between text-sm border-b border-[var(--color-border)] pb-3">
                    <span className="text-[var(--color-content-secondary)]">Action taken</span>
                    <span className="font-medium text-[var(--color-content-primary)]">Drain line cleared</span>
                  </div>
                  <div className="flex justify-between text-sm">
                    <span className="text-[var(--color-content-secondary)]">Verified by</span>
                    <span className="font-medium text-[var(--color-content-primary)]">Priya Sharma · 10:47 AM</span>
                  </div>
                </div>
              </div>
            </StoryBlock>

          </div>
        </div>
      </div>
    </section>
  );
}

function StoryBlock({ label, title, description, techLabel, children }: any) {
  return (
    <motion.div 
      initial={{ opacity: 0, y: 40 }}
      whileInView={{ opacity: 1, y: 0 }}
      viewport={{ once: true, margin: "-20% 0px" }}
      transition={{ duration: 0.7, ease: [0.16, 1, 0.3, 1] }}
      className="relative"
    >
      <div className="mb-6">
        <div className="flex items-center gap-4 mb-3">
          <span className="text-xs font-mono font-semibold text-[var(--color-brand-green)] tracking-wider">
            {label}
          </span>
          {techLabel && (
            <span className="text-[10px] font-mono bg-[var(--color-soft-surface)] text-[var(--color-content-secondary)] px-2 py-0.5 rounded border border-[var(--color-border)]">
              {techLabel}
            </span>
          )}
        </div>
        <h3 className="text-2xl font-semibold text-[var(--color-content-primary)] tracking-tight">
          {title}
        </h3>
        {description && (
          <p className="text-base text-[var(--color-content-secondary)] mt-2">
            {description}
          </p>
        )}
      </div>
      <div className="pl-4 border-l border-[var(--color-border)] ml-2">
        {children}
      </div>
    </motion.div>
  );
}

function DataCard({ label, value }: { label: string; value: string }) {
  return (
    <div className="bg-[var(--color-soft-surface)] border border-[var(--color-border)] rounded p-4">
      <p className="text-[10px] font-mono text-[var(--color-content-secondary)] mb-1 uppercase tracking-wider">{label}</p>
      <p className="text-sm font-medium text-[var(--color-content-primary)]">{value}</p>
    </div>
  );
}

function ContextNode({ icon, title, value, align }: any) {
  return (
    <div className={`flex flex-col ${align === 'right' ? 'items-end text-right' : 'items-start text-left'}`}>
      <div className="flex items-center gap-2 mb-1">
        {align === 'left' && <span className="text-[var(--color-content-secondary)]">{icon}</span>}
        <span className="text-xs font-mono font-semibold text-[var(--color-content-secondary)]">{title}</span>
        {align === 'right' && <span className="text-[var(--color-content-secondary)]">{icon}</span>}
      </div>
      <div className="text-sm font-medium text-[var(--color-content-primary)] border border-[var(--color-border)] bg-white px-3 py-1.5 rounded-full shadow-sm">
        {value}
      </div>
    </div>
  );
}
