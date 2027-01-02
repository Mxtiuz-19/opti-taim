const { invoke } = window.__TAURI__.core;

const cpuPercentEl = document.getElementById("cpu-percent");
const cpuBarEl = document.getElementById("cpu-bar");
const cpuMetaEl = document.getElementById("cpu-meta");
const ramPercentEl = document.getElementById("ram-percent");
const ramBarEl = document.getElementById("ram-bar");
const ramDetailEl = document.getElementById("ram-detail");
const diskPercentEl = document.getElementById("disk-percent");
const diskBarEl = document.getElementById("disk-bar");
const diskDetailEl = document.getElementById("disk-detail");

const heroRingEl = document.getElementById("hero-ring-fill");
const heroScoreEl = document.getElementById("hero-score");
const heroTitleEl = document.getElementById("hero-title");
const specCpuEl = document.getElementById("spec-cpu");
const specRamEl = document.getElementById("spec-ram");
const specOsEl = document.getElementById("spec-os");
const specUptimeEl = document.getElementById("spec-uptime");

const tbody = document.getElementById("proc-tbody");
const searchInput = document.getElementById("proc-search");
const statusEl = document.getElementById("proc-status");

const RING_CIRCUMFERENCE = 2 * Math.PI * 42;
let cachedProcesses = [];
let isSelectOpen = false;
let statsLoading = false;
let procsLoading = false;
const expandedGroups = new Set();
const iconCache = new Map();
const iconLoading = new Set();

function formatUptime(secs) {
  const h = Math.floor(secs / 3600);
  const m = Math.floor((secs % 3600) / 60);
  return h > 0 ? `${h} h ${m} min` : `${m} min`;
}

function updateHeroScore(stats) {
  const extras = window.__lastScanExtras || {};
  const score = window.calcRealHealthScore
    ? window.calcRealHealthScore(stats, extras)
    : 100;

  heroScoreEl.textContent = `${score}`;
  const offset = RING_CIRCUMFERENCE * (1 - score / 100);
  heroRingEl.style.strokeDashoffset = `${offset}`;
  heroRingEl.style.stroke =
    score >= 80 ? "var(--accent)" : score >= 55 ? "#f59e0b" : "#f87171";

  const labelEl = document.getElementById("hero-score-label");
  const subtitleEl = document.getElementById("hero-subtitle");
  const scanBtn = document.getElementById("btn-quick-scan");

  if (score >= 80) {
    heroTitleEl.textContent = "Tu PC está en buen estado";
    if (labelEl) labelEl.textContent = "Bueno";
  } else if (score >= 55) {
    heroTitleEl.textContent = "Aún puedes ganar rendimiento";
    if (labelEl) labelEl.textContent = "Mejorable";
  } else {
    heroTitleEl.textContent = "Conviene optimizar ahora";
    if (labelEl) labelEl.textContent = "Atención";
  }

  let pending = 3;
  if (stats.ram_percent >= 70 && stats.disk_used_percent >= 80) {
    pending = 5;
  } else if (stats.ram_percent >= 70 || stats.disk_used_percent >= 80) {
    pending = 4;
  }

  if (subtitleEl) {
    subtitleEl.textContent = `${pending} mejoras disponibles para revisar antes de aplicar.`;
  }
  if (scanBtn) {
    scanBtn.textContent = `Ver ${pending} mejoras`;
  }
}

