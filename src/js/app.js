const navButtons = document.querySelectorAll(".nav-btn");
const views = document.querySelectorAll(".view");

const _tabState = {};

window.runTabLoad = async function (key, loader, cooldownMs = 8000, force = false) {
  const st = _tabState[key] || { loading: false, lastRun: 0 };
  const now = Date.now();
  if (st.loading) return;
  if (!force && now - st.lastRun < cooldownMs) return;

  st.loading = true;
  _tabState[key] = st;
  try {
    await loader();
    st.lastRun = Date.now();
  } finally {
    st.loading = false;
  }
};

export function switchView(target) {
  navButtons.forEach((btn) =>
    btn.classList.toggle("active", btn.dataset.view === target)
  );
  views.forEach((view) =>
    view.classList.toggle("active", view.id === `view-${target}`)
  );
}

navButtons.forEach((button) => {
  button.addEventListener("click", () => switchView(button.dataset.view));
});

document
  .getElementById("btn-go-processes")
  ?.addEventListener("click", () => switchView("processes"));

document
  .getElementById("btn-open-scan-2")
  ?.addEventListener("click", () => {
    document.getElementById("btn-quick-scan")?.click();
  });

  window.calcRealHealthScore = function (stats, extras = {}) {
  const cpu = Math.max(0, Math.min(100, Number(stats?.cpu_usage || 0)));
  const ram = Math.max(0, Math.min(100, Number(stats?.ram_percent || 0)));
  const disk = Math.max(0, Math.min(100, Number(stats?.disk_used_percent || 0)));
  const uptimeHours = Number(stats?.uptime_secs || 0) / 3600;

  const tempMb = Math.max(0, Number(extras.tempMb || 0));
  const tempFiles = Math.max(0, Number(extras.tempFiles || 0));
  const recycleMb = Math.max(0, Number(extras.recycleMb || 0));

  let score = 100;
  score -= cpu * 0.22;
  score -= Math.max(0, (ram - 20) * 0.35);
  score -= Math.max(0, (disk - 25) * 0.25);
  score -= Math.min(10, tempMb / 120 + tempFiles / 400);
  score -= Math.min(5, recycleMb / 250);
  score -= Math.min(4, uptimeHours / 12);

  return Math.max(10, Math.min(100, Math.round(score)));
};