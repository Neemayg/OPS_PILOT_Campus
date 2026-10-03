"use client";

import { useState } from "react";
import { useRouter } from "next/navigation";
import Link from "next/link";
import { motion, MotionConfig } from "framer-motion";
import { Card, CardContent } from "@/components/ui/card";
import { Button } from "@/components/ui/button";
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
  UserPlus,
  LogIn,
  Check
} from "lucide-react";
import { AuthApi } from "@/domain/api/client";

const ROLES = [
  { 
    id: "REPORTER", 
    label: "Reporter", 
    desc: "Report an issue, upload details & track real-time resolution status.", 
    icon: User, 
    defaultUser: "ananya.sharma", 
    defaultPass: "1", 
    redirect: "/app/reporter" 
  },
  { 
    id: "TECHNICIAN", 
    label: "Technician", 
    desc: "View assigned tasks, execute SOPs, and submit physical evidence.", 
    icon: Wrench, 
    defaultUser: "dave.miller", 
    defaultPass: "2", 
    redirect: "/app/technician" 
  },
  { 
    id: "TRIAGE_MANAGER", 
    label: "Triage Manager", 
    desc: "Review incoming reports, confirm priority, and dispatch field teams.", 
    icon: UserCheck, 
    defaultUser: "sarah.jenkins", 
    defaultPass: "3", 
    redirect: "/app/manager" 
  },
  { 
    id: "SUPERVISOR", 
    label: "Supervisor", 
    desc: "Inspect evidence integrity, evaluate verification, and close outcomes.", 
    icon: CheckCircle2, 
    defaultUser: "ravi.kumar", 
    defaultPass: "5", 
    redirect: "/app/supervisor" 
  },
  { 
    id: "ADMIN", 
    label: "Admin Command", 
    desc: "Manage users, organization hierarchy, policies, and integrations.", 
    icon: ShieldAlert, 
    defaultUser: "admin.principal", 
    defaultPass: "4", 
    redirect: "/app/admin" 
  },
];

