(function initAdvancedTab() {
  const invoke = window.__TAURI__?.core?.invoke;
  if (!invoke) return;

  const usedEl = document.getElementById("adv-ram-used");
  const availEl = document.getElementById("adv-ram-avail");
  const standbyEl = document.getElementById("adv-ram-standby");
  const totalEl = document.getElementById("adv-ram-total");
  const statusEl = document.getElementById("adv-standby-status");
  const purgeBtn = document.getElementById("btn-purge-standby");
  const autoChk = document.getElementById("chk-auto-standby");
  const thrSel = document.getElementById("sel-standby-threshold");

  const AUTO_KEY = "opti_auto_standby";
  const THR_KEY = "opti_standby_threshold";
  let lastAutoPurge = 0;

  if (autoChk) autoChk.checked = localStorage.getItem(AUTO_KEY) === "1";
  if (thrSel) thrSel.value = localStorage.getItem(THR_KEY) || "85";

  function setStatus(msg, isError = false) {
    if (!statusEl) return;
    statusEl.textContent = msg;
    statusEl.style.color = isError ? "#f59e0b" : "#86efac";
  }

  async function refreshMemory(allowAutoPurge = false) {
    try {
      const m = await invoke("get_memory_breakdown");
      if (usedEl) usedEl.textContent = `${m.used_mb} MB (${Math.round(m.used_percent)}%)`;
      if (availEl) availEl.textContent = `${m.available_mb} MB`;
      if (standbyEl) standbyEl.textContent = `${m.standby_mb} MB`;
      if (totalEl) totalEl.textContent = `${m.total_mb} MB`;

      const autoOn = autoChk?.checked ?? false;
      const threshold = Number(thrSel?.value || 85);
      const now = Date.now();
      if (allowAutoPurge && autoOn && m.used_percent >= threshold && now - lastAutoPurge > 60000) {
        lastAutoPurge = now;
        const res = await invoke("purge_standby_list");
        setStatus(`Auto-limpieza: ${res.message}`);
        refreshMemory(false);
      }
    } catch (err) {
      setStatus(`Error leyendo memoria: ${err}`, true);
    }
  }

  purgeBtn?.addEventListener("click", async () => {
    purgeBtn.disabled = true;
    purgeBtn.textContent = "Vaciando...";
    try {
      const res = await invoke("purge_standby_list");
      setStatus(res.message, !res.standby_purged);
      await refreshMemory(false);
    } catch (err) {
      setStatus(`Error: ${err}`, true);
    } finally {
      purgeBtn.disabled = false;
      purgeBtn.textContent = "Vaciar Standby List";
    }
  });

  autoChk?.addEventListener("change", () => {
    localStorage.setItem(AUTO_KEY, autoChk.checked ? "1" : "0");
    setStatus(autoChk.checked ? "Auto-limpieza activada." : "Auto-limpieza desactivada.");
  });

  thrSel?.addEventListener("change", () => {
    localStorage.setItem(THR_KEY, thrSel.value);
  });

  document.querySelector('[data-view="advanced"]')?.addEventListener("click", () => {
    refreshMemory(false);
  });

  setInterval(() => {
    const view = document.getElementById("view-advanced");
    const visibleOnTab = !document.hidden && view?.classList.contains("active");
    if (visibleOnTab || autoChk?.checked) {
      refreshMemory(true);
    }
  }, 5000);

  refreshMemory(false);
})();

