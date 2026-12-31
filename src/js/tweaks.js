const { invoke } = window.__TAURI__.core;

function setStatus(el, msg, isError = false) {
  if (!el) return;
  el.textContent = msg;
  el.style.color = isError ? "#f59e0b" : "#a78bfa";
}

// --- 1. Punto de restauración ---
const restoreInput = document.getElementById("restore-point-name");
const restoreBtn = document.getElementById("btn-create-restore");
const restoreStatus = document.getElementById("restore-status");

restoreBtn?.addEventListener("click", async () => {
  restoreBtn.disabled = true;
  restoreBtn.textContent = "Creando respaldo...";
  setStatus(restoreStatus, "");
  try {
    const msg = await invoke("create_restore_point", {
      description: restoreInput?.value?.trim() || "PC Optimizer - Respaldo",
    });
    setStatus(restoreStatus, "✓ " + msg);
  } catch (err) {
    setStatus(restoreStatus, "⚠ " + err, true);
  } finally {
    restoreBtn.disabled = false;
    restoreBtn.textContent = "Crear punto de restauración";
  }
});

// --- 2. Modo Gaming (reversible) ---
const tmApplyBtn = document.getElementById("btn-apply-tournament");
const tmRestoreBtn = document.getElementById("btn-restore-tournament");
const tmStatus = document.getElementById("tournament-status");

tmApplyBtn?.addEventListener("click", async () => {
  tmApplyBtn.disabled = true;
  tmApplyBtn.textContent = "Aplicando...";
  try {
    const msgs = await invoke("apply_tournament_tweaks", {
      options: {
        game_priority: document.getElementById("chk-game-dvr")?.checked ?? false,
        low_latency: document.getElementById("chk-low-latency")?.checked ?? false,
        safe_services: document.getElementById("chk-safe-services")?.checked ?? false,
        disable_printing: document.getElementById("chk-disable-print")?.checked ?? false,
      },
    });
    setStatus(tmStatus, "✓ " + (Array.isArray(msgs) ? msgs.join(" | ") : msgs));
  } catch (err) {
    setStatus(tmStatus, "⚠ " + err, true);
  } finally {
    tmApplyBtn.disabled = false;
    tmApplyBtn.textContent = "Aplicar seleccionadas";
  }
});

tmRestoreBtn?.addEventListener("click", async () => {
  tmRestoreBtn.disabled = true;
  try {
    const msg = await invoke("restore_tournament_defaults");
    setStatus(tmStatus, "✓ " + msg);
  } catch (err) {
    setStatus(tmStatus, "⚠ " + err, true);
  } finally {
    tmRestoreBtn.disabled = false;
  }
});

// --- 3. Ultra Lite (Privacidad + SvcHost) ---
document.getElementById("btn-apply-privacy")?.addEventListener("click", async () => {
  const status = document.getElementById("privacy-status");
  const explorerThisPc = document.getElementById("chk-explorer-pc")?.checked ?? false;
  const clearRecent = document.getElementById("chk-clear-recent")?.checked ?? false;
  try {
    const msg = await invoke("apply_privacy_tweaks", { explorerThisPc, clearRecent });
    setStatus(status, "✓ " + msg);
  } catch (e) {
    setStatus(status, "⚠ " + e, true);
  }
});

document.getElementById("btn-restore-privacy")?.addEventListener("click", async () => {
  const status = document.getElementById("privacy-status");
  try {
    const msg = await invoke("restore_privacy_defaults");
    setStatus(status, "✓ " + msg);
  } catch (e) {
    setStatus(status, "⚠ " + e, true);
  }
});

document.getElementById("btn-apply-svchost")?.addEventListener("click", async () => {
  const status = document.getElementById("privacy-status");
  try {
    const msg = await invoke("apply_svchost_tweak");
    setStatus(status, "✓ " + msg);
  } catch (e) {
    setStatus(status, "⚠ " + e, true);
  }
});

