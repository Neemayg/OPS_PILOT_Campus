import { HeroSection } from "@/components/landing/HeroSection";
import { ProblemSection } from "@/components/landing/ProblemSection";
import { OperationalStory } from "@/components/landing/OperationalStory";
import { MemorySection } from "@/components/landing/MemorySection";
import { ProductSurfaces } from "@/components/landing/ProductSurfaces";
import { TechnicalSection } from "@/components/landing/TechnicalSection";
import { ScaleSection } from "@/components/landing/ScaleSection";
import { FinalCTA, Footer } from "@/components/landing/FinalCTA";

export default function LandingPage() {
  return (
    <div style={{ colorScheme: 'light' }} className="min-h-screen bg-[var(--color-canvas)] selection:bg-[var(--color-brand-green)] selection:text-white">
      <HeroSection />
      <ProblemSection />
      <OperationalStory />
      <MemorySection />
      <ProductSurfaces />
      <TechnicalSection />
      <ScaleSection />
      <FinalCTA />
      <Footer />
    </div>
  );
}
