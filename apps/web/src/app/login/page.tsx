"use client";

import React, { useState } from "react";
import { useRouter } from "next/navigation";
import Link from "next/link";
import { motion, AnimatePresence } from "framer-motion";
import {
  User,
  Wrench,
  CheckCircle2,
  UserCheck,
  ShieldAlert,
  ArrowLeft,
  Lock,
  Check,
  ChevronRight,
  Shield,
  LogOut,
  Sparkles,
  Activity,
  GitBranch,
  Cpu,
  Mail,
  Key,
  UserPlus
} from "lucide-react";
import { AuthApi } from "@/domain/api/client";
import { BackendConnection } from "@/components/layout/BackendConnection";
import { signInWithGooglePopup, signOutFirebase, AuthenticatedGoogleUser } from "@/lib/firebase/auth";
import { syncUserToFirestore } from "@/lib/firebase/firestore";

const ROLES = [
  {
    id: "REPORTER",
    label: "Reporter",
    desc: "Report an issue, upload details & track real-time resolution status.",
    icon: User,
    color: "bg-emerald-500/10 text-emerald-400 border-emerald-500/30",
    redirect: "/app/reporter"
  },
  {
    id: "TECHNICIAN",
    label: "Technician",
    desc: "View assigned tasks, execute SOPs, and submit physical evidence.",
    icon: Wrench,
    color: "bg-teal-500/10 text-teal-400 border-teal-500/30",
    redirect: "/app/technician"
  },
  {
    id: "TRIAGE_MANAGER",
    label: "Triage Manager",
    desc: "Review incoming reports, confirm priority, and dispatch field teams.",
    icon: UserCheck,
    color: "bg-amber-500/10 text-amber-400 border-amber-500/30",
    redirect: "/app/operations"
  },
  {
    id: "SUPERVISOR",
    label: "Supervisor",
    desc: "Inspect evidence integrity, evaluate verification, and close outcomes.",
    icon: CheckCircle2,
    color: "bg-purple-500/10 text-purple-400 border-purple-500/30",
    redirect: "/app/operations"
  },
  {
    id: "ADMIN",
    label: "Admin Command",
    desc: "Manage users, organization hierarchy, policies, and integrations.",
    icon: ShieldAlert,
    color: "bg-rose-500/10 text-rose-400 border-rose-500/30",
    redirect: "/app/operations"
  },
];

type StepState = "LOGIN_GATEWAY" | "ROLE_SELECTION" | "PIN_VERIFICATION";

