"use client";

import { useEffect, useState } from "react";
import { useRouter } from "next/navigation";
import Link from "next/link";
import { motion, AnimatePresence, MotionConfig } from "framer-motion";
import { Button } from "@/components/ui/button";
import { 
  User, Wrench, CheckCircle2, UserCheck, ShieldAlert, ArrowLeft, Lock, Sparkles, ChevronRight, Activity, Cpu, Network, Mail
} from "lucide-react";
import { AuthApi } from "@/domain/api/client";

const ROLES = [
  { 
    id: "REPORTER", 
    label: "Reporter", 
    desc: "Report an issue, upload details & track real-time resolution status.", 
    icon: User, 
    color: "bg-emerald-500/10 text-emerald-700 border-emerald-200", 
    defaultUser: "ananya.sharma", 
    defaultPass: "1", 
    redirect: "/app/reporter" 
  },
  { 
    id: "TECHNICIAN", 
    label: "Technician", 
    desc: "View assigned tasks, execute SOPs, and submit physical evidence.", 
    icon: Wrench, 
    color: "bg-teal-500/10 text-teal-700 border-teal-200", 
    defaultUser: "dave.miller", 
    defaultPass: "2", 
    redirect: "/app/technician" 
  },
  { 
    id: "TRIAGE_MANAGER", 
    label: "Triage Manager", 
    desc: "Review incoming reports, confirm priority, and dispatch field teams.", 
    icon: UserCheck, 
    color: "bg-amber-500/10 text-amber-700 border-amber-200", 
    defaultUser: "sarah.jenkins", 
    defaultPass: "3", 
    redirect: "/app/manager" 
  },
  { 
    id: "SUPERVISOR", 
    label: "Supervisor", 
    desc: "Inspect evidence integrity, evaluate verification, and close outcomes.", 
    icon: CheckCircle2, 
    color: "bg-purple-500/10 text-purple-700 border-purple-200", 
    defaultUser: "ravi.kumar", 
    defaultPass: "5", 
    redirect: "/app/supervisor" 
  },
  { 
    id: "ADMIN", 
    label: "Admin Command", 
    desc: "Manage users, organization hierarchy, policies, and integrations.", 
    icon: ShieldAlert, 
    color: "bg-rose-500/10 text-rose-700 border-rose-200", 
    defaultUser: "admin.principal", 
    defaultPass: "4", 
    redirect: "/app/admin" 
  },
];

type Step = "AUTH" | "WELCOME" | "ROLE";
type AuthMode = "LOGIN" | "SIGNUP";

