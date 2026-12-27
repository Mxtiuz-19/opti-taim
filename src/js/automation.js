(function () {
  const invoke =
    (window.__TAURI__ && window.__TAURI__.core && window.__TAURI__.core.invoke) ||
    (window.__TAURI__ && window.__TAURI__.invoke);

  const MODE_KEY = "opti_quick_mode";
  const GAME_POWER_KEY = "opti_game_auto_power";
  const AUTO_CLEAN_KEY = "opti_auto_clean_mb";
  const statusEl = document.getElementById("auto-profile-status");

  function setActivePill(mode) {
    document.querySelectorAll(".profile-pill[data-quick-mode]").forEach((btn) => {
      btn.classList.toggle("active", btn.dataset.quickMode === mode);
    });
  }

  async function applyQuickMode(mode) {
    if (!invoke) return;
    setActivePill(mode);
    localStorage.setItem(MODE_KEY, mode);
    if (statusEl) statusEl.textContent = "Aplicando modo " + mode + "...";

    try {
      if (mode === "normal") {
        await invoke("set_power_plan", { plan: "balanced" }).catch(() => {});
        await invoke("restore_game_boost").catch(() => {});
        await invoke("restore_extra_gaming_tweaks").catch(() => {});
        if (statusEl) statusEl.textContent = "✓ Modo Normal activo (Equilibrado y prioridades normales).";
      } else if (mode === "gaming") {
        await invoke("set_power_plan", { plan: "high" }).catch(() => {});
        await invoke("apply_extra_gaming_tweaks", {
          disableBgApps: true,
          disablePowerThrottling: false,
          disableTransparency: true,
          limitDefenderCpu: true,
          disableFso: false,
        }).catch(() => {});
        await invoke("quick_ram_boost").catch(() => {});
        if (statusEl) statusEl.textContent = "✓ Modo Gaming activo (Alto rendimiento + RAM libre + extras).";
      } else if (mode === "ultra") {
        await invoke("set_power_plan", { plan: "high" }).catch(() => {});
        await invoke("apply_extra_gaming_tweaks", {
          disableBgApps: true,
          disablePowerThrottling: true,
          disableTransparency: true,
          limitDefenderCpu: true,
          disableFso: true,
        }).catch(() => {});
        document.body.classList.add("lite-mode");
        localStorage.setItem("opti_lite_mode", "1");
        await invoke("quick_ram_boost").catch(() => {});
        if (statusEl) statusEl.textContent = "✓ Modo Ultra Ligero activo (máximo ahorro en app y Windows).";
      }
    } catch (err) {
      if (statusEl) statusEl.textContent = "Error: " + String(err);
    }
  }

  document.querySelectorAll(".profile-pill[data-quick-mode]").forEach((btn) => {
    btn.addEventListener("click", () => applyQuickMode(btn.dataset.quickMode));
  });

  const savedMode = localStorage.getItem(MODE_KEY);
  if (savedMode) setActivePill(savedMode);

  // --- Interruptor opcional de plan automático al jugar ---
  const gamePowerChk = document.getElementById("chk-game-boost-power");
  if (gamePowerChk) {
    gamePowerChk.checked = localStorage.getItem(GAME_POWER_KEY) === "1";
    gamePowerChk.addEventListener("change", () => {
      localStorage.setItem(GAME_POWER_KEY, gamePowerChk.checked ? "1" : "0");
    });
  }

  // --- Auto-limpieza inteligente al abrir si %TEMP% supera 500 MB ---
  const thresholdMb = Number(localStorage.getItem(AUTO_CLEAN_KEY) || 500);
  if (invoke && statusEl) {
    setTimeout(async () => {
      try {
        const scan = await invoke("scan_cleanup");
        const tempMb = Number(scan && (scan.user_temp_mb || scan.temp_mb || 0));
        if (tempMb >= thresholdMb) {
          statusEl.textContent =
            "Detectados " + Math.round(tempMb) + " MB temporales. Usa Optimizar para limpiarlos en 1 clic.";
        }
      } catch (_) {}
    }, 3500);
  }
})();