export default function LoginPage() {
  const router = useRouter();
  const [authTab, setAuthTab] = useState<"signin" | "signup">("signin");
  const [selectedRole, setSelectedRole] = useState("REPORTER");
  
  // Sign In state (inputs start blank)
  const [username, setUsername] = useState("");
  const [password, setPassword] = useState("");
  
  // Sign Up state
  const [signupName, setSignupName] = useState("");
  const [signupEmail, setSignupEmail] = useState("");
  const [signupPassword, setSignupPassword] = useState("");
  const [signupRole, setSignupRole] = useState("REPORTER");

  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  // Google Modal state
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

  const handleSignIn = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!username.trim() || !password.trim()) {
      setError("Please enter your username/email and password.");
      return;
    }

    setLoading(true);
    setError(null);

    // Validate password for selected role
    const roleObj = ROLES.find(r => r.id === selectedRole);
    const expectedPass = roleObj?.defaultPass || "1";
    if (password.trim() !== expectedPass) {
      setError(`Invalid password for ${roleObj?.label || selectedRole}.`);
      setLoading(false);
      return;
    }

    try {
      const res = await AuthApi.login(username.trim(), selectedRole, password.trim());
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
      setError(e.message || "Authentication failed. Please verify credentials.");
    } finally {
      setLoading(false);
    }
  };

  const handleSignUp = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!signupName.trim() || !signupEmail.trim() || !signupPassword.trim()) {
      setError("Please fill in your name, email, and password.");
      return;
    }

    setLoading(true);
    setError(null);

    try {
      const res = await AuthApi.register(
        signupName.trim(),
        signupEmail.trim(),
        signupRole,
        "Academic Department",
        signupPassword.trim()
      );

      if (typeof window !== "undefined") {
        localStorage.setItem("opspilot_session_token", res.session_token);
        localStorage.setItem("opspilot_user_role", res.user.role);
        localStorage.setItem("opspilot_user_id", res.user.id);
        localStorage.setItem("opspilot_auth_provider", "SIGNUP_REGISTRATION");
      }

      const matchedRole = ROLES.find(r => r.id === res.user.role) || ROLES.find(r => r.id === signupRole);
      const targetRoute = matchedRole ? matchedRole.redirect : "/app";
      router.push(targetRoute);
    } catch (e: any) {
      setError(e.message || "Failed to create account. Please try again.");
    } finally {
      setLoading(false);
    }
  };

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

  return (
    <MotionConfig reducedMotion="user">
      <div style={{ colorScheme: 'light' }} className="min-h-screen bg-[var(--color-canvas)] text-[var(--color-content-primary)] selection:bg-[var(--color-brand-green)] selection:text-white flex flex-col justify-between p-4 sm:p-6 lg:p-8">
        
        {/* Top Bar Navigation */}
        <div className="max-w-md mx-auto w-full flex justify-between items-center pt-2">
          <Link href="/" className="inline-flex items-center gap-2 text-xs font-mono text-[var(--color-content-secondary)] hover:text-[var(--color-content-primary)] transition-colors">
            <ArrowLeft className="h-4 w-4" />
            Back to Home
          </Link>
          <div className="flex items-center gap-2">
            <span className="inline-flex h-6 w-6 items-center justify-center rounded bg-[var(--color-brand-green-soft)] text-[var(--color-brand-green-dark)] font-bold text-xs">
              OP
            </span>
            <span className="font-semibold text-sm tracking-tight">OpsPilot Gateway</span>
          </div>
        </div>

        {/* Main Auth Form Container */}
        <main className="max-w-md mx-auto w-full my-8">
          <motion.div
            initial={{ opacity: 0, y: 10 }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ duration: 0.4 }}
            className="text-center mb-6 space-y-2"
          >
            <span className="inline-flex items-center gap-1.5 bg-[var(--color-brand-green-soft)] border border-[var(--color-brand-green)]/20 px-3 py-1 rounded-full text-[var(--color-brand-green-dark)] text-xs font-mono font-medium">
              <Shield className="h-3.5 w-3.5" />
              GOVERNED ACCESS CONTROL
            </span>
            <h1 className="text-2xl sm:text-3xl font-bold tracking-tight text-[var(--color-content-primary)]">
              {authTab === "signin" ? "Sign In to OpsPilot" : "Create New Account"}
            </h1>
            <p className="text-xs text-[var(--color-content-secondary)]">
              {authTab === "signin" 
                ? "Enter your credentials or use Google OAuth to access your governed operational dashboard." 
                : "Register a new user profile to participate in physical campus operations."}
            </p>
          </motion.div>

          {/* Tab Switcher */}
          <div className="flex p-1 bg-[var(--color-soft-surface)] border border-[var(--color-border)] rounded-xl mb-6 font-mono text-xs">
            <button
              onClick={() => { setAuthTab("signin"); setError(null); }}
              className={`flex-1 py-2 rounded-lg font-semibold flex items-center justify-center gap-2 transition-all ${
                authTab === "signin"
                  ? "bg-[var(--color-surface)] text-[var(--color-content-primary)] shadow-xs"
                  : "text-[var(--color-content-secondary)] hover:text-[var(--color-content-primary)]"
              }`}
            >
              <LogIn className="h-3.5 w-3.5" />
              Sign In
            </button>
            <button
              onClick={() => { setAuthTab("signup"); setError(null); }}
              className={`flex-1 py-2 rounded-lg font-semibold flex items-center justify-center gap-2 transition-all ${
                authTab === "signup"
                  ? "bg-[var(--color-surface)] text-[var(--color-content-primary)] shadow-xs"
                  : "text-[var(--color-content-secondary)] hover:text-[var(--color-content-primary)]"
              }`}
            >
              <UserPlus className="h-3.5 w-3.5" />
              Sign Up
            </button>
          </div>

          {error && (
            <motion.div
              initial={{ opacity: 0, scale: 0.95 }}
              animate={{ opacity: 1, scale: 1 }}
              className="mb-5 p-3.5 bg-[var(--color-error-surface)] border border-[var(--color-error)]/30 rounded-xl text-[var(--color-error)] text-xs font-mono flex items-center gap-2.5"
            >
              <Lock className="h-4 w-4 shrink-0" />
              <span>{error}</span>
            </motion.div>
          )}

          <Card className="bg-[var(--color-surface)] border border-[var(--color-border)] rounded-2xl shadow-sm p-6">
            {authTab === "signin" ? (
              /* SIGN IN FORM */
              <form onSubmit={handleSignIn} className="space-y-4">
                {/* Google Sign In Button */}
                <div>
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
                    Sign In with Google (Academic Portal)
                  </Button>
                </div>

                <div className="relative flex items-center justify-center my-4">
                  <div className="border-t border-[var(--color-border)] w-full"></div>
                  <span className="bg-[var(--color-surface)] px-2 text-[10px] text-[var(--color-content-muted)] font-mono uppercase">or password sign in</span>
                </div>

                {/* Role Dropdown */}
                <div>
                  <label className="block text-xs font-mono text-[var(--color-content-secondary)] font-medium mb-1 uppercase tracking-wider">
                    OPERATIONAL ROLE
                  </label>
                  <select
                    value={selectedRole}
                    onChange={(e) => setSelectedRole(e.target.value)}
                    className="w-full bg-[var(--color-soft-surface)] border border-[var(--color-border)] rounded-lg px-3 py-2 text-xs font-medium text-[var(--color-content-primary)] focus:outline-none focus:border-[var(--color-brand-green)]"
                  >
                    {ROLES.map((r) => (
                      <option key={r.id} value={r.id}>
                        {r.label} — {r.desc.split('.')[0]}
                      </option>
                    ))}
                  </select>
                </div>

                {/* Username or Email */}
                <div>
                  <label className="block text-xs font-mono text-[var(--color-content-secondary)] font-medium mb-1 uppercase tracking-wider">
                    USERNAME OR EMAIL
                  </label>
                  <input
                    type="text"
                    placeholder="Enter your username or email"
                    value={username}
                    onChange={(e) => setUsername(e.target.value)}
                    className="w-full bg-[var(--color-soft-surface)] border border-[var(--color-border)] rounded-lg px-3.5 py-2 text-xs text-[var(--color-content-primary)] focus:outline-none focus:border-[var(--color-brand-green)] font-mono"
                    required
                  />
                </div>

                {/* Password */}
                <div>
                  <label className="block text-xs font-mono text-[var(--color-content-secondary)] font-medium mb-1 uppercase tracking-wider">
                    PASSWORD
                  </label>
                  <div className="relative">
                    <input
                      type="password"
                      placeholder="Enter your password"
                      value={password}
                      onChange={(e) => setPassword(e.target.value)}
                      className="w-full bg-[var(--color-soft-surface)] border border-[var(--color-border)] rounded-lg pl-9 pr-3.5 py-2 text-xs text-[var(--color-content-primary)] focus:outline-none focus:border-[var(--color-brand-green)] font-mono"
                      required
                    />
                    <KeyRound className="h-3.5 w-3.5 text-[var(--color-content-muted)] absolute left-3 top-2.5" />
                  </div>
                </div>

                <Button
                  type="submit"
                  disabled={loading}
                  className="w-full bg-[var(--color-content-primary)] hover:bg-black text-white font-medium py-2.5 rounded-lg text-xs transition-colors mt-2"
                >
                  {loading ? "Authenticating Session..." : "Sign In"}
                </Button>
              </form>
            ) : (
              /* SIGN UP FORM */
              <form onSubmit={handleSignUp} className="space-y-4">
                <div>
                  <label className="block text-xs font-mono text-[var(--color-content-secondary)] font-medium mb-1 uppercase tracking-wider">
                    FULL NAME *
                  </label>
                  <input
                    type="text"
                    placeholder="e.g. Prof. Ananya Sharma"
                    value={signupName}
                    onChange={(e) => setSignupName(e.target.value)}
                    className="w-full bg-[var(--color-soft-surface)] border border-[var(--color-border)] rounded-lg px-3.5 py-2 text-xs text-[var(--color-content-primary)] focus:outline-none focus:border-[var(--color-brand-green)] font-mono"
                    required
                  />
                </div>

                <div>
                  <label className="block text-xs font-mono text-[var(--color-content-secondary)] font-medium mb-1 uppercase tracking-wider">
                    EMAIL ADDRESS *
                  </label>
                  <input
                    type="email"
                    placeholder="e.g. ananya.sharma@university.edu"
                    value={signupEmail}
                    onChange={(e) => setSignupEmail(e.target.value)}
                    className="w-full bg-[var(--color-soft-surface)] border border-[var(--color-border)] rounded-lg px-3.5 py-2 text-xs text-[var(--color-content-primary)] focus:outline-none focus:border-[var(--color-brand-green)] font-mono"
                    required
                  />
                </div>

                <div>
                  <label className="block text-xs font-mono text-[var(--color-content-secondary)] font-medium mb-1 uppercase tracking-wider">
                    SET PASSWORD *
                  </label>
                  <div className="relative">
                    <input
                      type="password"
                      placeholder="Choose a secure password"
                      value={signupPassword}
                      onChange={(e) => setSignupPassword(e.target.value)}
                      className="w-full bg-[var(--color-soft-surface)] border border-[var(--color-border)] rounded-lg pl-9 pr-3.5 py-2 text-xs text-[var(--color-content-primary)] focus:outline-none focus:border-[var(--color-brand-green)] font-mono"
                      required
                    />
                    <KeyRound className="h-3.5 w-3.5 text-[var(--color-content-muted)] absolute left-3 top-2.5" />
                  </div>
                </div>

                <div>
                  <label className="block text-xs font-mono text-[var(--color-content-secondary)] font-medium mb-1 uppercase tracking-wider">
                    ASSIGN PRIMARY ROLE *
                  </label>
                  <select
                    value={signupRole}
                    onChange={(e) => setSignupRole(e.target.value)}
                    className="w-full bg-[var(--color-soft-surface)] border border-[var(--color-border)] rounded-lg px-3 py-2 text-xs font-medium text-[var(--color-content-primary)] focus:outline-none focus:border-[var(--color-brand-green)]"
                  >
                    {ROLES.map((r) => (
                      <option key={r.id} value={r.id}>
                        {r.label} — {r.desc.split('.')[0]}
                      </option>
                    ))}
                  </select>
                </div>

                <Button
                  type="submit"
                  disabled={loading}
                  className="w-full bg-[var(--color-brand-green)] hover:bg-[var(--color-brand-green-dark)] text-white font-medium py-2.5 rounded-lg text-xs transition-colors mt-2"
                >
                  {loading ? "Creating Profile..." : "Create Account & Sign In"}
                </Button>
              </form>
            )}
          </Card>
        </main>

        {/* Footer */}
        <footer className="text-center text-xs text-[var(--color-content-muted)] py-4 border-t border-[var(--color-border)] max-w-md mx-auto w-full flex justify-between items-center">
          <span>OpsPilot © 2026 Synapse Innovators</span>
          <span className="font-mono text-[10px]">CANONICAL RBAC</span>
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
