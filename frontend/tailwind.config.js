/** @type {import('tailwindcss').Config} */
export default {
  darkMode: ["class"],
  content: ["./index.html", "./src/**/*.{ts,tsx}"],
  theme: {
    extend: {
      colors: {
        base: "var(--color-base)",
        surface: "var(--color-surface)",
        card: "var(--color-surface)",
        elevated: "var(--color-elevated)",
        overlay: "var(--color-overlay)",
        sidebar: "var(--color-sidebar)",
        border: "var(--color-border)",
        "border-subtle": "var(--color-border-subtle)",
        "border-hover": "var(--color-border-hover)",
        "border-active": "var(--color-border-active)",
        primary: "var(--color-accent-blue)",
        "primary-dark": "#3D6BD9",
        "primary-soft": "rgba(108,142,239,0.08)",
        foreground: "var(--color-foreground)",
        secondary: "var(--color-secondary)",
        muted: "var(--color-muted)",
        placeholder: "var(--color-placeholder)",
        "prose-body": "var(--color-prose-body)",
        selected: "var(--color-selected)",
        "accent-blue": "var(--color-accent-blue)",
        "accent-warm": "var(--color-accent-warm)",
        "accent-purple": "var(--color-accent-purple)",
        "accent-magenta": "var(--color-accent-magenta)",
        success: "var(--color-success)",
        warning: "var(--color-warning)",
        error: "var(--color-error)",
        "reader-sidebar": "var(--color-reader-sidebar)",
        "reader-card": "var(--color-reader-card)",
        "reader-text": "var(--color-reader-text)",
        input: "var(--color-border)",
        ring: "var(--color-accent-blue)",
        background: "var(--color-base)",
        destructive: {
          DEFAULT: "var(--color-error)",
          foreground: "#FFFFFF",
        },
        accent: {
          DEFAULT: "var(--color-overlay)",
          foreground: "var(--color-foreground)",
        },
        popover: {
          DEFAULT: "var(--color-surface)",
          foreground: "var(--color-foreground)",
        },
      },
      borderRadius: {
        "2xl": "22px",
        xl: "18px",
        lg: "14px",
        md: "10px",
        sm: "8px",
      },
      fontFamily: {
        sans: ['Inter', '-apple-system', 'BlinkMacSystemFont', 'Segoe UI', 'sans-serif'],
        mono: ['JetBrains Mono', 'monospace'],
      },
      fontSize: {
        '2xs': ['0.625rem', { lineHeight: '1.4' }],
      },
      spacing: {
        '18': '4.5rem',
        '22': '5.5rem',
      },
      transitionTimingFunction: {
        'serene': 'cubic-bezier(0.25, 0.1, 0.25, 1)',
      },
      transitionDuration: {
        '120': '120ms',
        '200': '200ms',
        '280': '280ms',
        '400': '400ms',
      },
      boxShadow: {
        panel: "0 2px 8px rgba(0,0,0,0.25), 0 8px 24px rgba(0,0,0,0.15)",
        "panel-light": "0 1px 2px rgba(0,0,0,0.02), 0 4px 12px rgba(0,0,0,0.012)",
      },
      keyframes: {
        "indeterminate-slide": {
          "0%": { transform: "translateX(-100%)" },
          "100%": { transform: "translateX(400%)" },
        },
      },
      animation: {
        "indeterminate-slide": "indeterminate-slide 1.4s cubic-bezier(0.25, 0.1, 0.25, 1) infinite",
      },
    },
  },
  plugins: [],
};
