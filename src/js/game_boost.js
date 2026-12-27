(function () {
  const invoke =
    (window.__TAURI__ && window.__TAURI__.core && window.__TAURI__.core.invoke) ||
    (window.__TAURI__ && window.__TAURI__.invoke);

  const KEY_ENABLED = "pc_opt_game_boost";
  const KEY_ECO = "pc_opt_game_eco";
  const KEY_CUSTOM = "pc_opt_custom_games";

  function byId(...ids) {
    for (const id of ids) {
      const el = document.getElementById(id);
      if (el) return el;
    }
    return null;
  }

  function loadCustomGames() {
    try {
      const raw = localStorage.getItem(KEY_CUSTOM);
      const parsed = raw ? JSON.parse(raw) : [];
      return Array.isArray(parsed)
        ? parsed.map((g) => String(g).trim().toLowerCase()).filter(Boolean)
        : [];
    } catch {
      return [];
    }
  }

  function saveCustomGames(list) {
    localStorage.setItem(KEY_CUSTOM, JSON.stringify(list));
  }

  let gbTimer = null;
  let gbBusy = false;

  function initGameBoost() {
    const toggleEl = byId("chk-auto-game-boost", "game-boost-toggle");
    const ecoEl = byId("chk-game-boost-eco", "game-eco-toggle");
    const statusEl = byId("game-boost-status", "gb-status", "game-status");
    const restoreBtn = byId("btn-restore-game-boost", "btn-game-restore", "gb-restore-btn");
    const customInput = byId("custom-game-input", "gb-custom-input");
    const customAddBtn = byId("btn-add-custom-game", "gb-add-custom");
    const customListEl = byId("custom-games-list", "gb-custom-list");

    function setStatus(text) {
      if (statusEl) statusEl.textContent = text;
    }

    function renderCustomGames() {
      if (!customListEl) return;
      customListEl.textContent = "";
      const games = loadCustomGames();
      for (const exe of games) {
        const chip = document.createElement("span");
        chip.className = "chip";
        chip.textContent = exe + " ";

        const removeBtn = document.createElement("button");
        removeBtn.type = "button";
        removeBtn.textContent = "×";
        removeBtn.style.marginLeft = "4px";
        removeBtn.addEventListener("click", () => {
          const next = loadCustomGames().filter((g) => g !== exe);
          saveCustomGames(next);
          renderCustomGames();
        });

        chip.appendChild(removeBtn);
        customListEl.appendChild(chip);
      }
    }

    async function runCheck() {
      if (!invoke || gbBusy || !toggleEl || !toggleEl.checked) return;
      gbBusy = true;
      try {
        const res = await invoke("check_game_boost", {
          ecoBg: !!(ecoEl && ecoEl.checked),
          extraGames: loadCustomGames(),
          autoPower: localStorage.getItem("opti_game_auto_power") === "1",
        });
        if (res && res.message) {
          setStatus(res.message);
        } else if (res && res.active_game) {
          setStatus("Juego activo: " + res.active_game + " (prioridad Alta).");
        } else {
          setStatus("Vigilando juegos cada 6s... Ninguno abierto.");
        }
      } catch (err) {
        setStatus("Error en detección: " + String(err));
      } finally {
        gbBusy = false;
      }
    }

    function syncState() {
      if (gbTimer) {
        clearInterval(gbTimer);
        gbTimer = null;
      }
      if (toggleEl && toggleEl.checked) {
        setStatus("Vigilando juegos cada 6s...");
        runCheck();
        gbTimer = setInterval(runCheck, 6000);
      } else {
        setStatus("Esperando que actives la detección...");
      }
    }

    // Restaurar estado guardado al abrir la app
    if (toggleEl) {
      const saved = localStorage.getItem(KEY_ENABLED);
      if (saved === "1") toggleEl.checked = true;
      if (saved === "0") toggleEl.checked = false;

      toggleEl.addEventListener("change", () => {
        localStorage.setItem(KEY_ENABLED, toggleEl.checked ? "1" : "0");
        syncState();
      });
    }

    if (ecoEl) {
      const savedEco = localStorage.getItem(KEY_ECO);
      if (savedEco === "1") ecoEl.checked = true;
      if (savedEco === "0") ecoEl.checked = false;

      ecoEl.addEventListener("change", () => {
        localStorage.setItem(KEY_ECO, ecoEl.checked ? "1" : "0");
        if (toggleEl && toggleEl.checked) runCheck();
      });
    }

    if (restoreBtn) {
      restoreBtn.addEventListener("click", async () => {
        if (!invoke) {
          setStatus("Tauri no está disponible en esta ventana.");
          return;
        }
        const originalText = restoreBtn.textContent;
        restoreBtn.disabled = true;
        restoreBtn.textContent = "Restaurando...";
        setStatus("Restaurando prioridades...");
        try {
          const msg = await invoke("restore_game_boost");
          setStatus(msg || "Prioridades restauradas a Normal.");
          restoreBtn.textContent = "Restaurado ✓";
          setTimeout(() => {
            restoreBtn.textContent = originalText;
          }, 1800);
        } catch (err) {
          setStatus("No se pudo restaurar: " + String(err));
          restoreBtn.textContent = originalText;
        } finally {
          restoreBtn.disabled = false;
        }
      });
    }

    if (customAddBtn && customInput) {
      customAddBtn.addEventListener("click", () => {
        let exe = customInput.value.trim().toLowerCase();
        if (!exe) return;
        if (!exe.endsWith(".exe")) exe += ".exe";
        const games = loadCustomGames();
        if (!games.includes(exe)) {
          games.push(exe);
          saveCustomGames(games);
          renderCustomGames();
        }
        customInput.value = "";
      });
    }

    renderCustomGames();
    syncState();
  }

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", initGameBoost);
  } else {
    initGameBoost();
  }
})();

// Sincronizar el indicador en vivo del header con el estado de Juegos
(function initTopbarLivePill() {
  const pill = document.getElementById("topbar-live-pill");
  const textEl = document.getElementById("topbar-live-text");
  const statusEl = document.getElementById("game-boost-status");
  if (!pill || !textEl) return;

  pill.addEventListener("click", () => {
    const gamesBtn = document.querySelector('.nav-btn[data-view="games"]');
    if (gamesBtn) gamesBtn.click();
  });

  function updatePill() {
    const msg = statusEl ? statusEl.textContent || "" : "";
    const match = msg.match(/Juego activo:\s*([^(\.]+)/i);
    if (match && match[1]) {
      textEl.textContent = "Jugando: " + match[1].trim();
      pill.classList.add("is-gaming");
    } else {
      textEl.textContent = "Listo";
      pill.classList.remove("is-gaming");
    }
  }

  if (statusEl) {
    new MutationObserver(updatePill).observe(statusEl, {
      childList: true,
      characterData: true,
      subtree: true,
    });
  }
  updatePill();
})();