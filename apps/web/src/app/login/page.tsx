"use client";

import { useEffect, useState } from "react";
import { useRouter } from "next/navigation";
import Link from "next/link";
import { motion, MotionConfig } from "framer-motion";
import { Card, CardContent } from "@/components/ui/card";
import { Button } from "@/components/ui/button";
import { Badge } from "@/components/ui/badge";
import { 
  Shield, 
  User, 
  Wrench, 
  CheckCircle2, 
  UserCheck, 
  ShieldAlert, 
  ArrowLeft, 
  Lock, 
  KeyRound,
  Sparkles,
  Check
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

export default function LoginPage() {
  const router = useRouter();
  const [selectedRole, setSelectedRole] = useState("REPORTER");
  const [username, setUsername] = useState("ananya.sharma");
  const [password, setPassword] = useState("1");
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [checkingSession, setCheckingSession] = useState(true);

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

  const handleRoleSelect = (roleId: string) => {
    setSelectedRole(roleId);
    const roleObj = ROLES.find(r => r.id === roleId);
    if (roleObj) {
      setUsername(roleObj.defaultUser);
      setPassword(roleObj.defaultPass);
    }
  };

  const handleLogin = async (e?: React.FormEvent) => {
    if (e) e.preventDefault();
    setLoading(true);
    setError(null);

    // Strict frontend password check per role
    const roleObj = ROLES.find(r => r.id === selectedRole);
    const expectedPass = roleObj?.defaultPass || "1";
    if (password.trim() !== expectedPass) {
      setError(`Invalid password for ${roleObj?.label || selectedRole}. Required demo password is "${expectedPass}".`);
      setLoading(false);
      return;
    }

    try {
      const res = await AuthApi.login(username, selectedRole, password);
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
      setError(e.message || "Failed to authenticate session. Please check your credentials.");
    } finally {
      setLoading(false);
    }
  };

  const [showGoogleModal, setShowGoogleModal] = useState(false);
  const [customGoogleEmail, setCustomGoogleEmail] = useState("");

  const GOOGLE_ACCOUNTS = [
    {
      name: "Prof. Ananya Sharma",
      email: "prof.ananya.sharma@gmail.com",
      role: "REPORTER",
      pass: "1",
      avatarBg: "bg-emerald-600",
      roleLabel: "Academic Reporter",
      redirect: "/app/reporter"
    },
    {
      name: "Dave Miller",
      email: "dave.miller.tech@gmail.com",
      role: "TECHNICIAN",
      pass: "2",
      avatarBg: "bg-teal-600",
      roleLabel: "Senior Technician",
      redirect: "/app/technician"
    },
    {
      name: "Sarah Jenkins",
      email: "sarah.jenkins.ops@gmail.com",
      role: "TRIAGE_MANAGER",
      pass: "3",
      avatarBg: "bg-amber-600",
      roleLabel: "Triage Manager",
      redirect: "/app/manager"
    }
  ];

  const handleGoogleAccountSelect = async (account: typeof GOOGLE_ACCOUNTS[0]) => {
    setLoading(true);
    setError(null);
    setShowGoogleModal(false);

    try {
      const res = await AuthApi.login(account.email, account.role, account.pass);
      if (typeof window !== "undefined") {
        localStorage.setItem("opspilot_session_token", res.session_token);
        localStorage.setItem("opspilot_user_role", res.user.role);
        localStorage.setItem("opspilot_user_id", res.user.id);
        localStorage.setItem("opspilot_auth_provider", "GOOGLE_OAUTH");
        localStorage.setItem("opspilot_google_email", account.email);
      }
      router.push(account.redirect);
    } catch (e: any) {
      setError(e.message || "Failed Google OAuth authentication.");
    } finally {
      setLoading(false);
    }
  };

  const handleCustomGoogleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!customGoogleEmail.trim()) return;

    setLoading(true);
    setError(null);
    setShowGoogleModal(false);

    try {
      const email = customGoogleEmail.trim();
      const res = await AuthApi.login(email, "REPORTER", "1");
      if (typeof window !== "undefined") {
        localStorage.setItem("opspilot_session_token", res.session_token);
        localStorage.setItem("opspilot_user_role", res.user.role);
        localStorage.setItem("opspilot_user_id", res.user.id);
        localStorage.setItem("opspilot_auth_provider", "GOOGLE_OAUTH");
        localStorage.setItem("opspilot_google_email", email);
      }
      router.push("/app/reporter");
    } catch (e: any) {
      setError(e.message || "Failed custom Google OAuth authentication.");
    } finally {
      setLoading(false);
    }
  };

  if (checkingSession) {
    return (
      <div className="min-h-screen bg-[var(--color-canvas)] text-[var(--color-content-primary)] flex flex-col justify-center items-center p-4 font-mono text-sm">
        <div className="flex items-center gap-3 text-[var(--color-brand-green-dark)] animate-pulse">
          <span className="inline-flex h-8 w-8 items-center justify-center rounded-md bg-[var(--color-brand-green-soft)] text-[var(--color-brand-green-dark)] font-bold text-xs">
            OP
          </span>
          Verifying OpsPilot Session...
        </div>
      </div>
    );
  }

  return (
    <MotionConfig reducedMotion="user">
      <div style={{ colorScheme: 'light' }} className="min-h-screen bg-[var(--color-canvas)] text-[var(--color-content-primary)] selection:bg-[var(--color-brand-green)] selection:text-white flex flex-col justify-between p-4 sm:p-6 lg:p-8">
        
        {/* Top Bar */}
        <div className="max-w-5xl mx-auto w-full flex justify-between items-center pt-2">
          <Link 
            href="/" 
            className="inline-flex items-center gap-2 text-xs font-mono text-[var(--color-content-secondary)] hover:text-[var(--color-content-primary)] transition-colors"
          >
            <ArrowLeft className="h-3.5 w-3.5" />
            Back to OpsPilot Landing Page
          </Link>
          <div className="flex items-center gap-2">
            <span className="inline-flex h-6 w-6 items-center justify-center rounded bg-[var(--color-brand-green-soft)] text-[var(--color-brand-green-dark)] text-xs font-bold">
              OP
            </span>
            <span className="text-xs font-mono font-medium text-[var(--color-content-secondary)]">CampusOps Gateway</span>
          </div>
        </div>

        {/* Main Content Box */}
        <main className="max-w-4xl mx-auto w-full my-auto py-8">
          <motion.div
            initial={{ opacity: 0, y: 15 }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ duration: 0.5 }}
            className="text-center mb-8 space-y-3"
          >
            <span className="inline-flex items-center gap-2 bg-[var(--color-brand-green-soft)] border border-[var(--color-brand-green)]/20 px-3 py-1 rounded-full text-[var(--color-brand-green-dark)] text-xs font-mono font-medium">
              <Shield className="h-3.5 w-3.5" />
              GOVERNED ROLE-BASED ACCESS CONTROL
            </span>
            <h1 className="text-3xl sm:text-4xl font-semibold tracking-tight text-[var(--color-content-primary)]">
              Welcome to OpsPilot
            </h1>
            <p className="text-sm text-[var(--color-content-secondary)] max-w-lg mx-auto">
              Select your operational role to access your dedicated governed workflow dashboard.
            </p>
          </motion.div>

          {error && (
            <motion.div
              initial={{ opacity: 0, scale: 0.95 }}
              animate={{ opacity: 1, scale: 1 }}
              className="mb-6 p-4 bg-[var(--color-error-surface)] border border-[var(--color-error)]/30 rounded-xl text-[var(--color-error)] text-xs font-mono flex items-center gap-3"
            >
              <Lock className="h-4 w-4 shrink-0" />
              <span>{error}</span>
            </motion.div>
          )}

          {/* Role Cards Grid */}
          <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-4 mb-8">
            {ROLES.map((role) => {
              const Icon = role.icon;
              const isSelected = selectedRole === role.id;
              return (
                <motion.div
                  key={role.id}
                  whileHover={{ y: -2 }}
                  transition={{ duration: 0.2 }}
                >
                  <Card
                    onClick={() => handleRoleSelect(role.id)}
                    className={`cursor-pointer transition-all duration-200 bg-[var(--color-surface)] border shadow-sm rounded-xl p-5 ${
                      isSelected 
                        ? "border-[var(--color-brand-green)] ring-2 ring-[var(--color-brand-green)]/20 bg-[var(--color-brand-green-soft)]/30" 
                        : "border-[var(--color-border)] hover:border-[var(--color-brand-green)]/40"
                    }`}
                  >
                    <CardContent className="p-0 space-y-3">
                      <div className="flex items-center justify-between">
                        <div className={`p-2 rounded-lg border ${role.color}`}>
                          <Icon className="h-4 w-4" />
                        </div>
                        {isSelected ? (
                          <Badge className="bg-[var(--color-brand-green-dark)] text-white text-[10px] font-mono flex items-center gap-1">
                            <Check className="h-3 w-3" /> ACTIVE
                          </Badge>
                        ) : (
                          <span className="text-[10px] font-mono text-[var(--color-content-muted)]">
                            PWD: <strong className="text-[var(--color-content-primary)]">{role.defaultPass}</strong>
                          </span>
                        )}
                      </div>

                      <div>
                        <h3 className="font-semibold text-[var(--color-content-primary)] text-sm tracking-tight">{role.label}</h3>
                        <p className="text-xs text-[var(--color-content-secondary)] leading-relaxed mt-1">{role.desc}</p>
                      </div>
                    </CardContent>
                  </Card>
                </motion.div>
              );
            })}
          </div>

          {/* Login Form Box */}
          <motion.div
            initial={{ opacity: 0, y: 10 }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ duration: 0.5, delay: 0.2 }}
          >
            <Card className="bg-[var(--color-surface)] border border-[var(--color-border)] rounded-2xl shadow-sm p-6 sm:p-8">
              <form onSubmit={handleLogin} className="space-y-5">
                {selectedRole === "REPORTER" && (
                  <div className="pb-4 border-b border-[var(--color-border)] space-y-2">
                    <Button
                      type="button"
                      onClick={() => setShowGoogleModal(true)}
                      className="w-full bg-[var(--color-surface)] hover:bg-[var(--color-soft-surface)] text-[var(--color-content-primary)] border border-[var(--color-border)] flex items-center justify-center gap-2 py-2.5 rounded-lg text-xs font-medium transition-colors"
                    >
                      <svg className="h-4 w-4" viewBox="0 0 24 24">
                        <path fill="#4285F4" d="M22.56 12.25c0-.78-.07-1.53-.2-2.25H12v4.26h5.92c-.26 1.37-1.04 2.53-2.21 3.31v2.77h3.57c2.08-1.92 3.28-4.74 3.28-8.09z"/>
                        <path fill="#34A853" d="M12 23c2.97 0 5.46-.98 7.28-2.66l-3.57-2.77c-.98.66-2.23 1.06-3.71 1.06-2.86 0-5.29-1.93-6.16-4.53H2.18v2.84C3.99 20.53 7.7 23 12 23z"/>
                        <path fill="#FBBC05" d="M5.84 14.09c-.22-.66-.35-1.36-.35-2.09s.13-1.43.35-2.09V7.06H2.18C1.43 8.55 1 10.22 1 12s.43 3.45 1.18 4.94l2.85-2.22.81-.63z"/>
                        <path fill="#EA4335" d="M12 5.38c1.62 0 3.06.56 4.21 1.64l3.15-3.15C17.45 2.09 14.97 1 12 1 7.7 1 3.99 3.47 2.18 7.06l3.66 2.84c.87-2.6 3.3-4.52 6.16-4.52z"/>
                      </svg>
                      Continue with Google (Academic Portal)
                    </Button>
                    <p className="text-[10px] text-[var(--color-content-muted)] text-center font-mono">
                      OAuth identity boundary ready. Click to select your Google Account.
                    </p>
                  </div>
                )}

                <div className="grid grid-cols-1 sm:grid-cols-2 gap-5">
                  <div>
                    <label className="block text-xs font-mono text-[var(--color-content-secondary)] font-medium mb-1.5 uppercase tracking-wider">
                      USERNAME OR EMAIL
                    </label>
                    <input
                      type="text"
                      value={username}
                      onChange={(e) => setUsername(e.target.value)}
                      className="w-full bg-[var(--color-soft-surface)] border border-[var(--color-border)] rounded-lg px-3.5 py-2.5 text-sm text-[var(--color-content-primary)] focus:outline-none focus:border-[var(--color-brand-green)] focus:ring-1 focus:ring-[var(--color-brand-green)] font-mono transition-colors"
                      required
                    />
                  </div>
                  <div>
                    <label className="block text-xs font-mono text-[var(--color-content-secondary)] font-medium mb-1.5 uppercase tracking-wider flex justify-between">
                      <span>PASSWORD</span>
                      <span className="text-[var(--color-brand-green-dark)] font-semibold">Demo Password: {ROLES.find(r => r.id === selectedRole)?.defaultPass}</span>
                    </label>
                    <div className="relative">
                      <input
                        type="password"
                        value={password}
                        onChange={(e) => setPassword(e.target.value)}
                        className="w-full bg-[var(--color-soft-surface)] border border-[var(--color-border)] rounded-lg pl-9 pr-3.5 py-2.5 text-sm text-[var(--color-content-primary)] focus:outline-none focus:border-[var(--color-brand-green)] focus:ring-1 focus:ring-[var(--color-brand-green)] font-mono transition-colors"
                        required
                      />
                      <KeyRound className="h-4 w-4 text-[var(--color-content-muted)] absolute left-3 top-3" />
                    </div>
                  </div>
                </div>

                <Button
                  type="submit"
                  disabled={loading}
                  className="w-full bg-[var(--color-content-primary)] hover:bg-black text-white font-medium py-3 rounded-lg text-sm transition-colors shadow-sm"
                >
                  {loading ? "Authenticating Session..." : `Sign In as ${ROLES.find(r => r.id === selectedRole)?.label}`}
                </Button>
              </form>
            </Card>
          </motion.div>
        </main>

        {/* Footer */}
        <footer className="text-center text-xs text-[var(--color-content-muted)] py-4 border-t border-[var(--color-border)] max-w-5xl mx-auto w-full flex flex-col sm:flex-row justify-between items-center gap-2">
          <span>OpsPilot © 2026 Synapse Innovators. Operational Intelligence & Execution.</span>
          <span className="font-mono text-[10px]">AUTH MODE: CANONICAL RBAC</span>
        </footer>

        {/* Google OAuth Account Picker Modal */}
        {showGoogleModal && (
          <div className="fixed inset-0 z-50 flex items-center justify-center p-4 bg-black/40 backdrop-blur-xs">
            <motion.div
              initial={{ opacity: 0, scale: 0.95 }}
              animate={{ opacity: 1, scale: 1 }}
              className="bg-white rounded-2xl shadow-xl max-w-md w-full border border-gray-200 overflow-hidden text-gray-900"
            >
              {/* Modal Header */}
              <div className="p-6 border-b border-gray-100 flex items-start justify-between">
                <div className="space-y-1">
                  <div className="flex items-center gap-2">
                    <svg className="h-5 w-5" viewBox="0 0 24 24">
                      <path fill="#4285F4" d="M22.56 12.25c0-.78-.07-1.53-.2-2.25H12v4.26h5.92c-.26 1.37-1.04 2.53-2.21 3.31v2.77h3.57c2.08-1.92 3.28-4.74 3.28-8.09z"/>
                      <path fill="#34A853" d="M12 23c2.97 0 5.46-.98 7.28-2.66l-3.57-2.77c-.98.66-2.23 1.06-3.71 1.06-2.86 0-5.29-1.93-6.16-4.53H2.18v2.84C3.99 20.53 7.7 23 12 23z"/>
                      <path fill="#FBBC05" d="M5.84 14.09c-.22-.66-.35-1.36-.35-2.09s.13-1.43.35-2.09V7.06H2.18C1.43 8.55 1 10.22 1 12s.43 3.45 1.18 4.94l2.85-2.22.81-.63z"/>
                      <path fill="#EA4335" d="M12 5.38c1.62 0 3.06.56 4.21 1.64l3.15-3.15C17.45 2.09 14.97 1 12 1 7.7 1 3.99 3.47 2.18 7.06l3.66 2.84c.87-2.6 3.3-4.52 6.16-4.52z"/>
                    </svg>
                    <span className="font-semibold text-sm tracking-tight text-gray-800">Sign in with Google</span>
                  </div>
                  <p className="text-xs text-gray-500">Choose an account to continue to <strong className="text-gray-900">OpsPilot Academic Portal</strong></p>
                </div>
                <button
                  onClick={() => setShowGoogleModal(false)}
                  className="text-gray-400 hover:text-gray-600 text-sm p-1 rounded-md"
                >
                  ✕
                </button>
              </div>

              {/* Account List */}
              <div className="p-4 space-y-2 max-h-72 overflow-y-auto">
                {GOOGLE_ACCOUNTS.map((acc) => (
                  <div
                    key={acc.email}
                    onClick={() => handleGoogleAccountSelect(acc)}
                    className="flex items-center justify-between p-3 rounded-xl border border-gray-100 hover:border-blue-500/40 hover:bg-blue-50/50 cursor-pointer transition-all"
                  >
                    <div className="flex items-center gap-3">
                      <div className={`w-9 h-9 rounded-full ${acc.avatarBg} text-white flex items-center justify-center font-bold text-xs`}>
                        {acc.name.charAt(0)}
                      </div>
                      <div>
                        <p className="text-xs font-semibold text-gray-900">{acc.name}</p>
                        <p className="text-[11px] text-gray-500">{acc.email}</p>
                      </div>
                    </div>
                    <span className="text-[10px] font-mono px-2 py-0.5 rounded bg-gray-100 text-gray-700 font-medium">
                      {acc.roleLabel}
                    </span>
                  </div>
                ))}
              </div>

              {/* Custom Google Email Form */}
              <div className="p-4 bg-gray-50 border-t border-gray-100 space-y-3">
                <p className="text-[11px] text-gray-500 font-medium">Use a custom Google / Gmail account:</p>
                <form onSubmit={handleCustomGoogleSubmit} className="flex gap-2">
                  <input
                    type="email"
                    placeholder="name@gmail.com"
                    value={customGoogleEmail}
                    onChange={(e) => setCustomGoogleEmail(e.target.value)}
                    className="flex-1 bg-white border border-gray-300 rounded-lg px-3 py-2 text-xs text-gray-900 focus:outline-none focus:border-blue-500 font-mono"
                  />
                  <button
                    type="submit"
                    className="bg-blue-600 hover:bg-blue-700 text-white font-medium px-4 py-2 rounded-lg text-xs transition-colors"
                  >
                    Sign In
                  </button>
                </form>
              </div>
            </motion.div>
          </div>
        )}

      </div>
    </MotionConfig>
  );
}
