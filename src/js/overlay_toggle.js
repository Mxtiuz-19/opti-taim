(function () {
  const invoke = window.__TAURI__?.core?.invoke;
  const chk = document.getElementById("chk-overlay-hud");
  if (!chk || !invoke) return;

  chk.addEventListener("change", async function () {
    const enabled = chk.checked;
    localStorage.setItem("pc_opt_overlay_hud", enabled ? "1" : "0");
    try {
      await invoke("toggle_overlay", { enabled });
    } catch (e) {
      chk.checked = !enabled;
      console.error("Overlay:", e);
    }
  });

  if (localStorage.getItem("pc_opt_overlay_hud") === "1") {
    chk.checked = true;
    invoke("toggle_overlay", { enabled: true }).catch(function () {});
  }
})();
