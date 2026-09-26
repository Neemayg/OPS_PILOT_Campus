import * as React from "react"
import { cva, type VariantProps } from "class-variance-authority"

import { cn } from "@/lib/utils"

const badgeVariants = cva(
  "inline-flex items-center rounded px-2 py-0.5 text-caption font-medium transition-colors focus:outline-none focus:ring-2 focus:ring-brand-green focus:ring-offset-2",
  {
    variants: {
      variant: {
        default:
          "border-transparent bg-brand-green text-surface",
        secondary:
          "border-transparent bg-brand-green-soft text-brand-green-dark",
        destructive:
          "border-transparent bg-error-surface text-error",
        warning:
          "border-transparent bg-warning-surface text-warning",
        outline: "text-content-primary",
      },
    },
    defaultVariants: {
      variant: "default",
    },
  }
)

export interface BadgeProps
  extends React.HTMLAttributes<HTMLDivElement>,
    VariantProps<typeof badgeVariants> {}

function Badge({ className, variant, ...props }: BadgeProps) {
  return (
    <div className={cn(badgeVariants({ variant }), className)} {...props} />
  )
}

export { Badge, badgeVariants }
