"use client";

import { motion } from "framer-motion";
import { Monitor, Smartphone, Terminal } from "lucide-react";

export function ProductSurfaces() {
  return (
    <section className="py-32 bg-[var(--color-canvas)] border-t border-[var(--color-border)]">
      <div className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
        
        <div className="text-center mb-24">
          <h2 className="text-4xl font-semibold text-[var(--color-content-primary)] tracking-tight">
            One operational system.<br/>
            <span className="text-[var(--color-content-secondary)]">Three ways to work.</span>
          </h2>
        </div>

        <div className="grid grid-cols-1 lg:grid-cols-12 gap-8">
          
          {/* Main Web Surface */}
          <motion.div 
            initial={{ opacity: 0, y: 20 }}
            whileInView={{ opacity: 1, y: 0 }}
            viewport={{ once: true }}
            transition={{ duration: 0.6 }}
            className="lg:col-span-8 bg-[var(--color-surface)] border border-[var(--color-border)] rounded-2xl p-8 flex flex-col justify-between"
          >
            <div className="mb-12">
              <div className="flex items-center gap-3 mb-2">
                <Monitor className="w-5 h-5 text-[var(--color-content-primary)]" />
                <h3 className="text-lg font-semibold text-[var(--color-content-primary)]">WEB</h3>
              </div>
              <p className="text-sm text-[var(--color-content-secondary)]">Supervisor operations surface</p>
            </div>
            
            <div className="w-full bg-[var(--color-soft-surface)] rounded-xl border border-[var(--color-border)] p-4 shadow-inner">
              {/* Mock Web Interface */}
              <div className="flex justify-between items-center border-b border-[var(--color-border)] pb-4 mb-4">
                <div className="font-mono text-xs font-semibold">OPSPILOT COMMAND CENTER</div>
                <div className="flex gap-2">
                  <div className="w-2 h-2 rounded-full bg-[var(--color-error)]"></div>
                  <div className="w-2 h-2 rounded-full bg-[var(--color-warning)]"></div>
                  <div className="w-2 h-2 rounded-full bg-[var(--color-brand-green-soft)]"></div>
                </div>
              </div>
              <div className="grid grid-cols-3 gap-4">
                <div className="col-span-1 border border-[var(--color-border)] rounded bg-white p-3 h-32">
                  <div className="w-1/2 h-2 bg-gray-200 rounded mb-2"></div>
                  <div className="w-full h-1 bg-gray-100 rounded mb-1"></div>
                  <div className="w-3/4 h-1 bg-gray-100 rounded"></div>
                </div>
                <div className="col-span-2 border border-[var(--color-border)] rounded bg-white p-3 h-32 flex flex-col justify-between">
                  <div>
                    <div className="w-1/3 h-2 bg-gray-200 rounded mb-4"></div>
                    <div className="flex gap-2">
                      <div className="w-16 h-8 bg-gray-50 rounded border border-gray-100"></div>
                      <div className="w-16 h-8 bg-gray-50 rounded border border-gray-100"></div>
                    </div>
                  </div>
                  <div className="w-full h-1 bg-gray-100 rounded"></div>
                </div>
              </div>
            </div>
          </motion.div>

          <div className="lg:col-span-4 grid grid-cols-1 md:grid-cols-2 lg:grid-cols-1 gap-8">
            
            {/* Mobile Surface */}
            <motion.div 
              initial={{ opacity: 0, x: 20 }}
              whileInView={{ opacity: 1, x: 0 }}
              viewport={{ once: true }}
              transition={{ duration: 0.6, delay: 0.2 }}
              className="bg-[var(--color-content-primary)] text-white rounded-2xl p-8 flex flex-col justify-between"
            >
              <div className="mb-8">
                <div className="flex items-center gap-3 mb-2">
                  <Smartphone className="w-5 h-5" />
                  <h3 className="text-lg font-semibold">MOBILE / PWA</h3>
                </div>
                <p className="text-sm text-gray-400">Technician field experience</p>
              </div>
              
              <div className="w-3/4 mx-auto bg-black rounded-[2rem] border-4 border-gray-800 p-3 h-48 relative overflow-hidden flex flex-col gap-2">
                <div className="w-1/3 h-1 bg-gray-800 mx-auto rounded-full mb-2"></div>
                <div className="w-full h-8 bg-gray-900 rounded-lg"></div>
                <div className="w-full h-12 bg-white/10 rounded-lg mt-auto flex items-center justify-center text-[10px] font-bold tracking-widest">
                  START WORK
                </div>
              </div>
            </motion.div>

            {/* CLI Surface */}
            <motion.div 
              initial={{ opacity: 0, x: 20 }}
              whileInView={{ opacity: 1, x: 0 }}
              viewport={{ once: true }}
              transition={{ duration: 0.6, delay: 0.4 }}
              className="bg-black text-white rounded-2xl p-6 border border-gray-800 flex flex-col justify-between font-mono"
            >
              <div className="mb-6">
                <div className="flex items-center gap-3 mb-2 text-gray-400">
                  <Terminal className="w-4 h-4" />
                  <h3 className="text-sm font-semibold tracking-wider">CLI</h3>
                </div>
                <p className="text-xs text-gray-500 font-sans">Power-user / operator control plane</p>
              </div>
              
              <div className="text-xs text-[var(--color-brand-green-soft)] leading-relaxed opacity-80">
                <span className="text-gray-500">$</span> opspilot replay OP-2048<br/>
                <br/>
                <span className="text-gray-400">09:14</span> SIGNAL_RECEIVED<br/>
                <span className="text-gray-400">09:15</span> CONTEXT_ASSEMBLED<br/>
                <span className="text-gray-400">09:17</span> APPROVED<br/>
                <span className="text-gray-400">09:26</span> WORK_STARTED<br/>
                <span className="text-gray-400">09:47</span> RESOLUTION_CONFIRMED
              </div>
            </motion.div>

          </div>

        </div>

      </div>
    </section>
  );
}