(function initAdvancedCpu() {
  const invoke = window.__TAURI__?.core?.invoke;
  if (!invoke) return;

  const parkChk = document.getElementById("chk-adv-core-parking");
  const clockChk = document.getElementById("chk-adv-cpu-clock");
  const prioSel = document.getElementById("sel-adv-prio-sep");
  const applyBtn = document.getElementById("btn-adv-apply-cpu");
  const restoreBtn = document.getElementById("btn-adv-restore-cpu");
  const statusEl = document.getElementById("adv-cpu-status");

  function setStatus(msg, isError = false) {
    if (!statusEl) return;
    statusEl.textContent = msg;
    statusEl.style.color = isError ? "#f59e0b" : "#86efac";
  }

  async function loadState() {
    try {
      const st = await invoke("get_cpu_tuning_state");
      if (parkChk) parkChk.checked = !!st.core_parking_off;
      if (clockChk) clockChk.checked = st.min_cpu_pct >= 100;
      if (prioSel) prioSel.value = String(st.priority_separation || 2);
    } catch (_) {}
  }

  applyBtn?.addEventListener("click", async () => {
    applyBtn.disabled = true;
    try {
      const msg = await invoke("apply_cpu_tuning", {
        prioritySeparation: Number(prioSel?.value || 2),
        disableCoreParking: !!parkChk?.checked,
        stableCpuClock: !!clockChk?.checked,
      });
      setStatus(msg);
      await loadState();
    } catch (err) {
      setStatus(`Error: ${err}`, true);
    } finally {
      applyBtn.disabled = false;
    }
  });

  restoreBtn?.addEventListener("click", async () => {
    restoreBtn.disabled = true;
    try {
      const msg = await invoke("restore_cpu_tuning");
      setStatus(msg);
      await loadState();
    } catch (err) {
      setStatus(`Error: ${err}`, true);
    } finally {
      restoreBtn.disabled = false;
    }
  });

  document.querySelector('[data-view="advanced"]')?.addEventListener("click", loadState);
  setTimeout(loadState, 400);
})();

(function initAdvancedRepair() {
  const invoke = window.__TAURI__?.core?.invoke;
  if (!invoke) return;

  const fastChk = document.getElementById("chk-adv-fast-startup");
  const sfcBtn = document.getElementById("btn-adv-sfc");
  const dismBtn = document.getElementById("btn-adv-dism");
  const statusEl = document.getElementById("adv-repair-status");

  function setStatus(msg, isError = false) {
    if (!statusEl) return;
    statusEl.textContent = msg;
    statusEl.style.color = isError ? "#f59e0b" : "#86efac";
  }

  async function loadFastStartup() {
    try {
      const enabled = await invoke("get_fast_startup_enabled");
      if (fastChk) fastChk.checked = !!enabled;
    } catch (_) {}
  }

  fastChk?.addEventListener("change", async () => {
    try {
      const msg = await invoke("set_fast_startup_enabled", { enabled: fastChk.checked });
      setStatus(msg);
    } catch (err) {
      fastChk.checked = !fastChk.checked;
      setStatus(`Error: ${err}`, true);
    }
  });

  sfcBtn?.addEventListener("click", async () => {
    try {
      const msg = await invoke("run_windows_repair", { tool: "sfc" });
      setStatus(msg);
    } catch (err) {
      setStatus(`Error: ${err}`, true);
    }
  });

  dismBtn?.addEventListener("click", async () => {
    try {
      const msg = await invoke("run_windows_repair", { tool: "dism" });
      setStatus(msg);
    } catch (err) {
      setStatus(`Error: ${err}`, true);
    }
  });

  document.querySelector('[data-view="advanced"]')?.addEventListener("click", loadFastStartup);
  setTimeout(loadFastStartup, 500);
})();

(function initAdvancedTimer() {
  const invoke = window.__TAURI__?.core?.invoke;
  if (!invoke) return;

  const chk = document.getElementById("chk-adv-timer");
  const targetSel = document.getElementById("sel-adv-timer-target");
  const curEl = document.getElementById("adv-timer-current");
  const badgeEl = document.getElementById("adv-timer-badge");
  const statusEl = document.getElementById("adv-timer-status");

  function setStatus(msg, isError = false) {
    if (!statusEl) return;
    statusEl.textContent = msg;
    statusEl.style.color = isError ? "#f59e0b" : "#86efac";
  }

  function renderState(st) {
    if (curEl) curEl.textContent = `${Number(st.current_ms || 0).toFixed(2)} ms`;
    if (badgeEl) badgeEl.textContent = st.active ? "Activo en RAM" : "Por defecto";
    if (chk) chk.checked = !!st.active;
  }

  async function loadTimer() {
    try {
      const st = await invoke("get_timer_resolution_state");
      renderState(st);
    } catch (_) {}
  }

  async function applyTimer() {
    try {
      const st = await invoke("set_timer_resolution", {
        enable: !!chk?.checked,
        targetMs: Number(targetSel?.value || 1.0),
      });
      renderState(st);
      setStatus(
        st.active
          ? `Temporizador ajustado a ${st.current_ms.toFixed(2)} ms (se revierte al cerrar).`
          : "Temporizador restaurado a valores de Windows."
      );
    } catch (err) {
      setStatus(`Error: ${err}`, true);
    }
  }

  chk?.addEventListener("change", applyTimer);
  targetSel?.addEventListener("change", () => {
    if (chk?.checked) applyTimer();
  });

  document.querySelector('[data-view="advanced"]')?.addEventListener("click", loadTimer);
  setTimeout(loadTimer, 550);
})();

