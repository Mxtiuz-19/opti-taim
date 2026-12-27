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

(function enableHeaderDrag() {
  const header = document.querySelector(".topbar");
  const getWin = () =>
    window.__TAURI__ &&
    window.__TAURI__.window &&
    window.__TAURI__.window.getCurrentWindow();

  if (!header) return;

  header.addEventListener("mousedown", (e) => {
    if (e.button !== 0) return;
    if (e.target.closest("button, a, input, select, .no-drag")) return;

    const win = getWin();
    if (!win) return;

    e.preventDefault();

    if (e.detail === 2) {
      // Doble clic: solo maximiza/restaura (sin iniciar arrastre)
      if (win.toggleMaximize) win.toggleMaximize();
      return;
    }

    if (e.detail === 1 && win.startDragging) {
      // Clic simple: solo arrastra
      win.startDragging();
    }
  });
})();