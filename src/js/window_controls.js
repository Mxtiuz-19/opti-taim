(function () {
  const getCurrentWindow = window.__TAURI__?.window?.getCurrentWindow;
  const invoke = window.__TAURI__?.core?.invoke;
  if (!getCurrentWindow) return;

  const win = getCurrentWindow();

  document.getElementById("win-min")?.addEventListener("click", function () {
    win.minimize().catch(console.error);
  });

  document.getElementById("win-max")?.addEventListener("click", function () {
    win.toggleMaximize().catch(console.error);
  });

  document.getElementById("win-close")?.addEventListener("click", function () {
    const mode = localStorage.getItem("opti_close_action") || "tray";
    if (mode === "exit" && invoke) {
      invoke("quit_app").catch(function () {
        win.close().catch(console.error);
      });
    } else {
      win.hide().catch(console.error);
    }
  });
})();

(function enableWindowDrag() {
  const getWin = () => window.__TAURI__?.window?.getCurrentWindow?.();

  // Zonas desde las que se puede arrastrar la ventana
  const DRAG_ZONES = ".topbar, .brand, .sidebar, .nav-spacer, .nav-group-label";
  // Elementos interactivos que nunca deben iniciar arrastre
  const BLOCKED = "button, a, input, select, textarea, label, .no-drag";

  document.addEventListener("mousedown", (e) => {
    if (e.button !== 0) return;
    if (e.target.closest(BLOCKED)) return;

    // Permite arrastrar desde las zonas principales o desde el fondo vacío de .main
    const inDragZone = !!e.target.closest(DRAG_ZONES);
    const inEmptyMain =
      e.target.classList.contains("main") ||
      e.target.classList.contains("view");

    if (!inDragZone && !inEmptyMain) return;

    const win = getWin();
    if (!win) return;

    e.preventDefault();

    if (e.detail === 2) {
      if (win.toggleMaximize) win.toggleMaximize().catch(console.error);
      return;
    }

    if (e.detail === 1 && win.startDragging) {
      win.startDragging().catch(console.error);
    }
  });
})();