(function initAdvancedDiagnostics() {
  const invoke = window.__TAURI__?.core?.invoke;
  if (!invoke) return;

  const listEl = document.getElementById("adv-diag-list");
  const summaryEl = document.getElementById("adv-diag-summary");
  const runBtn = document.getElementById("btn-adv-run-diag");

  let lastState = { hagsOn: false, mpoOff: false };

  function mapFriendly(item) {
    const raw = String(item.label || "");
    if (raw.includes("HVCI") || raw.includes("Integridad")) {
      return {
        title: "Protección extra de memoria",
        sub: item.status === "warn"
          ? "Protege Windows, pero puede bajar FPS en algunos juegos. Puedes revisarla tú mismo."
          : "No está frenando el rendimiento de tus juegos.",
        action: item.status === "warn" ? { label: "Revisar en Windows", type: "hvci" } : null,
      };
    }
    if (raw.includes("TRIM")) {
      return {
        title: "Mantenimiento del disco (SSD)",
        sub: item.status === "ok"
          ? "Activo: tu disco mantiene cargas rápidas."
          : item.tip,
        action: null,
      };
    }
    if (raw.includes("Plan de energía")) {
      const isHigh = item.value === "Alto rendimiento" || item.value === "Rendimiento extremo";
      return {
        title: "Plan de energía",
        sub: isHigh
          ? "Configurado para máxima respuesta al jugar."
          : "Está en modo Equilibrado (ahorro y uso diario).",
        action: {
          label: isHigh ? "Pasar a Equilibrado" : "Activar Alto rendimiento",
          type: "power",
          next: isHigh ? "balanced" : "high",
        },
      };
    }
    if (raw.includes("HAGS")) {
      const on = item.value === "Activo";
      return {
        title: "Aceleración de la tarjeta gráfica",
        sub: on
          ? "Activa (requiere reiniciar si la acabas de cambiar)."
          : "Desactivada. Puedes probar activarla para más fluidez.",
        action: {
          label: on ? "Desactivar" : "Activar",
          type: "hags",
          next: on ? "0" : "1",
        },
      };
    }
    if (raw.includes("MPO")) {
      const off = item.value === "Desactivado";
      return {
        title: "Capas de pantalla en juegos",
        sub: off
          ? "Desactivado para evitar parpadeos o tirones con Discord abierto."
          : "Normal de Windows. Desactívalo solo si notas parpadeos o tirones.",
        action: {
          label: off ? "Restaurar" : "Desactivar",
          type: "mpo",
          next: off ? "0" : "1",
        },
      };
    }
    if (raw.includes("Espacio libre")) {
      return {
        title: "Espacio libre en el disco",
        sub: item.status === "warn"
          ? "Queda poco espacio. Libera temporales para recuperar fluidez."
          : "Buen margen libre para juegos y actualizaciones.",
        action: item.status === "warn" ? { label: "Ir a Limpieza", type: "nav", target: "cleaner" } : null,
      };
    }
    return { title: raw, sub: item.tip || "", action: null };
  }

  function priorityRank(status) {
    if (status === "warn") return 0;
    if (status === "info") return 1;
    return 2;
  }

  function badgeMeta(status) {
    if (status === "warn") {
      return { text: "Por revisar", color: "#fbbf24", bg: "rgba(245,158,11,0.12)", border: "rgba(245,158,11,0.28)" };
    }
    if (status === "ok") {
      return { text: "Bien", color: "#86efac", bg: "rgba(34,197,94,0.12)", border: "rgba(34,197,94,0.28)" };
    }
    return { text: "Opcional", color: "#cbd5e1", bg: "rgba(255,255,255,0.06)", border: "rgba(255,255,255,0.1)" };
  }

  async function runDiagnostics(note = "") {
    if (!listEl) return;
    if (runBtn) {
      runBtn.disabled = true;
      runBtn.textContent = "Analizando...";
    }
    try {
      const rawItems = (await invoke("get_fps_diagnostics")) || [];
      lastState.hagsOn = rawItems.some((i) => String(i.label).includes("HAGS") && i.value === "Activo");
      lastState.mpoOff = rawItems.some((i) => String(i.label).includes("MPO") && i.value === "Desactivado");

      const sorted = [...rawItems].sort((a, b) => priorityRank(a.status) - priorityRank(b.status));
      const warnCount = sorted.filter((i) => i.status === "warn").length;
      const okCount = sorted.filter((i) => i.status === "ok").length;

      if (summaryEl) {
        summaryEl.textContent = note
          ? note
          : warnCount > 0
            ? `Encontramos ${warnCount} ${warnCount === 1 ? "cosa" : "cosas"} por revisar. No cambiamos nada sin tu permiso.`
            : `Todo en orden · ${okCount} de ${sorted.length} puntos bien.`;
        summaryEl.style.color = note ? "#86efac" : warnCount > 0 ? "#fbbf24" : "#86efac";
      }

      listEl.innerHTML = sorted
        .map((item) => {
          const info = mapFriendly(item);
          const badge = badgeMeta(item.status);
          const actionBtn = info.action
            ? `<button type="button" class="btn btn-ghost" data-diag-action="${info.action.type}" data-diag-next="${info.action.next || ""}" data-diag-target="${info.action.target || ""}" style="white-space: nowrap;">${info.action.label}</button>`
            : "";

          return `
            <div class="toggle-row" style="cursor: default; gap: 12px; align-items: center;">
              <div class="toggle-text" style="flex: 1; min-width: 0;">
                <strong style="display: flex; align-items: center; flex-wrap: wrap; gap: 8px;">
                  <span>${info.title}</span>
                  <span style="padding: 2px 8px; border-radius: 999px; font-size: 11px; font-weight: 500; color: ${badge.color}; background: ${badge.bg}; border: 1px solid ${badge.border};">${badge.text} · ${item.value}</span>
                </strong>
                <span>${info.sub}</span>
              </div>
              ${actionBtn}
            </div>`;
        })
        .join("");
    } catch (err) {
      if (summaryEl) {
        summaryEl.textContent = `No se pudo completar el análisis: ${err}`;
        summaryEl.style.color = "#f59e0b";
      }
    } finally {
      if (runBtn) {
        runBtn.disabled = false;
        runBtn.textContent = "Analizar ahora";
      }
    }
  }

  listEl?.addEventListener("click", async (e) => {
    const btn = e.target.closest("[data-diag-action]");
    if (!btn) return;
    const type = btn.dataset.diagAction;
    const next = btn.dataset.diagNext;

    btn.disabled = true;
    try {
      if (type === "hvci") {
        await invoke("open_core_isolation_settings");
      } else if (type === "nav" && btn.dataset.diagTarget) {
        document.querySelector(`.nav-btn[data-view="${btn.dataset.diagTarget}"]`)?.click();
      } else if (type === "power") {
        await invoke("set_power_plan", { plan: next });
        await runDiagnostics(next === "high" ? "Plan cambiado a Alto rendimiento." : "Plan cambiado a Equilibrado.");
      } else if (type === "hags") {
        const enableHags = next === "1";
        const msg = await invoke("apply_mpo_hags", {
          disableMpo: lastState.mpoOff,
          enableHags,
        });
        await runDiagnostics(msg);
      } else if (type === "mpo") {
        const disableMpo = next === "1";
        const msg = await invoke("apply_mpo_hags", {
          disableMpo,
          enableHags: lastState.hagsOn,
        });
        await runDiagnostics(msg);
      }
    } catch (err) {
      if (summaryEl) {
        summaryEl.textContent = `Error: ${err}`;
        summaryEl.style.color = "#f59e0b";
      }
    } finally {
      btn.disabled = false;
    }
  });

  runBtn?.addEventListener("click", () => runDiagnostics());
  document.querySelector('[data-view="advanced"]')?.addEventListener("click", () => runDiagnostics());
})();