async function updateStats() {
  const dashView = document.getElementById("view-dashboard");
  if (document.hidden || !dashView?.classList.contains("active") || statsLoading) return;
  statsLoading = true;
  try {
    const s = await invoke("get_system_stats");
    const cpu = Math.min(100, Math.round(s.cpu_usage));
    const ram = Math.min(100, Math.round(s.ram_percent));
    const disk = Math.min(100, Math.round(s.disk_used_percent));

    cpuPercentEl.textContent = `${cpu}`;
    if (cpuBarEl) cpuBarEl.style.width = `${cpu}%`;
    cpuMetaEl.textContent = `${s.cpu_cores} hilos lógicos`;

    ramPercentEl.textContent = `${ram}`;
    if (ramBarEl) ramBarEl.style.width = `${ram}%`;
    ramDetailEl.textContent = `${s.ram_used_gb.toFixed(1)} GB / ${s.ram_total_gb.toFixed(1)} GB`;

    window.pushPerfCharts?.(s.cpu_usage, s.ram_percent);

    diskPercentEl.textContent = `${disk}`;
    if (diskBarEl) diskBarEl.style.width = `${disk}%`;
    const diskRing = document.getElementById("disk-ring-fill");
    if (diskRing) {
      const circ = 2 * Math.PI * 25;
      diskRing.style.strokeDashoffset = `${circ * (1 - disk / 100)}`;
      diskRing.style.stroke =
        disk >= 90 ? "#f87171" : disk >= 75 ? "#f59e0b" : "#34d399";
    }
    const usedGb = Number(s.disk_used_gb || 0).toFixed(0);
    const freeGb = Number(s.disk_free_gb || 0).toFixed(0);
    diskDetailEl.textContent = `${usedGb} GB usados · ${freeGb} GB libres`;

    specCpuEl.textContent = s.cpu_brand;
    specCpuEl.title = s.cpu_brand;
    specRamEl.textContent = `${s.ram_total_gb.toFixed(1)} GB`;
    specOsEl.textContent = s.os_name;
    specUptimeEl.textContent = formatUptime(s.uptime_secs);

    updateHeroScore(s);
  } catch (err) {
    console.error("Error leyendo estadísticas:", err);
  } finally {
    statsLoading = false;
  }
}

function getIconHtml(exePath, name) {
  const dataUrl = iconCache.get(exePath);
  if (dataUrl) {
    return `<img class="proc-icon" src="${dataUrl}" alt="" />`;
  }
  const initial = (name[0] || "?").toUpperCase();
  return `<span class="proc-icon-fallback">${initial}</span>`;
}

async function fetchMissingIcons(groups) {
  let updated = false;
  for (const g of groups) {
    const path = g.exePath;
    if (!path || iconCache.has(path) || iconLoading.has(path)) continue;
    iconLoading.add(path);
    try {
      const dataUrl = await invoke("get_process_icon", { exePath: path });
      iconCache.set(path, dataUrl || null);
      if (dataUrl) updated = true;
    } catch {
      iconCache.set(path, null);
    } finally {
      iconLoading.delete(path);
    }
  }
  if (updated && !isSelectOpen) renderProcesses();
}

function buildGroups(processes) {
  const map = new Map();
  for (const p of processes) {
    const key = p.name.toLowerCase();
    if (!map.has(key)) {
      map.set(key, {
        key,
        name: p.name,
        exePath: p.exe_path || "",
        totalRam: 0,
        totalCpu: 0,
        items: [],
      });
    }
    const g = map.get(key);
    g.totalRam += p.memory_mb;
    g.totalCpu += p.cpu_usage;
    if (!g.exePath && p.exe_path) g.exePath = p.exe_path;
    g.items.push(p);
  }
  return Array.from(map.values()).sort((a, b) => b.totalRam - a.totalRam);
}

function buildPrioritySelect(pid, current, isGroup = false) {
  const opts = [
    ["Idle", "Baja"],
    ["BelowNormal", "Debajo"],
    ["Normal", "Normal"],
    ["AboveNormal", "Encima"],
    ["High", "Alta"],
  ];
  const optionsHtml = opts
    .map(
      ([val, label]) =>
        `<option value="${val}" ${current === val ? "selected" : ""}>${label}</option>`
    )
    .join("");
  return `<select class="prio-select" data-pid="${pid}" ${
    isGroup ? 'title="Aplica al proceso principal"' : ""
  }>${optionsHtml}</select>`;
}

