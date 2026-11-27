import React from "react";

interface ButtonProps extends React.ButtonHTMLAttributes<HTMLButtonElement> {
  variant?:
    | "primary"
    | "primary-soft"
    | "secondary"
    | "outline"
    | "warning"
    | "danger"
    | "danger-ghost"
    | "ghost";
  size?: "sm" | "md" | "lg";
}

export const Button: React.FC<ButtonProps> = ({
  children,
  className = "",
  variant = "primary",
  size = "md",
  ...props
}) => {
  const baseClasses =
    "inline-flex items-center justify-center gap-2 font-medium rounded-full border focus:outline-none focus-visible:ring-3 focus-visible:ring-accent-line transition-[background-color,border-color,color,transform] duration-150 active:scale-[0.98] disabled:opacity-50 disabled:cursor-not-allowed cursor-pointer";

  const variantClasses = {
    primary:
      "text-white bg-accent-fill border-accent-fill hover:bg-accent-fill/90",
    "primary-soft":
      "text-accent-ink bg-accent-soft border-transparent hover:bg-accent-soft/70",
    secondary:
      "text-text bg-surface-3 border-transparent hover:bg-surface-3/70",
    // For screens where secondary's grey fill reads as disabled (onboarding)
    outline: "text-text bg-surface border-line-strong hover:bg-surface-2",
    // Secondary's neutral resting look, but hover/focus use the semantic
    // --color-warning token (theme.css) instead of the pink accent — for
    // buttons sitting on warning surfaces like SecureInputWarning
    warning:
      "text-text bg-wash border-line hover:bg-warning-wash hover:border-warning focus:ring-1 focus:ring-warning",
    danger:
      "text-background bg-error border-error hover:bg-error/80 hover:border-error/80 focus:ring-1 focus:ring-error",
    "danger-ghost":
      "text-error border-transparent hover:bg-error-wash focus:bg-error-wash",
    ghost: "text-current border-transparent hover:bg-surface-2",
  };

  const sizeClasses = {
    sm: "h-8 px-3.5 text-[13px]",
    md: "h-9 px-4 text-[14px]",
    lg: "h-11 px-6 text-[15px]",
  };

  return (
    <button
      className={`${baseClasses} ${variantClasses[variant]} ${sizeClasses[size]} ${className}`}
      {...props}
    >
      {children}
    </button>
  );
};