(function initAdvancedNetworkTest() {
  const invoke = window.__TAURI__?.core?.invoke;
  if (!invoke) return;

  const btn = document.getElementById("btn-adv-net-test");
  const targetSel = document.getElementById("sel-adv-net-target");
  const avgEl = document.getElementById("adv-net-avg");
  const minmaxEl = document.getElementById("adv-net-minmax");
  const jitterEl = document.getElementById("adv-net-jitter");
  const lossEl = document.getElementById("adv-net-loss");
  const statusEl = document.getElementById("adv-net-status");

  btn?.addEventListener("click", async () => {
    btn.disabled = true;
    btn.textContent = "Midendo...";
    if (statusEl) {
      statusEl.textContent = "Enviando 10 paquetes de prueba...";
      statusEl.style.color = "#cbd5e1";
    }
    try {
      const r = await invoke("test_network_stability", {
        target: targetSel?.value || "1.1.1.1",
      });
      if (avgEl) avgEl.textContent = r.avg_ms != null ? `${r.avg_ms} ms` : "-- ms";
      if (minmaxEl) minmaxEl.textContent = r.min_ms != null ? `${r.min_ms} / ${r.max_ms} ms` : "-- / --";
      if (jitterEl) jitterEl.textContent = r.jitter_ms != null ? `${r.jitter_ms} ms` : "-- ms";
      if (lossEl) lossEl.textContent = `${Math.round(r.loss_pct)}% (${r.received}/${r.sent})`;
      if (statusEl) {
        statusEl.textContent = r.verdict;
        statusEl.style.color = r.status === "ok" ? "#86efac" : "#fbbf24";
      }
    } catch (err) {
      if (statusEl) {
        statusEl.textContent = `Error: ${err}`;
        statusEl.style.color = "#f59e0b";
      }
    } finally {
      btn.disabled = false;
      btn.textContent = "Probar red (~10s)";
    }
  });
})();