document.getElementById("btn-restore-svchost")?.addEventListener("click", async () => {
  const status = document.getElementById("privacy-status");
  try {
    const msg = await invoke("restore_svchost_default");
    setStatus(status, "✓ " + msg);
  } catch (e) {
    setStatus(status, "⚠ " + e, true);
  }
});

// --- 4. Fluidez y Tirones (MPO / HAGS) ---
document.getElementById("btn-apply-mpo-hags")?.addEventListener("click", async () => {
  const disableMpo = document.getElementById("chk-disable-mpo")?.checked ?? false;
  const enableHags = document.getElementById("chk-enable-hags")?.checked ?? false;
  const status = document.getElementById("mpo-hags-status");
  try {
    const msg = await invoke("apply_mpo_hags", { disableMpo, enableHags });
    setStatus(status, "✓ " + msg);
  } catch (e) {
    setStatus(status, "⚠ " + e, true);
  }
});

document.getElementById("btn-restore-mpo-hags")?.addEventListener("click", async () => {
  const status = document.getElementById("mpo-hags-status");
  const mpoChk = document.getElementById("chk-disable-mpo");
  const hagsChk = document.getElementById("chk-enable-hags");
  try {
    await invoke("apply_mpo_hags", { disableMpo: false, enableHags: false });
    if (mpoChk) mpoChk.checked = false;
    if (hagsChk) hagsChk.checked = false;
    setStatus(status, "✓ MPO y HAGS restaurados por defecto. Reinicia para aplicar.");
  } catch (e) {
    setStatus(status, "⚠ " + e, true);
  }
});

// --- 5. Mejora de Internet ---
document.getElementById("btn-apply-lan")?.addEventListener("click", async () => {
  const status = document.getElementById("net-status");
  setStatus(status, "Optimizando conexión LAN...");
  try {
    const msg = await invoke("optimize_lan_network");
    setStatus(status, "✓ " + msg);
  } catch (e) {
    setStatus(status, "⚠ " + e, true);
  }
});

document.getElementById("btn-apply-wifi")?.addEventListener("click", async () => {
  const status = document.getElementById("net-status");
  setStatus(status, "Optimizando conexión Wi-Fi...");
  try {
    const msg = await invoke("optimize_wifi_network");
    setStatus(status, "✓ " + msg);
  } catch (e) {
    setStatus(status, "⚠ " + e, true);
  }
});

document.getElementById("btn-restore-net")?.addEventListener("click", async () => {
  const status = document.getElementById("net-status");
  try {
    const msg = await invoke("restore_network_defaults");
    setStatus(status, "✓ " + msg);
  } catch (e) {
    setStatus(status, "⚠ " + e, true);
  }
});

// --- 6. Input Lag y Respuesta ---
document.getElementById("btn-apply-lag")?.addEventListener("click", async () => {
  const disableMouseAccel = document.getElementById("chk-mouse-accel")?.checked ?? false;
  const status = document.getElementById("lag-status");
  try {
    const msg = await invoke("apply_input_lag_tweaks", { disableMouseAccel });
    setStatus(status, "✓ " + msg);
  } catch (e) {
    setStatus(status, "⚠ " + e, true);
  }
});

document.getElementById("btn-restore-lag")?.addEventListener("click", async () => {
  const status = document.getElementById("lag-status");
  try {
    const msg = await invoke("restore_input_lag_defaults");
    setStatus(status, "✓ " + msg);
  } catch (e) {
    setStatus(status, "⚠ " + e, true);
  }
});

// --- 7. Ajustes por GPU ---
const gpuStatus = document.getElementById("gpu-status");
document.querySelectorAll("[data-gpu]").forEach((btn) => {
  btn.addEventListener("click", async () => {
    try {
      const msg = await invoke("apply_gpu_tweak", { vendor: btn.dataset.gpu });
      setStatus(gpuStatus, "✓ " + msg);
    } catch (err) {
      setStatus(gpuStatus, "⚠ " + err, true);
    }
  });
});

// --- 8. Plan de energía ---
const powerLabel = document.getElementById("power-plan-status");
const powerBtns = document.querySelectorAll("[data-power]");

