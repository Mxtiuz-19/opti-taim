(function () {
  const invoke = window.__TAURI__?.core?.invoke;
  const tbody = document.getElementById("svc-tbody");
  const statusEl = document.getElementById("svc-status");
  const searchEl = document.getElementById("svc-search");
  const refreshBtn = document.getElementById("btn-refresh-svc");
  const filterBtns = document.querySelectorAll(".svc-pill");

  let allServices = [];
  let activeFilter = "all";

  function renderServices() {
    if (!tbody) return;
    const q = (searchEl?.value || "").trim().toLowerCase();

    const filtered = allServices.filter(function (s) {
      if (activeFilter !== "all" && s.status !== activeFilter) return false;
      if (!q) return true;
      return (
        s.display_name.toLowerCase().includes(q) ||
        s.name.toLowerCase().includes(q)
      );
    });

    tbody.innerHTML = "";

    filtered.forEach(function (svc) {
      const tr = document.createElement("tr");

      const tdName = document.createElement("td");
      const wrap = document.createElement("div");
      wrap.className = "svc-name-cell";
      const strong = document.createElement("strong");
      strong.textContent = svc.display_name;
      const small = document.createElement("span");
      small.className = "svc-tech";
      small.textContent = svc.name;
      wrap.appendChild(strong);
      wrap.appendChild(small);
      tdName.appendChild(wrap);

      const tdStatus = document.createElement("td");
      const badge = document.createElement("span");
      const isRunning = svc.status === "Running";
      badge.className = "svc-badge " + (isRunning ? "running" : "stopped");
      badge.textContent = isRunning ? "En ejecución" : "Detenido";
      tdStatus.appendChild(badge);

      const tdStart = document.createElement("td");
      const sel = document.createElement("select");
      sel.className = "prio-select svc-select";
      [
        ["Automatic", "Automático"],
        ["Manual", "Manual"],
        ["Disabled", "Deshabilitado"],
      ].forEach(function (pair) {
        const opt = document.createElement("option");
        opt.value = pair[0];
        opt.textContent = pair[1];
        if (svc.start_type === pair[0]) opt.selected = true;
        sel.appendChild(opt);
      });

      sel.addEventListener("change", async function () {
        const nextType = sel.value;
        try {
          const msg = await invoke("set_service_start_type", {
            name: svc.name,
            startType: nextType,
          });
          svc.start_type = nextType;
          if (statusEl) statusEl.textContent = msg;
        } catch (err) {
          sel.value = svc.start_type;
          if (statusEl) statusEl.textContent = "Error: " + err;
        }
      });
      tdStart.appendChild(sel);

      const tdAct = document.createElement("td");
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = isRunning ? "btn-eco svc-stop" : "btn-eco svc-start";
      btn.textContent = isRunning ? "Detener" : "Iniciar";
      btn.addEventListener("click", async function () {
        btn.disabled = true;
        const action = isRunning ? "stop" : "start";
        try {
          const msg = await invoke("set_service_state", { name: svc.name, action });
          if (statusEl) statusEl.textContent = msg;
          await window.runTabLoad("services", loadServices, 0, true);
        } catch (err) {
          if (statusEl) statusEl.textContent = "Error: " + err;
          btn.disabled = false;
        }
      });
      tdAct.appendChild(btn);

      tr.appendChild(tdName);
      tr.appendChild(tdStatus);
      tr.appendChild(tdStart);
      tr.appendChild(tdAct);
      tbody.appendChild(tr);
    });

    if (statusEl && allServices.length) {
      statusEl.textContent = "Mostrando " + filtered.length + " de " + allServices.length + " servicios.";
    }
  }

  async function loadServices() {
    if (!invoke) return;
    if (statusEl) statusEl.textContent = "Cargando servicios de Windows...";
    try {
      allServices = await invoke("get_services");
      renderServices();
    } catch (e) {
      if (statusEl) statusEl.textContent = "Error cargando servicios: " + e;
    }
  }

  filterBtns.forEach(function (btn) {
    btn.addEventListener("click", function () {
      filterBtns.forEach(function (b) {
        b.classList.remove("active");
      });
      btn.classList.add("active");
      activeFilter = btn.dataset.filter || "all";
      renderServices();
    });
  });

  searchEl?.addEventListener("input", renderServices);
  refreshBtn?.addEventListener("click", () => {
    window.runTabLoad("services", loadServices, 0, true);
  });

  document.querySelector('[data-view="services"]')?.addEventListener("click", () => {
    window.runTabLoad("services", loadServices, 10000);
  });
})();