(function initAdvancedPcie() {
  const invoke = window.__TAURI__?.core?.invoke;
  if (!invoke) return;

  const chk = document.getElementById("chk-adv-pcie-off");
  const statusEl = document.getElementById("adv-pcie-status");

  function setStatus(msg, isError = false) {
    if (!statusEl) return;
    statusEl.textContent = msg;
    statusEl.style.color = isError ? "#f59e0b" : "#86efac";
  }

  async function loadPcie() {
    try {
      const off = await invoke("get_pcie_aspm_off");
      if (chk) chk.checked = !!off;
    } catch (_) {}
  }

  chk?.addEventListener("change", async () => {
    try {
      const msg = await invoke("set_pcie_aspm_off", { disableSaving: chk.checked });
      setStatus(msg);
    } catch (err) {
      chk.checked = !chk.checked;
      setStatus(`Error: ${err}`, true);
    }
  });

  document.querySelector('[data-view="advanced"]')?.addEventListener("click", loadPcie);
  setTimeout(loadPcie, 600);
})();

(function initAdvancedRetrim() {
  const invoke = window.__TAURI__?.core?.invoke;
  if (!invoke) return;

  const btn = document.getElementById("btn-adv-retrim");
  const statusEl = document.getElementById("adv-retrim-status");

  btn?.addEventListener("click", async () => {
    btn.disabled = true;
    btn.textContent = "Optimizando...";
    if (statusEl) {
      statusEl.textContent = "Aplicando Re-TRIM en el disco del sistema...";
      statusEl.style.color = "#cbd5e1";
    }
    try {
      const msg = await invoke("run_ssd_retrim");
      if (statusEl) {
        statusEl.textContent = msg;
        statusEl.style.color = "#86efac";
      }
    } catch (err) {
      if (statusEl) {
        statusEl.textContent = `${err}`;
        statusEl.style.color = "#fbbf24";
      }
    } finally {
      btn.disabled = false;
      btn.textContent = "Ejecutar Re-TRIM en C:";
    }
  });
})();

