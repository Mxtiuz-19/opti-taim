(function () {
  const invoke = window.__TAURI__?.core?.invoke;
  const listEl = document.getElementById("startup-list");
  const statusEl = document.getElementById("startup-status");
  const refreshBtn = document.getElementById("btn-refresh-startup");

  function escapeHtml(str) {
    const div = document.createElement("div");
    div.textContent = String(str ?? "");
    return div.innerHTML;
  }

  async function loadStartup() {
    if (!invoke || !listEl) return;
    listEl.innerHTML = '<p class="muted">Cargando programas de inicio...</p>';

    try {
      const items = await invoke("get_startup_items");
      if (!items || !items.length) {
        listEl.innerHTML = '<p class="muted">No se encontraron programas en las claves Run.</p>';
        return;
      }

      listEl.innerHTML = items
        .map(function (item) {
          const safeName = escapeHtml(item.name);
          const safeCmd = escapeHtml(item.command);
          const safeScope = escapeHtml(item.scope);
          const checked = item.enabled ? "checked" : "";
          return (
            '<label class="toggle-row startup-row">' +
              '<div class="toggle-text">' +
                '<strong>' + safeName + ' <span class="scope-badge">' + safeScope + '</span></strong>' +
                '<span class="startup-cmd" title="' + safeCmd + '">' + safeCmd + '</span>' +
              '</div>' +
              '<input type="checkbox" data-scope="' + safeScope + '" data-name="' + safeName + '" ' + checked + ' />' +
              '<span class="switch"></span>' +
            '</label>'
          );
        })
        .join("");

      listEl.querySelectorAll('input[type="checkbox"]').forEach(function (chk) {
        chk.addEventListener("change", async function () {
          const scope = chk.dataset.scope;
          const name = chk.dataset.name;
          const enabled = chk.checked;
          try {
            const msg = await invoke("set_startup_enabled", { scope, name, enabled });
            if (statusEl) statusEl.textContent = msg;
          } catch (err) {
            chk.checked = !enabled;
            if (statusEl) statusEl.textContent = "Error: " + err;
          }
        });
      });
    } catch (e) {
      listEl.innerHTML = '<p class="muted">Error cargando inicio: ' + escapeHtml(e) + '</p>';
    }
  }

  refreshBtn?.addEventListener("click", () => {
    window.runTabLoad("startup", loadStartup, 0, true);
  });

  document.querySelector('[data-view="startup"]')?.addEventListener("click", () => {
    window.runTabLoad("startup", loadStartup, 10000);
  });
})();
