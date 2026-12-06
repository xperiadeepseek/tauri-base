// Keys that open Edge WebView2 UI when paired with Ctrl (or Cmd)
const blockedCtrlKeys = new Set(["f", "g", "h", "j", "p", "r", "u"]);
const blockedCtrlShiftKeys = new Set(["c", "i", "j", "r", "s"]);
const blockedFunctionKeys = new Set(["F3", "F5", "F7", "F12"]);

window.addEventListener(
  "keydown",
  (e) => {
    const key = e.key.toLowerCase();

    // Block Ctrl+J (Downloads), Ctrl+P (Print), Ctrl+F/G (Find), Ctrl+H (History), Ctrl+R (Reload), Ctrl+U (Source)
    if ((e.ctrlKey || e.metaKey) && !e.shiftKey && blockedCtrlKeys.has(key)) {
      e.preventDefault();
      return;
    }

    // Block DevTools (Ctrl+Shift+I/J/C), Hard Reload (Ctrl+Shift+R), and Edge Screenshot/Web Capture (Ctrl+Shift+S)
    if ((e.ctrlKey || e.metaKey) && e.shiftKey && blockedCtrlShiftKeys.has(key)) {
      e.preventDefault();
      return;
    }

    // Block F3 (Find), F5 (Reload), F7 (Caret Browsing), F12 (DevTools)
    if (blockedFunctionKeys.has(e.key)) {
      e.preventDefault();
      return;
    }

    // Block Alt+Left / Alt+Right (WebView history Back/Forward)
    if (e.altKey && (e.key === "ArrowLeft" || e.key === "ArrowRight")) {
      e.preventDefault();
    }
  },
  true
);

// Block the Edge right-click menu
window.addEventListener("contextmenu", (e) => e.preventDefault());