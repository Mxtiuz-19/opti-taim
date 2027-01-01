const { invoke } = window.__TAURI__.core;

const openBtn = document.getElementById("btn-quick-scan");
const modal = document.getElementById("scan-modal");
const closeBtn = document.getElementById("btn-cancel-scan");
const runBtn = document.getElementById("btn-run-scan");

const summaryEl = document.getElementById("scan-summary");
const scoreEl = document.getElementById("health-score");
const deltaEl = document.getElementById("health-delta");
const ringFillEl = document.getElementById("health-ring-fill");

const tempDesc = document.getElementById("opt-temp-desc");
const recycleDesc = document.getElementById("opt-recycle-desc");
const ecoDesc = document.getElementById("opt-eco-desc");
const powerDesc = document.getElementById("opt-power-desc");

const progressWrap = document.getElementById("scan-progress-wrap");
const progressBar = document.getElementById("scan-progress-bar");
const resultsEl = document.getElementById("scan-results");

const optTemp = document.getElementById("opt-temp");
const optDns = document.getElementById("opt-dns");
const optRam = document.getElementById("opt-ram");
const optRecycle = document.getElementById("opt-recycle");
const optEco = document.getElementById("opt-eco");
const optPower = document.getElementById("opt-power");

const profileBtns = document.querySelectorAll(".opt-profile-btn");
const RING_CIRC = 2 * Math.PI * 26;

let heavyPids = [];
let detectedTempMb = 0;
let detectedRecycleMb = 0;
let scoreBefore = 0;

const PROTECTED_NAMES = new Set([
  "system",
  "registry",
  "smss.exe",
  "csrss.exe",
  "wininit.exe",
  "services.exe",
  "lsass.exe",
  "svchost.exe",
  "explorer.exe",
  "pc-optimizer.exe",
  "opti-taim.exe",
  "presentmon.exe",
]);

const KNOWN_GAME_EXES = [
  "fortniteclient-win64-shipping.exe",
  "valorant-win64-shipping.exe",
  "cs2.exe",
  "bloodstrike.exe",
  "robloxplayerbeta.exe",
  "r5apex.exe",
  "gta5.exe",
  "league of legends.exe",
  "overwatch.exe",
  "cod.exe",
];

function readStoredList(key) {
  try {
    const raw = localStorage.getItem(key);
    const parsed = raw ? JSON.parse(raw) : [];
    return Array.isArray(parsed)
      ? parsed.map((x) => String(x).trim().toLowerCase()).filter(Boolean)
      : [];
  } catch {
    return [];
  }
}

function getGameAndWhitelistExes() {
  const customGames = readStoredList("pc_opt_custom_games");
  const whitelist = readStoredList("opti_whitelist");
  return Array.from(new Set([...KNOWN_GAME_EXES, ...customGames, ...whitelist]));
}

function isExcludedProcess(name, excludedSet) {
  const lower = String(name || "").trim().toLowerCase();
  if (!lower) return true;
  const noExt = lower.endsWith(".exe") ? lower.slice(0, -4) : lower;
  return excludedSet.has(lower) || excludedSet.has(noExt);
}

function calcHealthScore(stats, tempMb, tempFiles = 0, recycleMb = 0) {
  if (window.calcRealHealthScore) {
    return window.calcRealHealthScore(stats, { tempMb, tempFiles, recycleMb });
  }
  return Math.max(10, Math.min(100, Math.round(100 - stats.ram_percent * 0.3)));
}

function setScoreRing(score, deltaText) {
  if (scoreEl) scoreEl.textContent = String(score);
  if (deltaEl) deltaEl.textContent = deltaText || "Salud";
  if (ringFillEl) {
    ringFillEl.style.strokeDashoffset = String(RING_CIRC * (1 - score / 100));
    ringFillEl.style.stroke =
      score >= 85 ? "#a78bfa" : score >= 65 ? "#f59e0b" : "#f87171";
  }
}