function updatePowerButtons(activePlan) {
  const low = String(activePlan || "").toLowerCase();
  powerBtns.forEach((btn) => {
    const mode = btn.dataset.power;
    const isActive =
      (mode === "balanced" && (low.includes("balanced") || low.includes("equilibrado"))) ||
      (mode === "high" && (low.includes("high") || low.includes("alto"))) ||
      (mode === "extreme" && (low.includes("extreme") || low.includes("ultimate") || low.includes("extremo") || low.includes("máximo")));
    btn.classList.toggle("btn-active-plan", isActive);
  });

  if (!powerLabel) return;
  if (low === "balanced" || low.includes("equilibrado")) {
    powerLabel.textContent = "Plan activo: Equilibrado";
  } else if (low === "high" || low.includes("alto")) {
    powerLabel.textContent = "Plan activo: Alto rendimiento";
  } else if (low.includes("ultimate") || low.includes("extremo")) {
    powerLabel.textContent = "Plan activo: Rendimiento extremo";
  } else if (low === "unknown" || !low) {
    powerLabel.textContent = "No se pudo leer el plan activo.";
  } else {
    powerLabel.textContent = "Plan activo: " + activePlan;
  }
}

async function loadPowerPlan() {
  try {
    const plan = await invoke("get_power_plan");
    updatePowerButtons(plan);
  } catch {
    if (powerLabel) powerLabel.textContent = "No se pudo leer el plan activo.";
  }
}

powerBtns.forEach((btn) => {
  btn.addEventListener("click", async () => {
    const mode = btn.dataset.power;
    powerBtns.forEach((b) => (b.disabled = true));
    try {
      if (mode === "extreme") {
        await invoke("enable_extreme_performance");
        updatePowerButtons("extreme");
      } else {
        await invoke("set_power_plan", { plan: mode });
        updatePowerButtons(mode);
      }
    } catch (err) {
      if (powerLabel) powerLabel.textContent = "⚠ " + err;
    } finally {
      powerBtns.forEach((b) => (b.disabled = false));
    }
  });
});

document.querySelector('[data-view="performance"]')?.addEventListener("click", () => {
  window.runTabLoad("power-plan", loadPowerPlan, 10000);
});

// --- 9. Efectos visuales ---
const visualBtns = document.querySelectorAll("[data-visual]");
visualBtns.forEach((btn) => {
  btn.addEventListener("click", async () => {
    visualBtns.forEach((b) => b.classList.remove("btn-active-plan"));
    try {
      await invoke("set_visual_effects", { mode: btn.dataset.visual });
      btn.classList.add("btn-active-plan");
    } catch (err) {
      console.error("Efectos visuales:", err);
    }
  });
});

// --- 10. Menús y apagado rápido ---
const fastBtn = document.getElementById("btn-fast-response");
fastBtn?.addEventListener("click", async () => {
  fastBtn.disabled = true;
  try {
    await invoke("enable_fast_response");
    fastBtn.classList.add("btn-active-plan");
    fastBtn.textContent = "Respuesta rápida activada ✓";
  } catch (err) {
    fastBtn.textContent = "Error: " + err;
  } finally {
    fastBtn.disabled = false;
  }
});

// --- 11. Reinicio seguro (10s cancelable) ---
const restartBtn = document.getElementById("btn-restart-pc");
restartBtn?.addEventListener("click", async () => {
  try {
    if (restartBtn.dataset.pending === "1") {
      await invoke("cancel_restart");
      restartBtn.dataset.pending = "0";
      restartBtn.textContent = "Reiniciar PC";
    } else {
      await invoke("restart_pc");
      restartBtn.dataset.pending = "1";
      restartBtn.textContent = "Cancelar reinicio (10s)";
    }
  } catch (err) {
    restartBtn.textContent = "Error: " + err;
  }
});

// --- 12. Limpiador de caché de navegadores ---
const cleanBrBtn = document.getElementById("btn-clean-browsers");
const brStatus = document.getElementById("browser-status");