(function initDashboardProfiles() {
  const invoke = window.__TAURI__?.core?.invoke;
  if (!invoke) return;

  const statusEl = document.getElementById("dash-profile-status");
  const buttons = document.querySelectorAll("[data-dash-profile]");
  const changesBtn = document.getElementById("btn-profile-changes");
  const closeChangesBtn = document.getElementById("btn-close-changes");
  const changesPanel = document.getElementById("dash-changes-panel");
  const restoreBtn = document.getElementById("btn-profile-restore");

  const PROFILE_KEY = "opti_active_profile";
  const BACKUP_KEY = "opti_profile_backup";

  if (!buttons.length) return;

  function markActive(id) {
    buttons.forEach((b) => {
      b.classList.toggle("is-active", !!id && b.dataset.dashProfile === id);
    });
    const pillText = document.getElementById("topbar-profile-text");
    if (pillText) {
      const names = {
        normal: "Normal",
        gaming: "Gaming seguro",
        competitive: "Competitivo",
      };
      pillText.textContent = names[id] || "Sin perfil";
    }
  }

  function setStatus(msg, color = "#86efac") {
    if (!statusEl) return;
    statusEl.textContent = msg;
    statusEl.style.color = color;
  }

  function readBackup() {
    try {
      const raw = localStorage.getItem(BACKUP_KEY);
      return raw ? JSON.parse(raw) : null;
    } catch {
      return null;
    }
  }

  function syncRestoreBtn() {
    if (!restoreBtn) return;
    restoreBtn.disabled = !readBackup();
  }

  async function captureSnapshot() {
    const [cpu, pcieOff, timer, tweaks] = await Promise.all([
      invoke("get_cpu_tuning_state").catch(() => null),
      invoke("get_pcie_aspm_off").catch(() => false),
      invoke("get_timer_resolution_state").catch(() => null),
      invoke("get_tweaks_state").catch(() => null),
    ]);

    return {
      savedAt: Date.now(),
      profile: localStorage.getItem(PROFILE_KEY) || "",
      powerPlan: tweaks?.high_power ? "high" : "balanced",
      cpu: {
        prioritySeparation: Number(cpu?.priority_separation || 2),
        disableCoreParking: !!cpu?.core_parking_off,
        stableCpuClock: Number(cpu?.min_cpu_pct || 5) >= 100,
      },
      pcieOff: !!pcieOff,
      timer: {
        enable: !!timer?.active,
        targetMs: Number(timer?.current_ms || 1.0) <= 0.6 ? 0.5 : 1.0,
      },
      mpoHags: {
        disableMpo: !!tweaks?.disable_mpo,
        enableHags: !!tweaks?.enable_hags,
      },
      tournament: {
        game_priority: !!tweaks?.low_latency,
        low_latency: !!tweaks?.low_latency,
        safe_services: !!tweaks?.safe_services,
        disable_printing: !!tweaks?.disable_print,
      },
      extras: {
        disableBgApps: !!tweaks?.bg_apps_off,
        disablePowerThrottling: !!tweaks?.power_throttling_off,
        disableTransparency: !!tweaks?.transparency_off,
        limitDefenderCpu: !!tweaks?.defender_cap,
        disableFso: !!tweaks?.fso_off,
      },
      autoStandby: localStorage.getItem("opti_auto_standby") || "0",
      standbyThreshold: localStorage.getItem("opti_standby_threshold") || "85",
    };
  }

  async function restoreSnapshot() {
    const snap = readBackup();
    if (!snap) {
      setStatus("No hay una configuración anterior guardada.", "#fbbf24");
      syncRestoreBtn();
      return;
    }

    buttons.forEach((b) => (b.disabled = true));
    if (restoreBtn) restoreBtn.disabled = true;
    setStatus("Restaurando configuración anterior...", "#cbd5e1");

    try {
      await invoke("set_power_plan", { plan: snap.powerPlan || "balanced" });
      await invoke("apply_cpu_tuning", snap.cpu);
      await invoke("set_pcie_aspm_off", { disableSaving: !!snap.pcieOff });
      await invoke("set_timer_resolution", snap.timer);
      await invoke("apply_mpo_hags", snap.mpoHags);

      if (snap.tournament.safe_services || snap.tournament.low_latency || snap.tournament.disable_printing) {
        await invoke("apply_tournament_tweaks", { options: snap.tournament });
      } else {
        await invoke("restore_tournament_defaults");
      }

      if (
        snap.extras.disableBgApps ||
        snap.extras.disablePowerThrottling ||
        snap.extras.disableTransparency ||
        snap.extras.limitDefenderCpu ||
        snap.extras.disableFso
      ) {
        await invoke("apply_extra_gaming_tweaks", snap.extras);
      } else {
        await invoke("restore_extra_gaming_tweaks");
      }

      localStorage.setItem("opti_auto_standby", snap.autoStandby);
      localStorage.setItem("opti_standby_threshold", snap.standbyThreshold);

      if (snap.profile) {
        localStorage.setItem(PROFILE_KEY, snap.profile);
        markActive(snap.profile);
      } else {
        localStorage.removeItem(PROFILE_KEY);
        markActive("");
      }

      localStorage.removeItem(BACKUP_KEY);
      setStatus("Configuración anterior restaurada.");
    } catch (err) {
      setStatus(`Error al restaurar: ${err}`, "#fbbf24");
    } finally {
      buttons.forEach((b) => (b.disabled = false));
      syncRestoreBtn();
    }
  }

  async function applyProfile(id) {
    buttons.forEach((b) => (b.disabled = true));
    if (restoreBtn) restoreBtn.disabled = true;
    setStatus("Guardando respaldo y aplicando perfil...", "#cbd5e1");

    try {
      const backup = await captureSnapshot();
      localStorage.setItem(BACKUP_KEY, JSON.stringify(backup));

      if (id === "normal") {
        await invoke("set_power_plan", { plan: "balanced" });
        await invoke("apply_cpu_tuning", {
          prioritySeparation: 2,
          disableCoreParking: false,
          stableCpuClock: false,
        });
        await invoke("set_pcie_aspm_off", { disableSaving: false });
        await invoke("set_timer_resolution", { enable: false, targetMs: 1.0 });
        await invoke("apply_mpo_hags", { disableMpo: false, enableHags: false });
        await invoke("restore_tournament_defaults");
        await invoke("restore_extra_gaming_tweaks");
        localStorage.setItem("opti_auto_standby", "0");
        setStatus("Normal aplicado. Puedes volver atrás con Restaurar anterior.");
      } else if (id === "gaming") {
        await invoke("set_power_plan", { plan: "high" });
        await invoke("apply_cpu_tuning", {
          prioritySeparation: 38,
          disableCoreParking: true,
          stableCpuClock: false,
        });
        await invoke("set_pcie_aspm_off", { disableSaving: true });
        await invoke("set_timer_resolution", { enable: true, targetMs: 1.0 });
        await invoke("apply_tournament_tweaks", {
          options: {
            game_priority: true,
            low_latency: true,
            safe_services: false,
            disable_printing: false,
          },
        });
        await invoke("apply_extra_gaming_tweaks", {
          disableBgApps: true,
          disablePowerThrottling: true,
          disableTransparency: true,
          limitDefenderCpu: false,
          disableFso: false,
        });

        const mem = await invoke("get_memory_breakdown").catch(() => null);
        if (mem && mem.used_percent >= 65) {
          await invoke("purge_standby_list");
        }
        localStorage.setItem("opti_auto_standby", "0");
        setStatus("Gaming seguro aplicado. Puedes volver atrás con Restaurar anterior.");
      } else if (id === "competitive") {
        await invoke("set_power_plan", { plan: "high" });
        await invoke("apply_cpu_tuning", {
          prioritySeparation: 38,
          disableCoreParking: true,
          stableCpuClock: true,
        });
        await invoke("set_pcie_aspm_off", { disableSaving: true });
        await invoke("set_timer_resolution", { enable: true, targetMs: 0.5 });
        await invoke("apply_mpo_hags", { disableMpo: true, enableHags: true });
        await invoke("apply_tournament_tweaks", {
          options: {
            game_priority: true,
            low_latency: true,
            safe_services: true,
            disable_printing: false,
          },
        });
        await invoke("apply_extra_gaming_tweaks", {
          disableBgApps: true,
          disablePowerThrottling: true,
          disableTransparency: true,
          limitDefenderCpu: true,
          disableFso: true,
        });

        const mem = await invoke("get_memory_breakdown").catch(() => null);
        if (mem && mem.used_percent >= 65) {
          await invoke("purge_standby_list");
        }
        localStorage.setItem("opti_auto_standby", "1");
        localStorage.setItem("opti_standby_threshold", "85");
        setStatus("Competitivo aplicado. Reinicia si cambiaste MPO/HAGS por primera vez.");
      }

      localStorage.setItem(PROFILE_KEY, id);
      markActive(id);
    } catch (err) {
      setStatus(`Error: ${err}`, "#fbbf24");
    } finally {
      buttons.forEach((b) => (b.disabled = false));
      syncRestoreBtn();
    }
  }

  const saved = localStorage.getItem(PROFILE_KEY);
  if (saved) markActive(saved);
  syncRestoreBtn();

  changesBtn?.addEventListener("click", () => {
    changesPanel?.classList.toggle("hidden");
  });
  closeChangesBtn?.addEventListener("click", () => {
    changesPanel?.classList.add("hidden");
  });
  restoreBtn?.addEventListener("click", restoreSnapshot);

  buttons.forEach((btn) => {
    btn.addEventListener("click", () => applyProfile(btn.dataset.dashProfile));
  });
})();

