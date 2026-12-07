export const THEME_STORAGE_KEY = "view-api-theme";

const mediaQuery = window.matchMedia("(prefers-color-scheme: dark)");

export function getSavedTheme() {
  try {
    const saved = localStorage.getItem(THEME_STORAGE_KEY);
    if (saved === "light" || saved === "dark") return saved;
  } catch {
    // Storage may be unavailable in restricted contexts.
  }
  return null;
}

export function resolveTheme() {
  const attr = document.documentElement.getAttribute("data-theme");
  if (attr === "light" || attr === "dark") return attr;
  const saved = getSavedTheme();
  if (saved) return saved;
  return mediaQuery.matches ? "dark" : "light";
}

export function applyTheme(theme, button) {
  const normalized = theme === "dark" ? "dark" : "light";
  document.documentElement.setAttribute("data-theme", normalized);

  const meta = document.querySelector('meta[name="color-scheme"]');
  if (meta) {
    meta.setAttribute("content", normalized);
  }

  if (button) {
    const isDark = normalized === "dark";
    button.setAttribute("aria-pressed", String(isDark));
    button.setAttribute(
      "title",
      isDark ? "Switch to light mode" : "Switch to dark mode",
    );
  }

  return normalized;
}

export function initThemeToggle(button, onThemeChange) {
  let current = applyTheme(resolveTheme(), button);
  let animTimer = null;

  const triggerIconPop = () => {
    if (!button) return;
    button.classList.remove("is-animating");
    void button.offsetWidth;
    button.classList.add("is-animating");
    clearTimeout(animTimer);
    animTimer = setTimeout(() => {
      button.classList.remove("is-animating");
    }, 240);
  };

  if (button) {
    button.addEventListener("click", () => {
      const next = current === "dark" ? "light" : "dark";
      try {
        localStorage.setItem(THEME_STORAGE_KEY, next);
      } catch {
        // Ignore persistence failure and still update the active view.
      }
      current = applyTheme(next, button);
      triggerIconPop();
      if (onThemeChange) onThemeChange(current);
    });
  }

  window.addEventListener("storage", (event) => {
    if (event.key !== THEME_STORAGE_KEY) return;
    const next =
      event.newValue === "light" || event.newValue === "dark"
        ? event.newValue
        : mediaQuery.matches
          ? "dark"
          : "light";
    if (next === current) return;
    current = applyTheme(next, button);
    triggerIconPop();
    if (onThemeChange) onThemeChange(current);
  });

  mediaQuery.addEventListener("change", (event) => {
    if (getSavedTheme() !== null) return;
    const next = event.matches ? "dark" : "light";
    if (next === current) return;
    current = applyTheme(next, button);
    triggerIconPop();
    if (onThemeChange) onThemeChange(current);
  });

  return current;
}
