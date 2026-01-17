import { defineStore } from "pinia";

type Theme = "light" | "dark" | "system";

const applyTheme = (theme: Theme) => {
  if (typeof window === "undefined") return;
  
  const root = window.document.documentElement;
  root.classList.remove("light", "dark");

  if (theme === "system") {
    const systemTheme = window.matchMedia("(prefers-color-scheme: dark)")
      .matches
      ? "dark"
      : "light";
    root.classList.add(systemTheme);
  } else {
    root.classList.add(theme);
  }
};

export const useThemeStore = defineStore("theme", {
  state: (): { theme: Theme } => {
    const storageKey = "vite-ui-theme";
    const storedTheme = (typeof window !== "undefined" 
      ? (localStorage.getItem(storageKey) as Theme) 
      : null) || "dark";
    
    // Apply theme on initialization
    if (typeof window !== "undefined") {
      applyTheme(storedTheme);
      
      // Listen for system theme changes when theme is "system"
      const mediaQuery = window.matchMedia("(prefers-color-scheme: dark)");
      const handleSystemThemeChange = () => {
        const store = useThemeStore();
        if (store.theme === "system") {
          applyTheme("system");
        }
      };
      mediaQuery.addEventListener("change", handleSystemThemeChange);
    }

    return {
      theme: storedTheme,
    };
  },
  
  actions: {
    setTheme(theme: Theme) {
      if (typeof window !== "undefined") {
        localStorage.setItem("vite-ui-theme", theme);
      }
      applyTheme(theme);
      this.theme = theme;
    },
  },
});