cleanBrBtn?.addEventListener("click", async () => {
  const browsers = Array.from(document.querySelectorAll(".br-check:checked")).map((el) => el.value);
  if (browsers.length === 0) {
    setStatus(brStatus, "⚠ Selecciona al menos un navegador.", true);
    return;
  }

  cleanBrBtn.disabled = true;
  cleanBrBtn.textContent = "Limpiando...";
  try {
    const msg = await invoke("clean_browser_cache", { browsers });
    setStatus(brStatus, "✓ " + msg);
  } catch (err) {
    setStatus(brStatus, "⚠ " + err, true);
  } finally {
    cleanBrBtn.disabled = false;
    cleanBrBtn.textContent = "Limpiar caché seleccionada";
  }
});

// --- 13. Limpieza profunda de Windows ---
const deepScanBtn = document.getElementById("btn-deep-scan");
const deepCleanBtn = document.getElementById("btn-deep-clean");
const deepSummary = document.getElementById("deep-scan-summary");
const deepStatus = document.getElementById("deep-clean-status");

async function runDeepScan() {
  if (!deepScanBtn || !deepSummary) return;
  deepScanBtn.disabled = true;
  deepScanBtn.textContent = "Escaneando...";
  deepSummary.textContent = "Calculando tamaño de carpetas...";

  try {
    const r = await invoke("scan_deep_cleanup");
    const set = (id, v) => {
      const el = document.getElementById(id);
      if (el) el.textContent = v.toFixed(1) + " MB";
    };
    set("sz-user-temp", r.user_temp_mb);
    set("sz-win-temp", r.win_temp_mb);
    set("sz-prefetch", r.prefetch_mb);
    set("sz-win-update", r.win_update_mb);
    set("sz-win-logs", r.win_logs_mb);
    deepSummary.textContent = "Total recuperable detectado: " + r.total_mb.toFixed(1) + " MB.";
  } catch (err) {
    deepSummary.textContent = "Error al escanear: " + err;
  } finally {
    deepScanBtn.disabled = false;
    deepScanBtn.textContent = "Escanear";
  }
}

deepScanBtn?.addEventListener("click", () => {
  window.runTabLoad("deep-cleaner", runDeepScan, 0, true);
});

deepCleanBtn?.addEventListener("click", async () => {
  deepCleanBtn.disabled = true;
  deepCleanBtn.textContent = "Limpiando...";

  try {
    const msg = await invoke("run_deep_cleanup", {
      options: {
        user_temp: document.getElementById("cl-user-temp")?.checked ?? false,
        win_temp: document.getElementById("cl-win-temp")?.checked ?? false,
        prefetch: document.getElementById("cl-prefetch")?.checked ?? false,
        win_update: document.getElementById("cl-win-update")?.checked ?? false,
        win_logs: document.getElementById("cl-win-logs")?.checked ?? false,
      },
    });
    setStatus(deepStatus, "✓ " + msg);
    window.runTabLoad("deep-cleaner", runDeepScan, 0, true);
  } catch (err) {
    setStatus(deepStatus, "⚠ " + err, true);
  } finally {
    deepCleanBtn.disabled = false;
    deepCleanBtn.textContent = "Limpiar seleccionadas";
  }
});

document.querySelector('[data-view="cleaner"]')?.addEventListener("click", () => {
  window.runTabLoad("deep-cleaner", runDeepScan, 15000);
});