function renderProcesses() {
  if (!tbody || isSelectOpen) return;

  const query = (searchInput?.value || "").toLowerCase().trim();
  const groups = buildGroups(cachedProcesses).filter((g) =>
    g.name.toLowerCase().includes(query)
  );

  fetchMissingIcons(groups);

  const rows = [];
  for (const g of groups) {
    const isGroup = g.items.length > 1;
    const isOpen = expandedGroups.has(g.key);
    const firstPid = g.items[0].pid;

    const arrowHtml = isGroup
      ? `<button type="button" class="toggle-btn" data-toggle="${g.key}">${isOpen ? "▾" : "▸"}</button>`
      : `<span class="toggle-spacer"></span>`;
    const badgeHtml = isGroup ? `<span class="proc-count">(${g.items.length})</span>` : "";

    rows.push(`
      <tr class="group-row">
        <td>
          <div class="proc-cell">
            ${arrowHtml}
            ${getIconHtml(g.exePath, g.name)}
            <span class="proc-name" title="${g.name}">${g.name}</span>
            ${badgeHtml}
          </div>
        </td>
        <td class="col-num">${isGroup ? "Grupo" : firstPid}</td>
        <td class="col-num">${g.totalRam.toFixed(1)} MB</td>
        <td class="col-num">${g.totalCpu.toFixed(1)}%</td>
        <td>${buildPrioritySelect(firstPid, g.items[0].priority, isGroup)}</td>
        <td><button type="button" class="btn-eco" data-eco-pid="${firstPid}">Activar</button></td>
      </tr>
    `);

    if (isGroup && isOpen) {
      for (const item of g.items) {
        rows.push(`
          <tr class="sub-row">
            <td>
              <div class="proc-cell sub-indent">
                ${getIconHtml(item.exe_path || g.exePath, item.name)}
                <span class="proc-name">${item.name}</span>
              </div>
            </td>
            <td class="col-num">${item.pid}</td>
            <td class="col-num">${item.memory_mb.toFixed(1)} MB</td>
            <td class="col-num">${item.cpu_usage.toFixed(1)}%</td>
            <td>${buildPrioritySelect(item.pid, item.priority)}</td>
            <td><button type="button" class="btn-eco" data-eco-pid="${item.pid}">Activar</button></td>
          </tr>
        `);
      }
    }
  }

  tbody.innerHTML = rows.join("");
}

async function updateProcesses() {
  const procView = document.getElementById("view-processes");
  if (document.hidden || !procView?.classList.contains("active") || isSelectOpen || procsLoading) return;

  procsLoading = true;
  try {
    cachedProcesses = await invoke("get_processes");
    renderProcesses();
  } catch (err) {
    console.error("Error leyendo procesos:", err);
  } finally {
    procsLoading = false;
  }
}

async function applyPriority(pid, priority) {
  try {
    const msg = await invoke("set_process_priority", {
      pid: Number(pid),
      priority,
    });
    const target = cachedProcesses.find((p) => p.pid === Number(pid));
    if (target) target.priority = priority;
    renderProcesses();
    statusEl.textContent = `✓ ${msg}`;
    statusEl.style.color = "#10b981";
  } catch (err) {
    statusEl.textContent = `⚠ ${err}`;
    statusEl.style.color = "#f59e0b";
  }
}

tbody?.addEventListener("focusin", (e) => {
  if (e.target.closest(".prio-select")) isSelectOpen = true;
});
tbody?.addEventListener("focusout", (e) => {
  if (e.target.closest(".prio-select")) isSelectOpen = false;
});
tbody?.addEventListener("change", (e) => {
  const select = e.target.closest(".prio-select");
  if (!select) return;
  applyPriority(select.dataset.pid, select.value);
  select.blur();
  isSelectOpen = false;
});
tbody?.addEventListener("click", (e) => {
  const toggle = e.target.closest(".toggle-btn");
  if (toggle) {
    const key = toggle.dataset.toggle;
    if (expandedGroups.has(key)) expandedGroups.delete(key);
    else expandedGroups.add(key);
    isSelectOpen = false;
    renderProcesses();
    return;
  }
  const btn = e.target.closest(".btn-eco");
  if (!btn) return;
  applyPriority(btn.dataset.ecoPid, "Idle");
});

searchInput?.addEventListener("input", renderProcesses);

document.querySelector('[data-view="processes"]')?.addEventListener("click", () => {
  window.runTabLoad("processes", updateProcesses, 2500);
});
document.getElementById("btn-go-processes")?.addEventListener("click", () => {
  window.runTabLoad("processes", updateProcesses, 2500);
});

updateStats();
setInterval(updateStats, 2000);
setInterval(updateProcesses, 3000);

document.addEventListener("visibilitychange", () => {
  if (!document.hidden) {
    updateStats();
    updateProcesses();
  }
});
document.querySelector('[data-view="dashboard"]')?.addEventListener("click", updateStats);