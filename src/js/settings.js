(function () {
    const invoke = window.__TAURI__?.core?.invoke;

    const THEMES = {
        obsidian: "#a78bfa",
        cyber: "#22d3ee",
        emerald: "#34d399",
        minimal: "#e2e8f0",
    };

    function applyTheme(theme) {
        const t = THEMES[theme] ? theme : "obsidian";
        document.body.dataset.theme = t;
        document.documentElement.style.setProperty("--accent", THEMES[t]);
        localStorage.setItem("opti_theme", t);
        document.querySelectorAll(".theme-chip").forEach(function (chip) {
            chip.classList.toggle("active", chip.dataset.theme === t);
        });
    }

    document.querySelectorAll(".theme-chip").forEach(function (chip) {
        chip.addEventListener("click", function () {
            applyTheme(chip.dataset.theme);
        });
    });

    applyTheme(localStorage.getItem("opti_theme") || "obsidian");

    // --- HUD Studio ---
    // --- HUD Studio ---
    const HUD_KEY = "opti_hud_config";
    const defaultHud = {
        metrics: ["cpu", "ram", "ping", "fps", "boost"],
        layout: "horizontal",
        corner: "top-left",
        opacity: 94,
        scale: 100,
    };

    let hudCfg = { ...defaultHud };
    try {
        const saved = JSON.parse(localStorage.getItem(HUD_KEY) || "null");
        if (saved) hudCfg = { ...defaultHud, ...saved };
    } catch (_) { }

    const hudPreview = document.getElementById("hud-preview");
    const hudLayout = document.getElementById("hud-layout");
    const hudCorner = document.getElementById("hud-corner");
    const hudOpacity = document.getElementById("hud-opacity");
    const hudOpacityVal = document.getElementById("hud-opacity-val");
    const hudSize = document.getElementById("hud-size");
    const hudSizeVal = document.getElementById("hud-size-val");
    const hudChks = document.querySelectorAll(".hud-metric-chk");

    function syncHudPreview() {
        const scalePct = Math.min(140, Math.max(75, Number(hudCfg.scale || 100)));
        const scale = scalePct / 100;
        hudCfg.scale = scalePct;

        if (hudLayout) hudLayout.value = hudCfg.layout;
        if (hudCorner) hudCorner.value = hudCfg.corner;
        if (hudOpacity) hudOpacity.value = String(hudCfg.opacity);
        if (hudOpacityVal) hudOpacityVal.textContent = hudCfg.opacity + "%";
        if (hudSize) hudSize.value = String(scalePct);
        if (hudSizeVal) hudSizeVal.textContent = scalePct + "%";

        hudChks.forEach(function (chk) {
            chk.checked = hudCfg.metrics.includes(chk.value);
        });

        if (hudPreview) {
            hudPreview.classList.toggle("is-vertical", hudCfg.layout === "vertical");
            hudPreview.style.opacity = String(hudCfg.opacity / 100);
            hudPreview.style.transform = "scale(" + scale + ")";
            hudPreview.style.transformOrigin = "center";
            hudPreview.querySelectorAll("[data-hud-item]").forEach(function (el) {
                const key = el.getAttribute("data-hud-item");
                el.style.display = hudCfg.metrics.includes(key) ? "" : "none";
            });
        }

        localStorage.setItem(HUD_KEY, JSON.stringify(hudCfg));
        if (invoke) {
            const vertical = hudCfg.layout === "vertical";
            const widths = { cpu: 86, ram: 86, ping: 92, fps: 72, boost: 76 };
            const baseW = vertical
                ? 152
                : Math.max(
                    96,
                    26 +
                    hudCfg.metrics.reduce(function (sum, key) {
                        return sum + (widths[key] || 75);
                    }, 0)
                );
            const hasBoost = hudCfg.metrics.includes("boost");
            const baseH = vertical
                ? Math.max(48, 22 + hudCfg.metrics.length * 26 + (hasBoost ? 14 : 0))
                : 44;

            invoke("apply_hud_layout", {
                corner: hudCfg.corner,
                vertical,
                width: Math.round(baseW * scale),
                height: Math.round(baseH * scale),
            }).catch(function () { });
        }
    }

    hudChks.forEach(function (chk) {
        chk.addEventListener("change", function () {
            const next = Array.from(hudChks)
                .filter(function (c) { return c.checked; })
                .map(function (c) { return c.value; });
            hudCfg.metrics = next.length ? next : ["cpu"];
            syncHudPreview();
        });
    });

    hudLayout?.addEventListener("change", function () {
        hudCfg.layout = hudLayout.value;
        syncHudPreview();
    });

    hudCorner?.addEventListener("change", function () {
        hudCfg.corner = hudCorner.value;
        syncHudPreview();
    });

    hudOpacity?.addEventListener("input", function () {
        hudCfg.opacity = Number(hudOpacity.value || 94);
        syncHudPreview();
    });

    hudSize?.addEventListener("input", function () {
        hudCfg.scale = Number(hudSize.value || 100);
        syncHudPreview();
    });

    syncHudPreview();

    // --- Lista blanca ("No tocar") ---
    const WL_KEY = "opti_whitelist";
    const wlInput = document.getElementById("whitelist-input");
    const wlAddBtn = document.getElementById("btn-add-whitelist");
    const wlTags = document.getElementById("whitelist-tags");

    let whitelist = ["obs64.exe", "explorer.exe"];
    try {
        const savedWl = JSON.parse(localStorage.getItem(WL_KEY) || "null");
        if (Array.isArray(savedWl)) whitelist = savedWl;
    } catch (_) { }

    window.getProtectedApps = function () {
        return whitelist.slice();
    };

    function renderWhitelist() {
        if (!wlTags) return;
        wlTags.innerHTML = "";
        whitelist.forEach(function (exe) {
            const pill = document.createElement("span");
            pill.className = "tag-pill tag-pill-custom";
            pill.textContent = exe + " ";
            const rm = document.createElement("button");
            rm.type = "button";
            rm.className = "tag-remove";
            rm.textContent = "×";
            rm.addEventListener("click", function () {
                whitelist = whitelist.filter(function (item) { return item !== exe; });
                localStorage.setItem(WL_KEY, JSON.stringify(whitelist));
                renderWhitelist();
            });
            pill.appendChild(rm);
            wlTags.appendChild(pill);
        });
    }

    function addWhitelistItem() {
        if (!wlInput) return;
        let val = wlInput.value.trim().toLowerCase();
        if (!val) return;
        if (!val.endsWith(".exe")) val += ".exe";
        if (!whitelist.includes(val)) {
            whitelist.push(val);
            localStorage.setItem(WL_KEY, JSON.stringify(whitelist));
            renderWhitelist();
        }
        wlInput.value = "";
    }

    wlAddBtn?.addEventListener("click", addWhitelistItem);
    wlInput?.addEventListener("keydown", function (e) {
        if (e.key === "Enter") {
            e.preventDefault();
            addWhitelistItem();
        }
    });
    renderWhitelist();

    // --- Modo ultra ligero ---
    const liteChk = document.getElementById("chk-lite-mode");
    function applyLiteMode(on) {
        document.body.classList.toggle("lite-mode", on);
        if (liteChk) liteChk.checked = on;
        localStorage.setItem("opti_lite_mode", on ? "1" : "0");
    }
    liteChk?.addEventListener("change", function () {
        applyLiteMode(liteChk.checked);
    });
    applyLiteMode(localStorage.getItem("opti_lite_mode") === "1");

    // --- Idioma ---
    const langSel = document.getElementById("sel-language");
    if (langSel) {
        langSel.value = localStorage.getItem("opti_lang") || "es";
        langSel.addEventListener("change", function () {
            localStorage.setItem("opti_lang", langSel.value);
            const st = document.getElementById("about-status");
            if (st) {
                st.textContent =
                    langSel.value === "en"
                        ? "Language saved (English). Full translations coming in the next update."
                        : "Idioma guardado (Español).";
            }
        });
    }

    // --- Restaurar Windows de fábrica ---
    const resetAllBtn = document.getElementById("btn-reset-all-windows");
    const resetStatus = document.getElementById("reset-all-status");
    resetAllBtn?.addEventListener("click", async function () {
        if (!invoke) return;
        resetAllBtn.disabled = true;
        resetAllBtn.textContent = "Restaurando...";
        if (resetStatus) resetStatus.textContent = "Revirtiendo ajustes seguros...";

        const cmds = [
            ["restore_tournament_defaults"],
            ["restore_privacy_defaults"],
            ["restore_svchost_default"],
            ["apply_mpo_hags", { disableMpo: false, enableHags: false }],
            ["restore_network_defaults"],
            ["restore_input_lag_defaults"],
            ["set_dns_provider", { provider: "dhcp" }],
            ["set_power_plan", { plan: "balanced" }],
            ["restore_game_boost"],
        ];

        let okCount = 0;
        for (const entry of cmds) {
            try {
                await invoke(entry[0], entry[1]);
                okCount++;
            } catch (_) { }
        }

        if (resetStatus) {
            resetStatus.textContent = "✓ Restauración completada (" + okCount + "/" + cmds.length + " módulos).";
        }
        resetAllBtn.disabled = false;
        resetAllBtn.textContent = "Deshacer todos los cambios";
    });

    // --- Acerca de / Actualizaciones / Restablecer preferencias ---
    const aboutStatus = document.getElementById("about-status");
    const checkBtn = document.getElementById("btn-check-updates");

    const aboutTitle = document.getElementById("about-app-title");
    const getVersion = window.__TAURI__?.app?.getVersion;
    if (aboutTitle && getVersion) {
        getVersion()
            .then(function (ver) {
                aboutTitle.textContent = "Opti Taim v" + ver;
            })
            .catch(function () { });
    }

    async function runUpdateInstall(version, statusEl, actionBtn) {
        if (actionBtn) {
            actionBtn.disabled = true;
            actionBtn.textContent = "Instalando...";
        }
        if (statusEl) statusEl.textContent = "Descargando e instalando v" + version + "...";
        if (aboutStatus && aboutStatus !== statusEl) {
            aboutStatus.textContent = "Descargando e instalando v" + version + "...";
        }
        try {
            await invoke("install_available_update");
        } catch (e) {
            const msg = "Error al actualizar: " + String(e);
            if (statusEl) statusEl.textContent = msg;
            if (aboutStatus && aboutStatus !== statusEl) aboutStatus.textContent = msg;
            if (actionBtn) {
                actionBtn.disabled = false;
                actionBtn.textContent = "Reintentar";
            }
        }
    }

    function showUpdateBanner(newVer) {
        const old = document.getElementById("opti-update-banner");
        if (old) old.remove();

        const banner = document.createElement("div");
        banner.id = "opti-update-banner";

        const info = document.createElement("div");
        info.className = "upd-info";

        const title = document.createElement("div");
        title.className = "upd-title";
        title.textContent = "Nueva actualización disponible";

        const sub = document.createElement("div");
        sub.className = "upd-sub";
        sub.textContent = "Opti Taim v" + newVer + " está lista para instalar.";

        info.appendChild(title);
        info.appendChild(sub);

        const actions = document.createElement("div");
        actions.className = "upd-actions";

        const btnNow = document.createElement("button");
        btnNow.className = "upd-btn-primary";
        btnNow.textContent = "Actualizar ahora";
        btnNow.addEventListener("click", function () {
            runUpdateInstall(newVer, sub, btnNow);
        });

        const btnLater = document.createElement("button");
        btnLater.className = "upd-btn-secondary";
        btnLater.textContent = "Más tarde";
        btnLater.addEventListener("click", function () {
            banner.remove();
        });

        actions.appendChild(btnNow);
        actions.appendChild(btnLater);
        banner.appendChild(info);
        banner.appendChild(actions);
        document.body.appendChild(banner);
    }

    // Botón inline en Ajustes cuando hay actualización
    function setInlineUpdateButton(newVer) {
        const existing = document.getElementById("btn-install-update-inline");
        if (existing) existing.remove();
        if (!newVer || !checkBtn || !checkBtn.parentElement) return;

        const btn = document.createElement("button");
        btn.id = "btn-install-update-inline";
        btn.className = "btn btn-primary";
        btn.textContent = "Actualizar a v" + newVer;
        btn.style.marginLeft = "8px";
        btn.addEventListener("click", function () {
            runUpdateInstall(newVer, aboutStatus, btn);
        });
        checkBtn.insertAdjacentElement("afterend", btn);
    }

    checkBtn?.addEventListener("click", async function () {
        if (!invoke || !aboutStatus) return;
        aboutStatus.textContent = "Buscando actualizaciones...";
        try {
            const newVer = await invoke("check_update_available");
            if (!newVer) {
                setInlineUpdateButton(null);
                aboutStatus.textContent = "Estás usando la versión más reciente.";
                return;
            }
            aboutStatus.textContent = "Nueva versión disponible: Opti Taim v" + newVer;
            setInlineUpdateButton(newVer);
            showUpdateBanner(newVer);
        } catch (e) {
            aboutStatus.textContent = "No se pudo verificar: " + String(e);
        }
    });

    // Comprobar automáticamente 2 segundos después de abrir la app
    if (invoke) {
        setTimeout(async function () {
            try {
                const newVer = await invoke("check_update_available");
                if (newVer) {
                    if (aboutStatus) {
                        aboutStatus.textContent = "Nueva versión disponible: Opti Taim v" + newVer;
                    }
                    setInlineUpdateButton(newVer);
                    showUpdateBanner(newVer);
                }
            } catch (_) {
                // Sin internet o error silencioso al iniciar
            }
        }, 2000);
    }

    document.getElementById("btn-reset-app-prefs")?.addEventListener("click", function () {
        [
            "opti_theme",
            "opti_hud_config",
            "opti_whitelist",
            "opti_lite_mode",
            "opti_lang",
            "pc_opt_custom_games",
            "pc_opt_overlay_hud",
            "auto_game_boost",
            "auto_game_boost_eco",
        ].forEach(function (k) { localStorage.removeItem(k); });
        if (aboutStatus) aboutStatus.textContent = "✓ Preferencias restablecidas. Recargando...";
        setTimeout(function () { location.reload(); }, 600);
    });

    // --- Botón Examinar en Lista blanca ---
    document.getElementById("btn-browse-whitelist")?.addEventListener("click", async function () {
        if (!invoke) return;
        try {
            const exe = await invoke("pick_exe_file");
            if (exe && !whitelist.includes(exe)) {
                whitelist.push(exe);
                localStorage.setItem(WL_KEY, JSON.stringify(whitelist));
                renderWhitelist();
                if (aboutStatus) aboutStatus.textContent = "✓ Protegido: " + exe;
            }
        } catch (e) {
            if (aboutStatus) aboutStatus.textContent = "Error: " + e;
        }
    });

    // --- Iniciar con Windows ---
    const startupChk = document.getElementById("chk-run-startup");
    if (startupChk && invoke) {
        invoke("get_run_on_startup")
            .then(function (enabled) { startupChk.checked = !!enabled; })
            .catch(function () { });

        startupChk.addEventListener("change", async function () {
            const next = startupChk.checked;
            try {
                await invoke("set_run_on_startup", { enabled: next });
                if (aboutStatus) {
                    aboutStatus.textContent = next
                        ? "✓ Opti Taim se abrirá con Windows."
                        : "✓ Inicio con Windows desactivado.";
                }
            } catch (e) {
                startupChk.checked = !next;
                if (aboutStatus) aboutStatus.textContent = "Error: " + e;
            }
        });
    }

    // --- Acción al cerrar (×) ---
    const closeSel = document.getElementById("sel-close-action");
    if (closeSel) {
        closeSel.value = localStorage.getItem("opti_close_action") || "tray";
        closeSel.addEventListener("change", function () {
            localStorage.setItem("opti_close_action", closeSel.value);
        });
    }

    // --- Traducción en vivo (Español / English) ---
    const I18N = {
        es: {
            dashboard: "Resumen",
            processes: "Procesos",
            startup: "Inicio",
            services: "Servicios",
            cleaner: "Limpieza",
            performance: "Rendimiento",
            games: "Juegos",
            settings: "Ajustes",
        },
        en: {
            dashboard: "Overview",
            processes: "Processes",
            startup: "Startup",
            services: "Services",
            cleaner: "Cleanup",
            performance: "Performance",
            games: "Games",
            settings: "Settings",
        },
    };

    function applyLang(lang) {
        const dict = I18N[lang] || I18N.es;
        document.querySelectorAll(".nav-btn").forEach(function (btn) {
            const key = btn.dataset.view;
            if (dict[key]) btn.textContent = dict[key];
        });
    }

    const langDropdown = document.getElementById("sel-language");
    if (langDropdown) {
        applyLang(localStorage.getItem("opti_lang") || "es");
        langDropdown.addEventListener("change", function () {
            applyLang(langDropdown.value);
        });
    }

    // --- Bajo consumo en segundo plano ---
    const lowPollChk = document.getElementById("chk-low-poll");
    const liteStatus = document.getElementById("lite-status");

    function applyLowPoll(on) {
        if (lowPollChk) lowPollChk.checked = on;
        localStorage.setItem("opti_low_poll", on ? "1" : "0");
        document.body.classList.toggle("low-poll", on);
        if (liteStatus) {
            const liteOn = document.body.classList.contains("lite-mode");
            if (liteOn && on) {
                liteStatus.textContent = "✓ Modo full ligero activo (mínima RAM y CPU).";
            } else if (liteOn) {
                liteStatus.textContent = "✓ Animaciones y efectos desactivados.";
            } else if (on) {
                liteStatus.textContent = "✓ Bajo consumo en segundo plano activo.";
            } else {
                liteStatus.textContent = "";
            }
        }
    }

    lowPollChk?.addEventListener("change", function () {
        applyLowPoll(lowPollChk.checked);
    });
    liteChk?.addEventListener("change", function () {
        applyLowPoll(localStorage.getItem("opti_low_poll") === "1");
    });
    applyLowPoll(localStorage.getItem("opti_low_poll") === "1");

    // --- Iniciar minimizado (solo disponible si Iniciar con Windows está activo) ---
    const startMinChk = document.getElementById("chk-start-minimized");
    const startMinRow = document.getElementById("row-start-minimized");

    function syncStartMinUI() {
        const enabled = !!(startupChk && startupChk.checked);
        if (startMinChk) {
            startMinChk.disabled = !enabled;
            startMinChk.checked = enabled && localStorage.getItem("opti_start_minimized") === "1";
        }
        if (startMinRow) {
            startMinRow.style.opacity = enabled ? "1" : "0.5";
        }
    }

    async function updateStartupRegistry() {
        if (!invoke || !startupChk) return;
        const on = startupChk.checked;
        const min = !!(startMinChk && startMinChk.checked);
        await invoke("set_run_on_startup", { enabled: on, minimized: min }).catch(() => { });
    }

    startupChk?.addEventListener("change", () => {
        setTimeout(() => {
            syncStartMinUI();
            updateStartupRegistry();
        }, 80);
    });

    startMinChk?.addEventListener("change", () => {
        localStorage.setItem("opti_start_minimized", startMinChk.checked ? "1" : "0");
        updateStartupRegistry();
    });

    setTimeout(syncStartMinUI, 350);

    // --- Auto-guardado de todas las casillas de Rendimiento y Limpieza ---
    const SAVED_TICKS_KEY = "opti_saved_checkboxes";
    let savedTicks = {};
    try {
        savedTicks = JSON.parse(localStorage.getItem(SAVED_TICKS_KEY) || "{}") || {};
    } catch (_) {
        savedTicks = {};
    }

    document.querySelectorAll('#view-performance input[type="checkbox"], #view-cleaner input[type="checkbox"]').forEach((chk) => {
        if (!chk.id) return;
        if (Object.prototype.hasOwnProperty.call(savedTicks, chk.id)) {
            chk.checked = !!savedTicks[chk.id];
        }
        chk.addEventListener("change", () => {
            savedTicks[chk.id] = chk.checked;
            localStorage.setItem(SAVED_TICKS_KEY, JSON.stringify(savedTicks));
        });
    });
})();