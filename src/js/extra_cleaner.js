(function () {
  const invoke = window.__TAURI__?.core?.invoke;
  const scanBtn = document.getElementById("btn-extra-scan");
  const cleanBtn = document.getElementById("btn-extra-clean");
  const summaryEl = document.getElementById("extra-scan-summary");
  const statusEl = document.getElementById("extra-clean-status");

  const szShaders = document.getElementById("sz-shaders");
  const szThumbs = document.getElementById("sz-thumbnails");
  const szRecycle = document.getElementById("sz-recycle");

  async function scanExtras() {
    if (!invoke) return;
    if (summaryEl) summaryEl.textContent = "Calculando MB reales...";
    try {
      const res = await invoke("scan_extra_cleanup");
      if (szShaders) szShaders.textContent = res.shaders_mb.toFixed(1) + " MB";
      if (szThumbs) szThumbs.textContent = res.thumbnails_mb.toFixed(1) + " MB";
      if (szRecycle) szRecycle.textContent = res.recycle_mb.toFixed(1) + " MB";
      const total = (res.shaders_mb + res.thumbnails_mb + res.recycle_mb).toFixed(1);
      if (summaryEl) summaryEl.textContent = "Total recuperable en extras: " + total + " MB.";
    } catch (e) {
      if (summaryEl) summaryEl.textContent = "Error al escanear: " + e;
    }
  }

  scanBtn?.addEventListener("click", () => {
    window.runTabLoad("extra-cleaner", scanExtras, 0, true);
  });

  cleanBtn?.addEventListener("click", async function () {
    if (!invoke) return;
    const shaders = document.getElementById("chk-extra-shaders")?.checked ?? false;
    const thumbnails = document.getElementById("chk-extra-thumbs")?.checked ?? false;
    const recycle = document.getElementById("chk-extra-recycle")?.checked ?? false;

    if (!shaders && !thumbnails && !recycle) {
      if (statusEl) statusEl.textContent = "Activa al menos una opción para limpiar.";
      return;
    }

    if (cleanBtn) cleanBtn.disabled = true;
    if (statusEl) statusEl.textContent = "Limpiando extras...";
    try {
      const msg = await invoke("run_extra_cleanup", { shaders, thumbnails, recycle });
      if (statusEl) statusEl.textContent = msg;
      await window.runTabLoad("extra-cleaner", scanExtras, 0, true);
    } catch (e) {
      if (statusEl) statusEl.textContent = "Error: " + e;
    } finally {
      if (cleanBtn) cleanBtn.disabled = false;
    }
  });

  document.querySelector('[data-view="cleaner"]')?.addEventListener("click", () => {
    window.runTabLoad("extra-cleaner", scanExtras, 15000);
  });
})();
