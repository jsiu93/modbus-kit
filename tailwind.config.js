/** @type {import('tailwindcss').Config} */
export default {
  content: ["./index.html", "./src/**/*.{ts,tsx}"],
  darkMode: "class",
  theme: {
    extend: {
      fontFamily: {
        mono: ["JetBrains Mono", "SF Mono", "Menlo", "monospace"],
        sans: ["Inter", "SF Pro", "system-ui", "sans-serif"],
      },
      colors: {
        panel: {
          bg: "var(--panel-bg)",
          border: "var(--panel-border)",
          header: "var(--panel-header)",
        },
        accent: {
          green: "var(--accent-green)",
          amber: "var(--accent-amber)",
          red: "var(--accent-red)",
          blue: "var(--accent-blue)",
        },
      },
    },
  },
  plugins: [],
};