function updateRunButtonLabel() {
  if (!runBtn) return;
  const checks = [optTemp, optDns, optRam, optRecycle, optEco, optPower];
  const count = checks.filter((c) => c && c.checked && !c.disabled).length;

  let mb = 0;
  if (optTemp?.checked) mb += detectedTempMb;
  if (optRecycle?.checked) mb += detectedRecycleMb;

  if (count === 0) {
    runBtn.textContent = "Selecciona una opción";
    runBtn.disabled = true;
    return;
  }

  runBtn.disabled = false;
  const label = count === 1 ? "optimización" : "optimizaciones";
  runBtn.textContent =
    mb >= 0.5
      ? `Ejecutar ${count} ${label} (~${mb.toFixed(1)} MB)`
      : `Ejecutar ${count} ${label}`;
}

function applyProfile(profile) {
  profileBtns.forEach((b) =>
    b.classList.toggle("active", b.dataset.profile === profile)
  );

  if (profile === "recommended") {
    if (optTemp) optTemp.checked = true;
    if (optDns) optDns.checked = true;
    if (optRam) optRam.checked = true;
    if (optRecycle) optRecycle.checked = false;
    if (optEco) optEco.checked = false;
    if (optPower && !optPower.disabled) optPower.checked = false;
  } else if (profile === "gaming") {
    if (optTemp) optTemp.checked = true;
    if (optDns) optDns.checked = true;
    if (optRam) optRam.checked = true;
    if (optRecycle) optRecycle.checked = false;
    if (optEco) optEco.checked = true;
    if (optPower && !optPower.disabled) optPower.checked = true;
  } else if (profile === "minimal") {
    if (optTemp) optTemp.checked = false;
    if (optDns) optDns.checked = true;
    if (optRam) optRam.checked = true;
    if (optRecycle) optRecycle.checked = false;
    if (optEco) optEco.checked = false;
    if (optPower && !optPower.disabled) optPower.checked = false;
  }

  updateRunButtonLabel();
}

function appendResultRow(icon, text, isWarn = false) {
  if (!resultsEl) return;
  const row = document.createElement("div");
  row.className = "opt-result-row" + (isWarn ? " is-warn" : "");
  row.textContent = icon + " " + text;
  resultsEl.appendChild(row);
}

async function openScanModal() {
  modal.classList.remove("hidden");
  resultsEl.classList.add("hidden");
  resultsEl.innerHTML = "";
  progressWrap.classList.add("hidden");
  if (progressBar) progressBar.style.width = "0%";
  runBtn.disabled = true;
  summaryEl.textContent = "Analizando tu sistema...";
  setScoreRing(0, "...");
  if (scoreEl) scoreEl.textContent = "--";

  try {
    const [report, stats, procs, extras] = await Promise.all([
      invoke("scan_system"),
      invoke("get_system_stats"),
      invoke("get_processes"),
      invoke("scan_extra_cleanup").catch(() => ({ recycle_mb: 0 })),
    ]);

    detectedTempMb = Number(report.temp_mb || 0);
    detectedRecycleMb = Number(extras.recycle_mb || 0);

    window.__lastScanExtras = {
      tempMb: detectedTempMb,
      tempFiles: Number(report.temp_files || 0),
      recycleMb: detectedRecycleMb,
    };
    scoreBefore = calcHealthScore(
      stats,
      detectedTempMb,
      Number(report.temp_files || 0),
      detectedRecycleMb
    );
    setScoreRing(scoreBefore, "Salud");
    summaryEl.textContent = `Diagnóstico listo — RAM ${Math.round(stats.ram_percent)}% • Disco ${Math.round(stats.disk_used_percent)}%`;

    tempDesc.textContent = `${report.temp_files} archivos (${detectedTempMb.toFixed(1)} MB) seguros.`;
    if (recycleDesc) {
      recycleDesc.textContent =
        detectedRecycleMb > 0
          ? `${detectedRecycleMb.toFixed(1)} MB listos para vaciar.`
          : "La papelera está vacía.";
    }
    if (powerDesc && !optPower?.disabled) {
      powerDesc.textContent = `Plan actual: ${report.power_plan}.`;
    }

    const protectedGames = getGameAndWhitelistExes();
    const gameSet = new Set(protectedGames);
    const fullExcludedSet = new Set([...PROTECTED_NAMES, ...protectedGames]);

    const skippedGames = Array.from(
      new Set(
        procs
          .filter((p) => isExcludedProcess(p.name, gameSet))
          .map((p) => p.name)
      )
    );

    const heavy = procs.filter((p) => !isExcludedProcess(p.name, fullExcludedSet));
    const uniqueNames = Array.from(new Set(heavy.map((p) => p.name))).slice(0, 3);
    heavyPids = heavy.slice(0, 6).map((p) => p.pid);

    if (uniqueNames.length > 0) {
      ecoDesc.textContent = skippedGames.length > 0
        ? `Detectados: ${uniqueNames.join(", ")}. Juegos protegidos: ${skippedGames.join(", ")}.`
        : `Detectados: ${uniqueNames.join(", ")}.`;
    } else if (skippedGames.length > 0) {
      ecoDesc.textContent = `Sin apps pesadas elegibles. Protegidos: ${skippedGames.join(", ")}.`;
    } else {
      ecoDesc.textContent = "Sin procesos pesados elegibles.";
    }

    updateRunButtonLabel();
  } catch (err) {
    summaryEl.textContent = `Error al escanear: ${err}`;
  }
}

