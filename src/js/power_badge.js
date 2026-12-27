(function () {
  const invoke = window.__TAURI__?.core?.invoke;
  const openBtn = document.getElementById("btn-quick-scan");
  const powerChk = document.getElementById("opt-power");
  const powerRow = document.getElementById("opt-power-row");
  const powerBadge = document.getElementById("opt-power-badge");
  const powerDesc = document.getElementById("opt-power-desc");

  async function syncPowerBadge() {
    if (!invoke || !powerChk) return;
    try {
      const plan = String((await invoke("get_power_plan")) ?? "");
      const low = plan.toLowerCase();
      const isAlreadyHigh =
        low.includes("alto") ||
        low.includes("high") ||
        low.includes("extremo") ||
        low.includes("ultimate") ||
        low.includes("máximo") ||
        low.includes("maximo");

      if (isAlreadyHigh) {
        powerChk.checked = false;
        powerChk.disabled = true;
        powerRow?.classList.add("is-disabled");
        powerBadge?.classList.remove("hidden");
        if (powerDesc) powerDesc.textContent = "Plan actual: " + plan + " (no requiere cambios).";
      } else {
        powerChk.disabled = false;
        powerRow?.classList.remove("is-disabled");
        powerBadge?.classList.add("hidden");
        if (powerDesc) powerDesc.textContent = "Plan actual: " + (plan || "Equilibrado") + ".";
      }
    } catch (_) {
      powerBadge?.classList.add("hidden");
    }
  }

  openBtn?.addEventListener("click", syncPowerBadge);
})();