export default function LoginPage() {
  const router = useRouter();
  const [step, setStep] = useState<Step>("AUTH");
  const [authMode, setAuthMode] = useState<AuthMode>("SIGNUP");
  
  const [fullName, setFullName] = useState("");
  const [email, setEmail] = useState("");
  const [password, setPassword] = useState("");
  
  const [selectedRole, setSelectedRole] = useState("REPORTER");
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [checkingSession, setCheckingSession] = useState(true);

  const [showGoogleModal, setShowGoogleModal] = useState(false);

  // Auto-restore session if already logged in
  useEffect(() => {
    async function checkExistingSession() {
      if (typeof window !== "undefined") {
        const token = localStorage.getItem("opspilot_session_token");
        if (token) {
          try {
            const user = await AuthApi.getCurrentUser();
            if (user && user.role) {
              const matchedRole = ROLES.find(r => r.id === user.role) || ROLES[0];
              router.push(matchedRole.redirect);
              return;
            }
          } catch {
            localStorage.removeItem("opspilot_session_token");
          }
        }
      }
      setCheckingSession(false);
    }
    checkExistingSession();
  }, [router]);

  const handleAuthSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    if (!email || !password) {
      setError("Please fill in all required fields.");
      return;
    }
    setError(null);
    setStep("WELCOME");
  };

  const handleGoogleAccountSelect = (acc: any) => {
    setEmail(acc.email);
    setFullName(acc.name);
    setShowGoogleModal(false);
    setStep("WELCOME");
  };

  const handleRoleSelect = (roleId: string) => {
    setSelectedRole(roleId);
  };

  const handleFinalizeLogin = async () => {
    setLoading(true);
    setError(null);
    try {
      // In a real app we'd use the provided password.
      // Here we just use the selected role to create a demo session.
      const res = await AuthApi.login(email || "demo@opspilot.internal", selectedRole, "1");
      if (typeof window !== "undefined") {
        localStorage.setItem("opspilot_session_token", res.session_token);
        localStorage.setItem("opspilot_user_role", res.user.role);
        localStorage.setItem("opspilot_user_id", res.user.id);
        localStorage.setItem("opspilot_auth_provider", "CANONICAL_RBAC");
      }

      const matchedRole = ROLES.find(r => r.id === res.user.role) || ROLES.find(r => r.id === selectedRole);
      const targetRoute = matchedRole ? matchedRole.redirect : "/app";
      router.push(targetRoute);
    } catch (e: any) {
      setError(e.message || "Failed to authenticate session.");
      setLoading(false);
    }
  };

  if (checkingSession) {
    return (
      <div className="min-h-screen bg-[#030706] text-white flex flex-col justify-center items-center p-4 font-mono text-sm">
        <div className="flex items-center gap-3 text-[#2dd46b] animate-pulse">
          <span className="inline-flex h-8 w-8 items-center justify-center rounded-md bg-[#2dd46b]/20 text-[#2dd46b] font-bold text-xs">
            OP
          </span>
          Verifying OpsPilot Session...
        </div>
      </div>
    );
  }

  const renderAuth = () => (
    <div className="min-h-screen flex flex-col md:flex-row bg-[#030706]">
      {/* LEFT SIDE - BRANDING */}
      <div className="hidden md:flex md:w-1/2 relative bg-[#05100D] border-r border-[#166534]/20 flex-col p-12 overflow-hidden justify-between">
        
        {/* Top Logo */}
        <Link href="/" className="relative z-10 flex items-center gap-3 w-fit group">
          <div className="relative">
            {/* Glow */}
            <div className="absolute inset-0 bg-[#2dd46b] blur-md opacity-20 group-hover:opacity-40 transition-opacity"></div>
            {/* Icon */}
            <div className="relative h-8 w-8 bg-[#185e41] rounded-lg flex items-center justify-center border border-[#1b6b4a] shadow-inner">
              <svg width="14" height="16" viewBox="0 0 14 16" fill="none" xmlns="http://www.w3.org/2000/svg" className="scale-[0.85]">
                <path d="M7 0L13.0622 3.5V10.5L7 14L0.937822 10.5V3.5L7 0Z" fill="#0A0D0B"/>
              </svg>
            </div>
          </div>
          <span className="font-sans font-bold text-xl text-white tracking-tight">OpsPilot</span>
        </Link>

        {/* Center Marketing */}
        <div className="relative z-10 space-y-6 max-w-lg mt-12">
          <h1 className="text-4xl lg:text-5xl font-bold tracking-tight text-white leading-tight">
            The operating system for the <span className="text-[#2dd46b]">physical world.</span>
          </h1>
          <p className="text-[#888] text-sm lg:text-base leading-relaxed">
            Join thousands of organizations simplifying their campus operations and amplifying their operational impact.
          </p>
        </div>
        
        {/* Floating Pills */}
        <div className="absolute inset-0 pointer-events-none overflow-hidden">
          {/* Subtle green mesh gradient in background */}
          <div className="absolute top-1/2 left-1/2 -translate-x-1/2 -translate-y-1/2 w-96 h-96 bg-[#2dd46b]/10 blur-[100px] rounded-full"></div>
          
          <motion.div initial={{ opacity: 0, y: 10 }} animate={{ opacity: 1, y: 0 }} transition={{ delay: 0.2 }} className="absolute top-[20%] left-[65%] flex items-center gap-2 bg-[#0A0D0B] border border-[#22c55e]/20 px-4 py-2.5 rounded-full shadow-lg text-white text-xs font-medium">
            <Activity className="h-4 w-4 text-[#2dd46b]" /> Live Triage Dashboard
          </motion.div>
          <motion.div initial={{ opacity: 0, y: 10 }} animate={{ opacity: 1, y: 0 }} transition={{ delay: 0.3 }} className="absolute top-[65%] left-[10%] flex items-center gap-2 bg-[#0A0D0B] border border-[#22c55e]/20 px-4 py-2.5 rounded-full shadow-lg text-white text-xs font-medium">
            <Network className="h-4 w-4 text-[#2dd46b]" /> Field Ops Tracking
          </motion.div>
          <motion.div initial={{ opacity: 0, y: 10 }} animate={{ opacity: 1, y: 0 }} transition={{ delay: 0.4 }} className="absolute top-[75%] left-[65%] flex items-center gap-2 bg-[#0A0D0B] border border-[#22c55e]/20 px-4 py-2.5 rounded-full shadow-lg text-white text-xs font-medium">
            <Cpu className="h-4 w-4 text-[#2dd46b]" /> Asset Telemetry
          </motion.div>
          <motion.div initial={{ opacity: 0, y: 10 }} animate={{ opacity: 1, y: 0 }} transition={{ delay: 0.5 }} className="absolute top-[30%] left-[10%] flex items-center gap-2 bg-[#0A0D0B] border border-[#22c55e]/20 px-4 py-2.5 rounded-full shadow-lg text-white text-xs font-medium">
            <Sparkles className="h-4 w-4 text-[#2dd46b]" /> AI Resolution
          </motion.div>
        </div>

        {/* Footer Security Badges */}
        <div className="relative z-10 flex items-center gap-6 mt-12 text-[#666] text-[10px] font-mono tracking-widest uppercase font-semibold">
          <span className="flex items-center gap-1.5"><ShieldAlert className="h-3.5 w-3.5 text-[#2dd46b]" /> Bank-Grade Security</span>
          <span className="flex items-center gap-1.5"><CheckCircle2 className="h-3.5 w-3.5 text-[#2dd46b]" /> Trusted Infrastructure</span>
        </div>
      </div>

      {/* RIGHT SIDE - FORM */}
      <div className="w-full md:w-1/2 flex flex-col items-center justify-center p-6 sm:p-12 bg-[#0A0D0B] relative">
        <Link href="/" className="md:hidden absolute top-6 left-6 text-[#888] hover:text-white flex items-center gap-2 text-xs transition-colors">
          <ArrowLeft className="h-4 w-4" /> Back
        </Link>
        
        <motion.div initial={{ opacity: 0, x: 20 }} animate={{ opacity: 1, x: 0 }} className="w-full max-w-[400px] space-y-6">
          <div className="space-y-2">
            <h2 className="text-3xl font-bold text-white tracking-tight">
              {authMode === "SIGNUP" ? "Create Your Workspace." : "Welcome Back."}
            </h2>
            <p className="text-[#888] text-sm">
              {authMode === "SIGNUP" ? "Get started and experience the future of operations." : "Continue tracking operations and simplifying campus management."}
            </p>
          </div>

          <Button type="button" onClick={() => setShowGoogleModal(true)} className="w-full bg-[#111] hover:bg-[#1a1a1a] text-white py-6 rounded-xl border border-[#333] shadow-sm flex items-center justify-center gap-3 transition-colors font-medium text-sm">
            <svg className="h-4 w-4" viewBox="0 0 24 24">
              <path fill="#4285F4" d="M22.56 12.25c0-.78-.07-1.53-.2-2.25H12v4.26h5.92c-.26 1.37-1.04 2.53-2.21 3.31v2.77h3.57c2.08-1.92 3.28-4.74 3.28-8.09z"/>
              <path fill="#34A853" d="M12 23c2.97 0 5.46-.98 7.28-2.66l-3.57-2.77c-.98.66-2.23 1.06-3.71 1.06-2.86 0-5.29-1.93-6.16-4.53H2.18v2.84C3.99 20.53 7.7 23 12 23z"/>
              <path fill="#FBBC05" d="M5.84 14.09c-.22-.66-.35-1.36-.35-2.09s.13-1.43.35-2.09V7.06H2.18C1.43 8.55 1 10.22 1 12s.43 3.45 1.18 4.94l2.85-2.22.81-.63z"/>
              <path fill="#EA4335" d="M12 5.38c1.62 0 3.06.56 4.21 1.64l3.15-3.15C17.45 2.09 14.97 1 12 1 7.7 1 3.99 3.47 2.18 7.06l3.66 2.84c.87-2.6 3.3-4.52 6.16-4.52z"/>
            </svg>
            Continue with Google
          </Button>

          <div className="flex items-center gap-3 py-2">
            <div className="flex-1 h-[1px] bg-[#222]"></div>
            <span className="text-[#555] text-[10px] font-mono uppercase tracking-widest">Or continue with email</span>
            <div className="flex-1 h-[1px] bg-[#222]"></div>
          </div>

          <form onSubmit={handleAuthSubmit} className="space-y-4">
            {authMode === "SIGNUP" && (
              <div className="space-y-1.5">
                <label className="text-xs font-medium text-[#ccc]">Full Name</label>
                <div className="relative">
                  <User className="absolute left-3.5 top-3.5 h-4 w-4 text-[#666]" />
                  <input
                    type="text"
                    value={fullName}
                    onChange={(e) => setFullName(e.target.value)}
                    placeholder="e.g. Dr. Aditi Sharma"
                    className="w-full bg-[#111] border border-[#333] rounded-xl pl-10 pr-4 py-3 text-sm text-white focus:outline-none focus:border-[#2dd46b] focus:ring-1 focus:ring-[#2dd46b] transition-colors"
                  />
                </div>
              </div>
            )}
            
            <div className="space-y-1.5">
              <label className="text-xs font-medium text-[#ccc]">Email Address</label>
              <div className="relative">
                <Mail className="absolute left-3.5 top-3.5 h-4 w-4 text-[#666]" />
                <input
                  type="email"
                  value={email}
                  onChange={(e) => setEmail(e.target.value)}
                  placeholder="name@organization.edu"
                  className="w-full bg-[#111] border border-[#333] rounded-xl pl-10 pr-4 py-3 text-sm text-white focus:outline-none focus:border-[#2dd46b] focus:ring-1 focus:ring-[#2dd46b] transition-colors"
                  required
                />
              </div>
            </div>

            <div className="space-y-1.5">
              <div className="flex items-center justify-between">
                <label className="text-xs font-medium text-[#ccc]">Password</label>
                {authMode === "LOGIN" && <a href="#" className="text-[10px] text-[#2dd46b] hover:underline">Forgot Password?</a>}
              </div>
              <div className="relative">
                <Lock className="absolute left-3.5 top-3.5 h-4 w-4 text-[#666]" />
                <input
                  type="password"
                  value={password}
                  onChange={(e) => setPassword(e.target.value)}
                  placeholder="••••••••"
                  className="w-full bg-[#111] border border-[#333] rounded-xl pl-10 pr-4 py-3 text-sm text-white focus:outline-none focus:border-[#2dd46b] focus:ring-1 focus:ring-[#2dd46b] transition-colors"
                  required
                />
              </div>
            </div>

            {error && <div className="text-red-400 text-xs">{error}</div>}

            {authMode === "LOGIN" && (
              <div className="flex items-center gap-2 pt-1 pb-2">
                <input type="checkbox" id="remember" className="rounded bg-[#111] border-[#333] accent-[#2dd46b] w-3.5 h-3.5" />
                <label htmlFor="remember" className="text-xs text-[#888]">Remember me for 30 days</label>
              </div>
            )}

            <Button type="submit" className="w-full bg-[#2dd46b] hover:bg-[#22c55e] text-black font-semibold py-6 rounded-xl transition-all shadow-[0_0_20px_rgba(45,212,107,0.1)] hover:shadow-[0_0_30px_rgba(45,212,107,0.2)]">
              {authMode === "SIGNUP" ? "Create Free Account" : "Continue to OpsPilot"}
            </Button>
          </form>

          {authMode === "SIGNUP" && (
            <div className="space-y-2 pt-2">
              <div className="flex items-center gap-2 text-xs text-[#666]">
                <CheckCircle2 className="h-3.5 w-3.5 text-[#2dd46b]" /> Enterprise-grade RBAC security
              </div>
              <div className="flex items-center gap-2 text-xs text-[#666]">
                <CheckCircle2 className="h-3.5 w-3.5 text-[#2dd46b]" /> Asset lifecycle and predictive maintenance
              </div>
              <div className="flex items-center gap-2 text-xs text-[#666]">
                <CheckCircle2 className="h-3.5 w-3.5 text-[#2dd46b]" /> AI-driven operational intelligence
              </div>
            </div>
          )}
          
          <div className="text-center text-xs mt-6 text-[#888]">
            {authMode === "SIGNUP" ? (
              <>Already have an account? <button onClick={() => setAuthMode("LOGIN")} className="text-[#2dd46b] hover:underline font-medium">Log in</button></>
            ) : (
              <>New to OpsPilot? <button onClick={() => setAuthMode("SIGNUP")} className="text-[#2dd46b] hover:underline font-medium">Create Account</button></>
            )}
          </div>
        </motion.div>
      </div>

      {/* Google Modal (Dark Theme Adapted) */}
      {showGoogleModal && (
        <div className="fixed inset-0 z-50 flex items-center justify-center p-4 bg-black/60 backdrop-blur-sm">
          <motion.div initial={{ opacity: 0, scale: 0.95 }} animate={{ opacity: 1, scale: 1 }} className="bg-[#111] rounded-2xl shadow-2xl max-w-sm w-full border border-[#333] overflow-hidden text-white">
            <div className="p-6 border-b border-[#222] flex items-start justify-between">
              <div className="space-y-1">
                <div className="flex items-center gap-2">
                  <svg className="h-5 w-5" viewBox="0 0 24 24">
                    <path fill="#4285F4" d="M22.56 12.25c0-.78-.07-1.53-.2-2.25H12v4.26h5.92c-.26 1.37-1.04 2.53-2.21 3.31v2.77h3.57c2.08-1.92 3.28-4.74 3.28-8.09z"/>
                    <path fill="#34A853" d="M12 23c2.97 0 5.46-.98 7.28-2.66l-3.57-2.77c-.98.66-2.23 1.06-3.71 1.06-2.86 0-5.29-1.93-6.16-4.53H2.18v2.84C3.99 20.53 7.7 23 12 23z"/>
                    <path fill="#FBBC05" d="M5.84 14.09c-.22-.66-.35-1.36-.35-2.09s.13-1.43.35-2.09V7.06H2.18C1.43 8.55 1 10.22 1 12s.43 3.45 1.18 4.94l2.85-2.22.81-.63z"/>
                    <path fill="#EA4335" d="M12 5.38c1.62 0 3.06.56 4.21 1.64l3.15-3.15C17.45 2.09 14.97 1 12 1 7.7 1 3.99 3.47 2.18 7.06l3.66 2.84c.87-2.6 3.3-4.52 6.16-4.52z"/>
                  </svg>
                  <span className="font-semibold text-sm tracking-tight text-white">Sign in with Google</span>
                </div>
                <p className="text-xs text-[#888]">Choose an account to continue</p>
              </div>
              <button onClick={() => setShowGoogleModal(false)} className="text-[#666] hover:text-white transition-colors text-sm p-1">✕</button>
            </div>
            <div className="p-4 space-y-2 max-h-72 overflow-y-auto">
              {[
                { name: "Prof. Ananya Sharma", email: "prof.ananya.sharma@gmail.com", avatarBg: "bg-emerald-600" },
                { name: "Dave Miller", email: "dave.miller.tech@gmail.com", avatarBg: "bg-teal-600" },
                { name: "Sarah Jenkins", email: "sarah.jenkins.ops@gmail.com", avatarBg: "bg-amber-600" }
              ].map((acc) => (
                <div key={acc.email} onClick={() => handleGoogleAccountSelect(acc)} className="flex items-center justify-between p-3 rounded-xl border border-[#222] hover:border-[#2dd46b]/40 hover:bg-[#2dd46b]/5 cursor-pointer transition-all">
                  <div className="flex items-center gap-3">
                    <div className={`w-9 h-9 rounded-full ${acc.avatarBg} text-white flex items-center justify-center font-bold text-xs`}>
                      {acc.name.charAt(0)}
                    </div>
                    <div>
                      <p className="text-xs font-semibold text-white">{acc.name}</p>
                      <p className="text-[11px] text-[#888]">{acc.email}</p>
                    </div>
                  </div>
                </div>
              ))}
            </div>
          </motion.div>
        </div>
      )}
    </div>
  );

  const renderWelcome = () => (
    <div className="min-h-screen flex flex-col items-center justify-center bg-[#05100D] relative overflow-hidden p-6 text-center">
      <div className="absolute top-1/2 left-1/2 -translate-x-1/2 -translate-y-1/2 w-[600px] h-[600px] bg-[#2dd46b]/10 blur-[120px] rounded-full pointer-events-none"></div>
      
      <motion.div initial={{ opacity: 0, scale: 0.95 }} animate={{ opacity: 1, scale: 1 }} className="z-10 flex flex-col items-center space-y-8">
        <div className="w-72 h-36 bg-[#0A0D0B] border border-[#2dd46b]/20 rounded-2xl flex flex-col items-center justify-center shadow-[0_0_50px_rgba(45,212,107,0.1)] relative overflow-hidden">
           <div className="absolute top-3 left-3 flex items-center gap-1.5 text-[#2dd46b] text-[10px] font-mono font-bold tracking-widest uppercase">
             <div className="relative h-5 w-5 bg-[#185e41] rounded flex items-center justify-center border border-[#1b6b4a] shadow-inner">
               <svg width="8" height="10" viewBox="0 0 14 16" fill="none" xmlns="http://www.w3.org/2000/svg">
                 <path d="M7 0L13.0622 3.5V10.5L7 14L0.937822 10.5V3.5L7 0Z" fill="#0A0D0B"/>
               </svg>
             </div>
             OpsPilot
           </div>
           <Sparkles className="absolute top-3 right-3 h-4 w-4 text-[#2dd46b]/60" />
           
           <div className="text-3xl font-bold text-white mt-4 tracking-tight">SECURE</div>
           <div className="text-[10px] text-[#2dd46b] font-mono uppercase tracking-widest mt-1">Workspace Initialized</div>
        </div>

        <div className="space-y-3">
          <h2 className="text-4xl sm:text-5xl font-bold text-white tracking-tight">Welcome to OpsPilot.</h2>
          <p className="text-[#888] text-base">Let's personalize your workspace dashboard.</p>
        </div>

        <Button onClick={() => setStep("ROLE")} className="bg-[#2dd46b] hover:bg-[#22c55e] text-black font-semibold px-10 py-6 rounded-xl transition-all shadow-[0_0_20px_rgba(45,212,107,0.2)] hover:shadow-[0_0_30px_rgba(45,212,107,0.3)] mt-4 flex items-center gap-2">
          Get Started <ChevronRight className="h-4 w-4" />
        </Button>
      </motion.div>
    </div>
  );

  const renderRoleSelection = () => (
    <div className="min-h-screen bg-[#05100D] flex flex-col items-center justify-center relative p-6 sm:p-12">
       <div className="absolute top-1/2 left-1/2 -translate-x-1/2 -translate-y-1/2 w-[800px] h-[800px] bg-[#2dd46b]/5 blur-[150px] rounded-full pointer-events-none"></div>
       
       <motion.div initial={{ opacity: 0, y: 20 }} animate={{ opacity: 1, y: 0 }} className="w-full max-w-4xl z-10 space-y-10">
         <div className="text-center space-y-3">
           <h2 className="text-4xl sm:text-5xl font-bold text-white tracking-tight">What is your role?</h2>
           <p className="text-[#888] text-base">This helps us customize your tools, access levels, and dashboard layout.</p>
         </div>

         <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-5">
            {ROLES.map((role) => {
              const Icon = role.icon;
              const isSelected = selectedRole === role.id;
              return (
                <div 
                  key={role.id} 
                  onClick={() => handleRoleSelect(role.id)}
                  className={`cursor-pointer p-6 rounded-2xl border transition-all duration-200 ${isSelected ? 'bg-[#2dd46b]/10 border-[#2dd46b] shadow-[0_0_30px_rgba(45,212,107,0.15)]' : 'bg-[#0A0D0B] border-[#222] hover:border-[#444]'}`}
                >
                  <div className={`w-12 h-12 rounded-xl flex items-center justify-center mb-5 ${isSelected ? 'bg-[#2dd46b] text-black shadow-lg shadow-[#2dd46b]/20' : 'bg-[#111] border border-[#222] text-[#888]'}`}>
                    <Icon className="h-5 w-5" />
                  </div>
                  <h3 className={`font-semibold text-lg mb-1.5 ${isSelected ? 'text-[#2dd46b]' : 'text-white'}`}>{role.label}</h3>
                  <p className="text-sm text-[#666] leading-relaxed">{role.desc}</p>
                </div>
              )
            })}
         </div>

         <div className="flex items-center justify-between pt-6 border-t border-[#222]">
           <button onClick={() => setStep("WELCOME")} className="text-[#888] hover:text-white text-sm flex items-center gap-2 transition-colors font-medium">
             <ArrowLeft className="h-4 w-4" /> Back
           </button>
           <Button onClick={handleFinalizeLogin} disabled={loading} className="bg-[#2dd46b] hover:bg-[#22c55e] text-black font-semibold px-8 py-5 rounded-xl transition-colors flex items-center gap-2 shadow-[0_0_20px_rgba(45,212,107,0.2)]">
             {loading ? "Authenticating..." : "Continue to Dashboard"} <ChevronRight className="h-4 w-4" />
           </Button>
         </div>
       </motion.div>
    </div>
  );

  return (
    <MotionConfig reducedMotion="user">
      <AnimatePresence mode="wait">
        {step === "AUTH" && <motion.div key="auth" initial={{ opacity: 0 }} animate={{ opacity: 1 }} exit={{ opacity: 0 }}>{renderAuth()}</motion.div>}
        {step === "WELCOME" && <motion.div key="welcome" initial={{ opacity: 0 }} animate={{ opacity: 1 }} exit={{ opacity: 0 }}>{renderWelcome()}</motion.div>}
        {step === "ROLE" && <motion.div key="role" initial={{ opacity: 0 }} animate={{ opacity: 1 }} exit={{ opacity: 0 }}>{renderRoleSelection()}</motion.div>}
      </AnimatePresence>
    </MotionConfig>
  );
}
