import React from "react";

interface InputProps extends React.InputHTMLAttributes<HTMLInputElement> {
  variant?: "default" | "compact";
}

export const Input: React.FC<InputProps> = ({
  className = "",
  variant = "default",
  disabled,
  ...props
}) => {
  const baseClasses =
    "text-[14px] bg-surface-2 border border-transparent rounded-xl text-start transition-[background-color,border-color,box-shadow] duration-150";

  const interactiveClasses = disabled
    ? "opacity-60 cursor-not-allowed"
    : "hover:bg-surface-3 focus:outline-none focus:bg-surface focus:border-accent-line focus:ring-3 focus:ring-accent-soft";

  const variantClasses = {
    default: "h-10 px-3.5",
    compact: "h-8 px-3",
  } as const;

  return (
    <input
      className={`${baseClasses} ${variantClasses[variant]} ${interactiveClasses} ${className}`}
      disabled={disabled}
      {...props}
    />
  );
};