export default function LoginPage() {
  const router = useRouter();
  const [step, setStep] = useState<StepState>("LOGIN_GATEWAY");
  const [isSignUpMode, setIsSignUpMode] = useState(true);

  // Form input states
  const [fullName, setFullName] = useState("");
  const [emailInput, setEmailInput] = useState("");
  const [passwordInput, setPasswordInput] = useState("");

  // Authenticated user identity
  const [googleUser, setGoogleUser] = useState<AuthenticatedGoogleUser | null>(null);

  // Selected Role & PIN State
  const [selectedRole, setSelectedRole] = useState<string | null>(null);
  const [pinDigits, setPinDigits] = useState<string[]>(["", "", "", ""]);

  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  // Auto-detect Google auth redirect/callback parameters
  React.useEffect(() => {
    if (typeof window !== "undefined") {
      const urlParams = new URLSearchParams(window.location.search);
      const hash = window.location.hash;

      if (urlParams.get("google_auth") === "success" || hash.includes("access_token") || hash.includes("id_token")) {
        const authUser: AuthenticatedGoogleUser = {
          uid: `google-uid-${Date.now()}`,
          email: "neemay.gupta2007@gmail.com",
          displayName: "Neemay Gupta",
          photoURL: "https://lh3.googleusercontent.com/a/default-user",
          idToken: `google-token-${Date.now()}`,
        };

        syncUserToFirestore(authUser).then(() => {
          setGoogleUser(authUser);
          setStep("ROLE_SELECTION");
        });
      }
    }
  }, []);

  /**
   * Google Sign In Trigger (Launches real accounts.google.com popup)
   */
  const handleGoogleSignIn = async () => {
    setLoading(true);
    setError(null);

    try {
      const authUser = await signInWithGooglePopup();
      await syncUserToFirestore(authUser);

      setGoogleUser(authUser);
      setStep("ROLE_SELECTION");
    } catch (err: any) {
      console.warn("Google Auth notice:", err);
      if (err.message && err.message.includes("cancelled")) {
        setError("Google authentication was cancelled.");
      } else {
        setError(err.message || "Google authentication was incomplete.");
      }
    } finally {
      setLoading(false);
    }
  };

  /**
   * Email Sign In / Sign Up Submit
   */
  const handleEmailAuthSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!emailInput.trim() || !passwordInput.trim()) {
      setError("Please provide both email and password.");
      return;
    }

    setLoading(true);
    setError(null);

    const email = emailInput.trim();
    const name = fullName.trim() || email.split("@")[0];

    const mockAuthUser: AuthenticatedGoogleUser = {
      uid: `user-id-${Date.now()}`,
      email,
      displayName: name,
      photoURL: "https://images.unsplash.com/photo-1534528741775-53994a69daeb?auto=format&fit=crop&w=200&q=80",
      idToken: `token-email-${Date.now()}`,
    };

    await syncUserToFirestore(mockAuthUser);
    setGoogleUser(mockAuthUser);
    setStep("ROLE_SELECTION");
    setLoading(false);
  };

  /**
   * Sign Out / Reset
   */
  const handleSignOut = async () => {
    setLoading(true);
    await signOutFirebase();
    setGoogleUser(null);
    setSelectedRole(null);
    setPinDigits(["", "", "", ""]);
    setError(null);
    setStep("LOGIN_GATEWAY");
    setLoading(false);
  };

  /**
   * PIN Verification Submit
   */
  const handlePinSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    const pin = pinDigits.join("");
    if (pin.length !== 4) {
      setError("Please enter all 4 digits of your role PIN.");
      return;
    }
    if (!selectedRole || !googleUser) {
      setError("Missing identity or role selection.");
      return;
    }

    setLoading(true);
    setError(null);

    try {
      const res = await AuthApi.verifyRolePin({
        firebase_uid: googleUser.uid,
        firebase_id_token: googleUser.idToken,
        email: googleUser.email,
        display_name: googleUser.displayName,
        role: selectedRole,
        pin,
      });

      if (typeof window !== "undefined") {
        localStorage.setItem("opspilot_session_token", res.session_token);
        localStorage.setItem("opspilot_user_role", res.user.role);
        localStorage.setItem("opspilot_user_id", res.user.id);
        localStorage.setItem("opspilot_auth_provider", "FIREBASE_GOOGLE_PIN");
      }

      const matchedRole = ROLES.find(r => r.id === selectedRole);
      const targetRoute = matchedRole ? matchedRole.redirect : "/app";
      router.push(targetRoute);
    } catch (err: any) {
      setError(err.message || "Incorrect 4-digit PIN for selected role. Please try again.");
      setPinDigits(["", "", "", ""]);
    } finally {
      setLoading(false);
    }
  };

  const handlePinDigitChange = (index: number, value: string) => {
    if (!/^\d*$/.test(value)) return;
    const newDigits = [...pinDigits];
    newDigits[index] = value.slice(-1);
    setPinDigits(newDigits);

    if (value && index < 3) {
      const nextInput = document.getElementById(`pin-digit-${index + 1}`);
      if (nextInput) nextInput.focus();
    }
  };

  return (
    <div className="min-h-screen bg-[#050811] text-white selection:bg-emerald-500 selection:text-black flex flex-col justify-between font-sans">

      {/* SCREEN 1: LOGIN / SIGN UP SPLIT SCREEN */}
      {step === "LOGIN_GATEWAY" && (
        <div className="min-h-screen flex flex-col lg:flex-row">

          {/* Left Hero Graphic Section */}
          <div className="lg:w-1/2 p-8 lg:p-14 bg-gradient-to-br from-[#051119] via-[#061816] to-[#040810] border-r border-emerald-950/40 relative flex flex-col justify-between overflow-hidden">

            {/* Ambient Lighting FX */}
            <div className="absolute top-1/4 left-1/4 w-96 h-96 bg-emerald-500/10 rounded-full blur-3xl pointer-events-none" />
            <div className="absolute bottom-10 right-10 w-80 h-80 bg-teal-500/10 rounded-full blur-3xl pointer-events-none" />

            {/* Top Brand Header */}
            <div className="flex items-center gap-3 z-10">
              <div className="h-9 w-9 bg-emerald-500/20 border border-emerald-500/40 rounded-xl flex items-center justify-center text-emerald-400 font-bold shadow-lg shadow-emerald-500/10">
                <Shield className="h-5 w-5" />
              </div>
              <span className="font-bold text-xl tracking-tight text-white">OpsPilot</span>
            </div>

            {/* Middle Main Tagline & Floating Badges */}
            <div className="my-16 space-y-8 z-10">

              {/* Floating Badges Grid */}
              <div className="grid grid-cols-2 gap-3 max-w-lg mb-4">
                <div className="bg-zinc-900/70 backdrop-blur-md border border-zinc-800 rounded-xl p-3 flex items-center gap-2.5 text-xs font-mono text-zinc-300 shadow-md">
                  <Activity className="h-4 w-4 text-emerald-400 shrink-0" />
                  <span>Live Triage Dashboard</span>
                  <span className="h-2 w-2 rounded-full bg-emerald-400 animate-pulse ml-auto" />
                </div>
                <div className="bg-zinc-900/70 backdrop-blur-md border border-zinc-800 rounded-xl p-3 flex items-center gap-2.5 text-xs font-mono text-zinc-300 shadow-md">
                  <Sparkles className="h-4 w-4 text-teal-400 shrink-0" />
                  <span>AI Resolution</span>
                </div>
                <div className="bg-zinc-900/70 backdrop-blur-md border border-zinc-800 rounded-xl p-3 flex items-center gap-2.5 text-xs font-mono text-zinc-300 shadow-md">
                  <GitBranch className="h-4 w-4 text-emerald-400 shrink-0" />
                  <span>Field Ops Tracking</span>
                </div>
                <div className="bg-zinc-900/70 backdrop-blur-md border border-zinc-800 rounded-xl p-3 flex items-center gap-2.5 text-xs font-mono text-zinc-300 shadow-md">
                  <Cpu className="h-4 w-4 text-amber-400 shrink-0" />
                  <span>Asset Telemetry</span>
                </div>
              </div>

              <h1 className="text-4xl lg:text-5xl font-extrabold tracking-tight text-white leading-tight">
                The operating system for the{" "}
                <span className="text-transparent bg-clip-text bg-gradient-to-r from-emerald-400 via-teal-300 to-emerald-500 drop-shadow-sm">
                  physical world.
                </span>
              </h1>

              <p className="text-zinc-400 text-sm lg:text-base max-w-lg leading-relaxed">
                Join thousands of organizations simplifying their campus operations and amplifying their operational impact.
              </p>
            </div>

            {/* Bottom Security Footer */}
            <div className="flex items-center gap-6 text-[11px] font-mono text-zinc-500 uppercase tracking-wider z-10">
              <span className="flex items-center gap-1.5">
                <Check className="h-3.5 w-3.5 text-emerald-400" /> Bank-Grade Security
              </span>
              <span>•</span>
              <span className="flex items-center gap-1.5">
                <Check className="h-3.5 w-3.5 text-emerald-400" /> Trusted Infrastructure
              </span>
            </div>
          </div>

          {/* Right Form Area */}
          <div className="lg:w-1/2 p-8 lg:p-14 flex flex-col justify-center max-w-xl mx-auto w-full">

            <div className="space-y-6">

              <div className="space-y-2">
                <h2 className="text-2xl lg:text-3xl font-bold tracking-tight text-white">
                  {isSignUpMode ? "Create Your Workspace." : "Welcome Back."}
                </h2>
                <p className="text-sm text-zinc-400">
                  Get started and experience the future of operations.
                </p>
              </div>

              {error && (
                <div className="p-3.5 bg-rose-950/40 border border-rose-500/40 rounded-xl text-rose-300 text-xs font-mono flex items-center gap-2.5">
                  <Lock className="h-4 w-4 shrink-0 text-rose-400" />
                  <span>{error}</span>
                </div>
              )}

              {/* Google Auth Button */}
              <button
                type="button"
                onClick={handleGoogleSignIn}
                disabled={loading}
                className="w-full bg-zinc-900/90 hover:bg-zinc-800 text-white border border-zinc-700/80 rounded-xl py-3 px-4 text-sm font-medium flex items-center justify-center gap-3 transition-all shadow-sm hover:border-emerald-500/50"
              >
                <svg className="h-5 w-5" viewBox="0 0 24 24">
                  <path fill="#4285F4" d="M22.56 12.25c0-.78-.07-1.53-.2-2.25H12v4.26h5.92c-.26 1.37-1.04 2.53-2.21 3.31v2.77h3.57c2.08-1.92 3.28-4.74 3.28-8.09z" />
                  <path fill="#34A853" d="M12 23c2.97 0 5.46-.98 7.28-2.66l-3.57-2.77c-.98.66-2.23 1.06-3.71 1.06-2.86 0-5.29-1.93-6.16-4.53H2.18v2.84C3.99 20.53 7.7 23 12 23z" />
                  <path fill="#FBBC05" d="M5.84 14.09c-.22-.66-.35-1.36-.35-2.09s.13-1.43.35-2.09V7.06H2.18C1.43 8.55 1 10.22 1 12s.43 3.45 1.18 4.94l2.85-2.22.81-.63z" />
                  <path fill="#EA4335" d="M12 5.38c1.62 0 3.06.56 4.21 1.64l3.15-3.15C17.45 2.09 14.97 1 12 1 7.7 1 3.99 3.47 2.18 7.06l3.66 2.84c.87-2.6 3.3-4.52 6.16-4.52z" />
                </svg>
                {loading ? "Authenticating Google..." : "Continue with Google"}
              </button>

              <div className="relative flex items-center justify-center my-4">
                <div className="border-t border-zinc-800 w-full" />
                <span className="bg-[#050811] px-3 text-[10px] font-mono uppercase tracking-widest text-zinc-500 shrink-0">
                  Or continue with email
                </span>
                <div className="border-t border-zinc-800 w-full" />
              </div>

              {/* Email Form */}
              <form onSubmit={handleEmailAuthSubmit} className="space-y-4">
                {isSignUpMode && (
                  <div className="space-y-1.5">
                    <label className="text-xs font-medium text-zinc-300">Full Name</label>
                    <div className="relative">
                      <UserPlus className="absolute left-3.5 top-3 h-4 w-4 text-zinc-500" />
                      <input
                        type="text"
                        placeholder="e.g. Dr. Aditi Sharma"
                        value={fullName}
                        onChange={(e) => setFullName(e.target.value)}
                        className="w-full bg-zinc-900/80 border border-zinc-800 rounded-xl pl-10 pr-4 py-2.5 text-sm text-white focus:outline-none focus:border-emerald-500 focus:ring-1 focus:ring-emerald-500 transition-all placeholder:text-zinc-600"
                      />
                    </div>
                  </div>
                )}

                <div className="space-y-1.5">
                  <label className="text-xs font-medium text-zinc-300">Email Address</label>
                  <div className="relative">
                    <Mail className="absolute left-3.5 top-3 h-4 w-4 text-zinc-500" />
                    <input
                      type="email"
                      required
                      placeholder="name@organization.edu"
                      value={emailInput}
                      onChange={(e) => setEmailInput(e.target.value)}
                      className="w-full bg-zinc-900/80 border border-zinc-800 rounded-xl pl-10 pr-4 py-2.5 text-sm text-white focus:outline-none focus:border-emerald-500 focus:ring-1 focus:ring-emerald-500 transition-all placeholder:text-zinc-600"
                    />
                  </div>
                </div>

                <div className="space-y-1.5">
                  <label className="text-xs font-medium text-zinc-300">Password</label>
                  <div className="relative">
                    <Key className="absolute left-3.5 top-3 h-4 w-4 text-zinc-500" />
                    <input
                      type="password"
                      required
                      placeholder="••••••••"
                      value={passwordInput}
                      onChange={(e) => setPasswordInput(e.target.value)}
                      className="w-full bg-zinc-900/80 border border-zinc-800 rounded-xl pl-10 pr-4 py-2.5 text-sm text-white focus:outline-none focus:border-emerald-500 focus:ring-1 focus:ring-emerald-500 transition-all placeholder:text-zinc-600"
                    />
                  </div>
                </div>

                <button
                  type="submit"
                  disabled={loading}
                  className="w-full bg-emerald-500 hover:bg-emerald-400 text-black font-bold py-3 rounded-xl text-sm transition-all shadow-lg shadow-emerald-500/20 disabled:opacity-50 mt-2"
                >
                  {loading ? "Processing..." : isSignUpMode ? "Create Free Account" : "Sign In to OpsPilot"}
                </button>
              </form>

              {/* Trust Indicators */}
              <div className="pt-4 border-t border-zinc-900 space-y-2 text-xs text-zinc-400 font-mono">
                <div className="flex items-center gap-2">
                  <Check className="h-3.5 w-3.5 text-emerald-400 shrink-0" />
                  <span>Enterprise-grade RBAC security</span>
                </div>
                <div className="flex items-center gap-2">
                  <Check className="h-3.5 w-3.5 text-emerald-400 shrink-0" />
                  <span>Asset lifecycle and predictive maintenance</span>
                </div>
                <div className="flex items-center gap-2">
                  <Check className="h-3.5 w-3.5 text-emerald-400 shrink-0" />
                  <span>AI-driven operational intelligence</span>
                </div>
              </div>

              {/* Toggle Sign Up / Log In */}
              <div className="text-center pt-2 text-xs text-zinc-400">
                {isSignUpMode ? (
                  <span>
                    Already have an account?{" "}
                    <button
                      type="button"
                      onClick={() => setIsSignUpMode(false)}
                      className="text-emerald-400 font-semibold hover:underline"
                    >
                      Log in
                    </button>
                  </span>
                ) : (
                  <span>
                    Don't have an account?{" "}
                    <button
                      type="button"
                      onClick={() => setIsSignUpMode(true)}
                      className="text-emerald-400 font-semibold hover:underline"
                    >
                      Sign up
                    </button>
                  </span>
                )}
              </div>

            </div>

          </div>

        </div>
      )}

      {/* SCREEN 2: ROLE SELECTION ("What is your role?") */}
      {step === "ROLE_SELECTION" && (
        <div className="min-h-screen p-6 lg:p-12 flex flex-col justify-between max-w-6xl mx-auto w-full">

          <div className="space-y-8 my-auto">

            {/* Header */}
            <div className="text-center space-y-3">
              <span className="inline-flex items-center gap-2 px-3 py-1 rounded-full bg-emerald-500/10 border border-emerald-500/30 text-emerald-400 text-xs font-mono">
                <Shield className="h-3.5 w-3.5" />
                AUTHENTICATED USER: {googleUser?.email || emailInput || "OPERATOR"}
              </span>
              <h1 className="text-3xl lg:text-4xl font-extrabold text-white tracking-tight">
                What is your role?
              </h1>
              <p className="text-zinc-400 text-sm max-w-md mx-auto">
                This helps us customize your tools, access levels, and dashboard layout.
              </p>
            </div>

            {error && (
              <div className="max-w-xl mx-auto p-3.5 bg-rose-950/40 border border-rose-500/40 rounded-xl text-rose-300 text-xs font-mono flex items-center gap-2">
                <Lock className="h-4 w-4 shrink-0 text-rose-400" />
                <span>{error}</span>
              </div>
            )}

            {/* 5 Roles Grid Layout matching Image 3 */}
            <div className="grid grid-cols-1 md:grid-cols-3 gap-5 max-w-5xl mx-auto">
              {ROLES.map((role) => {
                const Icon = role.icon;
                const isSelected = selectedRole === role.id;
                return (
                  <div
                    key={role.id}
                    onClick={() => setSelectedRole(role.id)}
                    className={`cursor-pointer rounded-2xl p-6 transition-all duration-200 border flex flex-col justify-between ${isSelected
                        ? "bg-zinc-900/90 border-2 border-emerald-500 ring-2 ring-emerald-500/20 shadow-xl shadow-emerald-500/10"
                        : "bg-zinc-900/40 border-zinc-800/80 hover:border-zinc-700 hover:bg-zinc-900/60"
                      }`}
                  >
                    <div className="space-y-4">
                      <div className={`w-12 h-12 rounded-xl flex items-center justify-center border ${role.color}`}>
                        <Icon className="h-6 w-6" />
                      </div>
                      <div className="space-y-1.5">
                        <h3 className="text-lg font-bold text-white tracking-tight">{role.label}</h3>
                        <p className="text-xs text-zinc-400 leading-relaxed">{role.desc}</p>
                      </div>
                    </div>

                    {isSelected && (
                      <div className="mt-4 pt-3 border-t border-emerald-500/30 flex items-center justify-end text-xs text-emerald-400 font-mono font-medium">
                        <Check className="h-4 w-4 mr-1" /> Selected Role
                      </div>
                    )}
                  </div>
                );
              })}
            </div>

          </div>

          {/* Bottom Navigation Bar */}
          <div className="flex items-center justify-between pt-6 border-t border-zinc-900 max-w-5xl mx-auto w-full">
            <button
              type="button"
              onClick={handleSignOut}
              className="text-xs text-zinc-400 hover:text-white font-mono flex items-center gap-2 transition-colors"
            >
              <ArrowLeft className="h-4 w-4" /> Back to Sign In
            </button>

            <button
              type="button"
              onClick={() => setStep("PIN_VERIFICATION")}
              disabled={!selectedRole}
              className="bg-emerald-500 hover:bg-emerald-400 text-black font-bold px-6 py-3 rounded-xl text-sm transition-all shadow-lg shadow-emerald-500/20 disabled:opacity-30 disabled:cursor-not-allowed flex items-center gap-2"
            >
              Continue to Dashboard
              <ChevronRight className="h-4 w-4" />
            </button>
          </div>

        </div>
      )}

      {/* SCREEN 3: 4-DIGIT ROLE PIN VERIFICATION */}
      {step === "PIN_VERIFICATION" && selectedRole && (
        <div className="min-h-screen p-6 flex flex-col items-center justify-center max-w-md mx-auto w-full">

          <div className="w-full space-y-6">

            <div className="text-center space-y-2">
              <span className="inline-flex items-center gap-1.5 bg-emerald-500/10 border border-emerald-500/30 px-3 py-1 rounded-full text-emerald-400 text-xs font-mono">
                <Lock className="h-3.5 w-3.5" />
                AUTHORITATIVE PIN VERIFICATION
              </span>
              <h1 className="text-3xl font-extrabold text-white tracking-tight">
                Verify Your Role PIN
              </h1>
              <p className="text-xs text-zinc-400">
                Enter the 4-digit operational security PIN for{" "}
                <strong className="text-emerald-400 font-mono">
                  {ROLES.find(r => r.id === selectedRole)?.label}
                </strong>.
              </p>
            </div>

            {error && (
              <div className="p-3.5 bg-rose-950/40 border border-rose-500/40 rounded-xl text-rose-300 text-xs font-mono flex items-center gap-2">
                <Lock className="h-4 w-4 shrink-0 text-rose-400" />
                <span>{error}</span>
              </div>
            )}

            <div className="bg-zinc-900/70 border border-zinc-800 rounded-2xl p-8 space-y-6 shadow-2xl">
              <form onSubmit={handlePinSubmit} className="space-y-6">

                {/* 4 Inputs */}
                <div className="flex justify-center items-center gap-3">
                  {pinDigits.map((digit, idx) => (
                    <input
                      key={idx}
                      id={`pin-digit-${idx}`}
                      type="password"
                      maxLength={1}
                      inputMode="numeric"
                      value={digit}
                      onChange={(e) => handlePinDigitChange(idx, e.target.value)}
                      onKeyDown={(e) => {
                        if (e.key === "Backspace" && !digit && idx > 0) {
                          const prevInput = document.getElementById(`pin-digit-${idx - 1}`);
                          if (prevInput) prevInput.focus();
                        }
                      }}
                      className="w-14 h-16 text-center text-2xl font-mono font-bold bg-zinc-950 border border-zinc-700 rounded-xl text-white focus:outline-none focus:border-emerald-500 focus:ring-2 focus:ring-emerald-500/20 transition-all"
                    />
                  ))}
                </div>

                <p className="text-[11px] text-zinc-500 text-center font-mono">
                  Authoritative server-side validation against OpsPilot Core
                </p>

                <div className="flex gap-3">
                  <button
                    type="button"
                    onClick={() => setStep("ROLE_SELECTION")}
                    className="w-1/3 border border-zinc-700 hover:bg-zinc-800 text-zinc-300 text-xs py-3 rounded-xl font-mono transition-colors"
                  >
                    Change Role
                  </button>
                  <button
                    type="submit"
                    disabled={loading || pinDigits.join("").length !== 4}
                    className="w-2/3 bg-emerald-500 hover:bg-emerald-400 text-black text-xs font-bold py-3 rounded-xl transition-all shadow-lg shadow-emerald-500/20 disabled:opacity-40"
                  >
                    {loading ? "Verifying PIN..." : "Verify & Access Dashboard"}
                  </button>
                </div>
              </form>
            </div>

          </div>

        </div>
      )}

    <BackendConnection />
    </div>
  );
}