(function initAdvancedSubtabs() {
  const btns = document.querySelectorAll("[data-adv-tab-btn]");
  const panels = document.querySelectorAll("#view-advanced [data-adv-tab]");
  if (!btns.length || !panels.length) return;

  function showTab(tab) {
    btns.forEach((b) => {
      b.classList.toggle("is-active", b.dataset.advTabBtn === tab);
    });
    panels.forEach((p) => {
      p.classList.toggle("hidden", p.dataset.advTab !== tab);
    });
  }

  btns.forEach((b) => {
    b.addEventListener("click", () => showTab(b.dataset.advTabBtn));
  });

  showTab("diag");
})();

(function initPerformanceSubtabs() {
  const btns = document.querySelectorAll("[data-perf-tab-btn]");
  const cards = document.querySelectorAll("#view-performance .perf-grid > .card");
  if (!btns.length || !cards.length) return;

  function detectTab(card) {
    const title = (card.querySelector("h3")?.textContent || "").toLowerCase();
    if (title.includes("internet") || title.includes("ping") || title.includes("dns")) {
      return "net";
    }
    if (title.includes("restauración") || title.includes("reinicio")) {
      return "safety";
    }
    if (
      title.includes("estabilidad") ||
      title.includes("ultra lite") ||
      title.includes("energía") ||
      title.includes("efectos visuales") ||
      title.includes("menús")
    ) {
      return "system";
    }
    return "gaming";
  }

  cards.forEach((card) => {
    card.dataset.perfTab = detectTab(card);
  });

  function showTab(tab) {
    btns.forEach((b) => {
      b.classList.toggle("is-active", b.dataset.perfTabBtn === tab);
    });
    cards.forEach((c) => {
      c.classList.toggle("hidden", c.dataset.perfTab !== tab);
    });
  }

  btns.forEach((b) => {
    b.addEventListener("click", () => showTab(b.dataset.perfTabBtn));
  });

  showTab("gaming");
})();