// --- Optimizaciones extra seguras ---
(function initExtraGamingTweaks() {
  const invoke =
    (window.__TAURI__ && window.__TAURI__.core && window.__TAURI__.core.invoke) ||
    (window.__TAURI__ && window.__TAURI__.invoke);
  const applyBtn = document.getElementById("btn-apply-extra-gaming");
  const restoreBtn = document.getElementById("btn-restore-extra-gaming");
  const statusEl = document.getElementById("extra-gaming-status");

  if (!applyBtn && !restoreBtn) return;

  applyBtn?.addEventListener("click", async () => {
    if (!invoke) return;
    applyBtn.disabled = true;
    if (statusEl) statusEl.textContent = "Aplicando ajustes...";
    try {
      const msg = await invoke("apply_extra_gaming_tweaks", {
        disableBgApps: !!document.getElementById("chk-ext-bg-apps")?.checked,
        disablePowerThrottling: !!document.getElementById("chk-ext-power-throttle")?.checked,
        disableTransparency: !!document.getElementById("chk-ext-transparency")?.checked,
        limitDefenderCpu: !!document.getElementById("chk-ext-defender-cap")?.checked,
        disableFso: !!document.getElementById("chk-ext-fso")?.checked,
      });
      if (statusEl) statusEl.textContent = "✓ " + msg;
    } catch (err) {
      if (statusEl) statusEl.textContent = "Error: " + String(err);
    } finally {
      applyBtn.disabled = false;
    }
  });

  restoreBtn?.addEventListener("click", async () => {
    if (!invoke) return;
    restoreBtn.disabled = true;
    if (statusEl) statusEl.textContent = "Restaurando valores de Windows...";
    try {
      const msg = await invoke("restore_extra_gaming_tweaks");
      if (statusEl) statusEl.textContent = msg;
    } catch (err) {
      if (statusEl) statusEl.textContent = "Error: " + String(err);
    } finally {
      restoreBtn.disabled = false;
    }
  });
})();

// --- Badges reales "Activo ✓" leyendo el registro de Windows ---
// --- Badges reales "Activo" leyendo el estado de Windows ---
(function initLiveTweakBadges() {
  const invoke =
    (window.__TAURI__ && window.__TAURI__.core && window.__TAURI__.core.invoke) ||
    (window.__TAURI__ && window.__TAURI__.invoke);
  if (!invoke) return;

  const MAP = [
    // Modo Gaming
    ["chk-game-dvr", "game_priority"],
    ["chk-low-latency", "low_latency"],
    ["chk-safe-services", "safe_services"],
    ["chk-disable-print", "disable_printing"],
    // Extras seguros
    ["chk-ext-bg-apps", "bg_apps_off"],
    ["chk-ext-power-throttle", "power_throttling_off"],
    ["chk-ext-transparency", "transparency_off"],
    ["chk-ext-defender-cap", "defender_cap_on"],
    ["chk-ext-fso", "fso_off"],
    // Privacidad / GPU / Input
    ["chk-explorer-pc", "explorer_this_pc"],
    ["chk-disable-mpo", "disable_mpo"],
    ["chk-enable-hags", "enable_hags"],
    ["chk-mouse-accel", "mouse_accel_off"],
  ];

  function setBadge(inputId, active) {
    const input = document.getElementById(inputId);
    if (!input) return;
    input.checked = !!active;

    const row = input.closest("label");
    if (!row) return;
    const target = row.querySelector("strong") || row.querySelector(".toggle-text span") || row.querySelector("span");
    if (!target) return;

    let badge = target.querySelector(".tweak-badge");
    if (active) {
      if (!badge) {
        badge = document.createElement("span");
        badge.className = "tweak-badge";
        badge.textContent = "Activo";
        target.appendChild(badge);
      }
    } else if (badge) {
      badge.remove();
    }
  }

  async function refreshBadges() {
    try {
      const st = await invoke("get_tweaks_state");
      if (!st) return;
      for (const [id, key] of MAP) {
        // Solo actualiza si el backend realmente devuelve esa clave
        if (typeof st[key] === "boolean") {
          setBadge(id, st[key]);
        }
      }
    } catch (_) { }
  }

  // Cargar al entrar a Rendimiento
  document.querySelector('.nav-btn[data-view="performance"]')?.addEventListener("click", () => {
    setTimeout(refreshBadges, 120);
  });

  // Actualizar automáticamente después de pulsar Aplicar / Restaurar en Rendimiento
  document.getElementById("view-performance")?.addEventListener("click", (e) => {
    if (e.target.closest("button")) {
      setTimeout(refreshBadges, 900);
    }
  });

  setTimeout(refreshBadges, 600);
})();