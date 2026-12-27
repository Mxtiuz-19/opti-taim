(function () {
  const invoke = window.__TAURI__?.core?.invoke;
  const testBtn = document.getElementById("btn-test-dns");
  const applyFastestBtn = document.getElementById("btn-apply-fastest-dns");
  const statusEl = document.getElementById("dns-status");

  const pingEls = {
    cloudflare: document.getElementById("ping-cloudflare"),
    google: document.getElementById("ping-google"),
    quad9: document.getElementById("ping-quad9"),
  };

  let fastestKey = null;
  let testing = false;

  function setStatus(msg, isError = false) {
    if (!statusEl) return;
    statusEl.textContent = msg;
    statusEl.style.color = isError ? "#f59e0b" : "#a78bfa";
  }

  function updatePingValue(key, ms) {
    const el = pingEls[key];
    if (!el) return;
    if (typeof ms === "number" && ms >= 0) {
      el.textContent = Math.round(ms) + " ms";
    } else {
      el.textContent = "Sin respuesta";
    }
  }

  async function runPingTest() {
    if (!invoke || testing) return;
    testing = true;
    if (testBtn) {
      testBtn.disabled = true;
      testBtn.textContent = "Midiendo...";
    }
    if (applyFastestBtn) applyFastestBtn.disabled = true;
    document.querySelectorAll(".dns-card").forEach(function (card) {
      card.classList.remove("is-fastest");
    });

    setStatus("Midiendo ping a 1.1.1.1, 8.8.8.8 y 9.9.9.9...");

    try {
      const list = await invoke("test_dns_pings");
      let best = null;

      (Array.isArray(list) ? list : []).forEach(function (item) {
        updatePingValue(item.id, item.ms);
        if (typeof item.ms === "number" && (!best || item.ms < best.ms)) {
          best = item;
        }
      });

      if (best) {
        fastestKey = best.id;
        if (applyFastestBtn) applyFastestBtn.disabled = false;
        document
          .querySelector('.dns-card[data-dns="' + best.id + '"]')
          ?.classList.add("is-fastest");
        setStatus("DNS más rápido: " + best.name + " (" + Math.round(best.ms) + " ms).");
      } else {
        fastestKey = null;
        setStatus("No se pudo determinar el DNS más rápido.", true);
      }
    } catch (e) {
      setStatus("Error al medir ping: " + e, true);
    } finally {
      testing = false;
      if (testBtn) {
        testBtn.disabled = false;
        testBtn.textContent = "Medir ping";
      }
    }
  }

  async function applyDns(provider) {
    if (!invoke || !provider) return;
    setStatus(
      provider === "dhcp"
        ? "Restaurando DNS automático (DHCP)..."
        : "Aplicando DNS..."
    );
    try {
      const msg = await invoke("set_dns_provider", { provider });
      setStatus("✓ " + msg);
    } catch (e) {
      setStatus("Error: " + e, true);
    }
  }

  testBtn?.addEventListener("click", runPingTest);

  applyFastestBtn?.addEventListener("click", function () {
    if (!fastestKey) {
      setStatus("Primero pulsa Medir ping.", true);
      return;
    }
    applyDns(fastestKey);
  });

  document.querySelectorAll("[data-set-dns]").forEach(function (btn) {
    btn.addEventListener("click", function () {
      applyDns(btn.dataset.setDns);
    });
  });
})();
