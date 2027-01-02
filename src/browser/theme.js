"use strict";

// Loaded before the page is drawn, so that it does not flash in the other colours.
function setTheme(theme) {
  document.documentElement.dataset.theme = theme;
}

try {
  setTheme(localStorage.getItem("theme") === "light" ? "light" : "dark");
} catch {
  // A browser that keeps nothing for this page shows it dark each time.
  setTheme("dark");
}