async function executeQuickFix() {
  runBtn.disabled = true;
  runBtn.textContent = "Optimizando...";
  resultsEl.innerHTML = "";
  resultsEl.classList.remove("hidden");
  progressWrap.classList.remove("hidden");
  if (progressBar) progressBar.style.width = "10%";

  const tasks = [];
  if (optTemp?.checked || optDns?.checked || optEco?.checked || (optPower?.checked && !optPower.disabled)) {
    tasks.push(async () => {
      const res = await invoke("run_quick_fix", {
        options: {
          clean_temp: !!optTemp?.checked,
          flush_dns: !!optDns?.checked,
          eco_heavy_apps: !!optEco?.checked,
          high_performance: !!(optPower?.checked && !optPower.disabled),
          heavy_pids: heavyPids,
          excluded_games: getGameAndWhitelistExes(),
        },
      });
      (res.messages || []).forEach((m) => appendResultRow("✓", m));
    });
  }

  if (optRam?.checked) {
    tasks.push(async () => {
      const boost = await invoke("quick_ram_boost");
      appendResultRow("✓", `RAM liberada: ${boost.message}`);
    });
  }

  if (optRecycle?.checked) {
    tasks.push(async () => {
      const msg = await invoke("run_extra_cleanup", {
        shaders: false,
        thumbnails: false,
        recycle: true,
      });
      appendResultRow("✓", msg);
    });
  }

  let done = 0;
  for (const task of tasks) {
    try {
      await task();
    } catch (err) {
      appendResultRow("⚠", String(err), true);
    }
    done++;
    if (progressBar) {
      progressBar.style.width = Math.round((done / Math.max(1, tasks.length)) * 100) + "%";
    }
  }

  try {
    const afterStats = await invoke("get_system_stats");
    const afterTempMb = optTemp?.checked ? 0 : detectedTempMb;
    const afterRecycleMb = optRecycle?.checked ? 0 : detectedRecycleMb;
    window.__lastScanExtras = { tempMb: afterTempMb, tempFiles: 0, recycleMb: afterRecycleMb };
    const scoreAfter = calcHealthScore(afterStats, afterTempMb, 0, afterRecycleMb);
    const diff = scoreAfter - scoreBefore;
    setScoreRing(scoreAfter, diff > 0 ? `${scoreBefore} → ${scoreAfter}` : "Listo ✓");
    summaryEl.textContent = `Optimización terminada — RAM ${Math.round(afterStats.ram_percent)}% • Disco ${Math.round(afterStats.disk_used_percent)}%`;
  } catch (_) {}

  updateRunButtonLabel();
}

[optTemp, optDns, optRam, optRecycle, optEco, optPower].forEach((chk) => {
  chk?.addEventListener("change", () => {
    profileBtns.forEach((b) => b.classList.remove("active"));
    updateRunButtonLabel();
  });
});

profileBtns.forEach((btn) => {
  btn.addEventListener("click", () => applyProfile(btn.dataset.profile));
});

openBtn?.addEventListener("click", openScanModal);
closeBtn?.addEventListener("click", () => modal.classList.add("hidden"));
modal?.addEventListener("click", (e) => {
  if (e.target === modal) modal.classList.add("hidden");
});
runBtn?.addEventListener("click", executeQuickFix);