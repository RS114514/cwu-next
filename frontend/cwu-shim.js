(function () {
  "use strict";

  const bootstrap = window.__CWU_BOOTSTRAP__ || {};
  window.apiUrl = bootstrap.apiUrl || "http://10.181.201.165:1908/";
  window.loginBaseURL = bootstrap.loginBaseURL || "http://10.181.200.3";
  window.anydoorProxyUrl = bootstrap.anydoorProxyUrl || "";
  window.anydoorBaseUrl = bootstrap.anydoorBaseUrl || "http://10.181.201.182:3008";
  window.cwuAppVersion = bootstrap.appVersion || "3.0.0-beta.5";

  // Detect platform (allow ?platform=macos|windows|linux override for browser preview)
  let detectedPlatform = bootstrap.platform || "";
  if (!detectedPlatform) {
    try {
      const qp = new URLSearchParams(window.location.search).get("platform");
      if (qp === "macos" || qp === "windows" || qp === "linux") {
        detectedPlatform = qp;
      }
    } catch (_) {}
  }
  if (!detectedPlatform) {
    const plat = String(navigator.platform || navigator.userAgent || "");
    if (/mac/i.test(plat)) detectedPlatform = "macos";
    else if (/win/i.test(plat)) detectedPlatform = "windows";
    else detectedPlatform = "linux";
  }
  window.cwuPlatform = detectedPlatform;
  let nativeGlass = !!bootstrap.nativeGlass;
  try {
    const qg = new URLSearchParams(window.location.search).get("glass");
    if (qg === "1" || qg === "true") nativeGlass = true;
    else if (qg === "0" || qg === "false") nativeGlass = false;
  } catch (_) {}
  window.cwuNativeGlass = nativeGlass;
  try {
    document.documentElement.classList.add("cwu-platform-" + detectedPlatform);
    document.documentElement.classList.add(
      nativeGlass ? "cwu-native-glass" : "cwu-no-native-glass"
    );
  } catch (_) {}

  const listeners = new Map();
  let tauriListenAttached = false;

  function getTauri() {
    return window.__TAURI__ || null;
  }

  function dispatch(channel, args) {
    const list = listeners.get(channel);
    if (!list || list.length === 0) return;
    const snapshot = list.slice();
    const event = { sender: window.ipcRenderer };
    const payloadArgs = Array.isArray(args) ? args : [];
    for (let i = 0; i < snapshot.length; i++) {
      try {
        snapshot[i](event, ...payloadArgs);
      } catch (err) {
        console.error(`[cwu-shim] listener error on "${channel}":`, err);
      }
    }
  }

  function attachTauriListener() {
    if (tauriListenAttached) return;
    const tauri = getTauri();
    if (!tauri || !tauri.event || typeof tauri.event.listen !== "function") {
      return;
    }
    tauriListenAttached = true;
    tauri.event
      .listen("cwu:ipc", function (evt) {
        const payload = evt && evt.payload;
        if (!payload || typeof payload.channel !== "string") return;
        dispatch(payload.channel, payload.args || []);
      })
      .catch(function (err) {
        tauriListenAttached = false;
        console.error("[cwu-shim] failed to subscribe cwu:ipc:", err);
      });
  }

  function addListener(channel, fn) {
    if (typeof channel !== "string" || typeof fn !== "function") return window.ipcRenderer;
    attachTauriListener();
    let list = listeners.get(channel);
    if (!list) {
      list = [];
      listeners.set(channel, list);
    }
    list.push(fn);
    return window.ipcRenderer;
  }

  function removeListener(channel, fn) {
    const list = listeners.get(channel);
    if (!list) return window.ipcRenderer;
    const next = list.filter(function (entry) {
      return entry !== fn && entry._cwuOriginal !== fn;
    });
    if (next.length === 0) {
      listeners.delete(channel);
    } else {
      listeners.set(channel, next);
    }
    return window.ipcRenderer;
  }

  const pendingSends = [];
  let flushScheduled = false;

  function flushPendingSends() {
    const tauri = getTauri();
    if (!tauri || !tauri.core || typeof tauri.core.invoke !== "function") {
      if (!flushScheduled) {
        flushScheduled = true;
        setTimeout(function () {
          flushScheduled = false;
          flushPendingSends();
        }, 10);
      }
      return;
    }
    while (pendingSends.length > 0) {
      const item = pendingSends.shift();
      tauri.core
        .invoke("ipc_send", item)
        .catch(function (err) {
          console.error(`[cwu-shim] ipc_send("${item.channel}") failed:`, err);
        });
    }
  }

  window.ipcRenderer = {
    send: function (channel) {
      const args = Array.prototype.slice.call(arguments, 1);
      attachTauriListener();
      const tauri = getTauri();
      if (tauri && tauri.core && typeof tauri.core.invoke === "function") {
        tauri.core
          .invoke("ipc_send", { channel: channel, args: args })
          .catch(function (err) {
            console.error(`[cwu-shim] ipc_send("${channel}") failed:`, err);
          });
      } else {
        pendingSends.push({ channel: channel, args: args });
        flushPendingSends();
      }
    },
    invoke: function (channel) {
      const args = Array.prototype.slice.call(arguments, 1);
      const tauri = getTauri();
      if (!tauri || !tauri.core || typeof tauri.core.invoke !== "function") {
        return Promise.reject(new Error("Tauri runtime unavailable"));
      }
      return tauri.core.invoke("ipc_send", { channel: channel, args: args });
    },
    on: addListener,
    addListener: addListener,
    once: function (channel, fn) {
      if (typeof fn !== "function") return window.ipcRenderer;
      const wrapper = function (event) {
        removeListener(channel, wrapper);
        fn.apply(null, arguments);
      };
      wrapper._cwuOriginal = fn;
      return addListener(channel, wrapper);
    },
    off: removeListener,
    removeListener: removeListener,
    removeAllListeners: function (channel) {
      if (typeof channel === "string") {
        listeners.delete(channel);
      } else {
        listeners.clear();
      }
      return window.ipcRenderer;
    },
  };

  attachTauriListener();
  document.addEventListener("DOMContentLoaded", attachTauriListener);

  // ─── Follow-System Dark Mode Manager ───
  const darkMQ =
    typeof window.matchMedia === "function"
      ? window.matchMedia("(prefers-color-scheme: dark)")
      : null;

  function isFollowingSystem() {
    const raw = window.localStorage.darkFollowSystem;
    if (raw === "true") return true;
    if (raw === "false") return false;
    // Fresh install (no manual dark choice saved yet): follow system appearance by default
    return window.localStorage.dark === undefined;
  }

  function findRootVue() {
    const appEl = document.querySelector(".v-application") || document.getElementById("app");
    if (appEl && appEl.__vue__) return appEl.__vue__;
    return null;
  }

  function applyDarkMode(isDark, vm) {
    const dark = !!isDark;
    window.localStorage.dark = String(dark);
    const targetVm = vm || findRootVue();
    if (targetVm && targetVm.$vuetify && targetVm.$vuetify.theme) {
      targetVm.$vuetify.theme.dark = dark;
    }
    if (window.ipcRenderer) {
      window.ipcRenderer.send("dark.toggle", dark);
    }
  }

  // Pre-seed localStorage.dark before Vue mounts so there is zero theme flash
  if (darkMQ && isFollowingSystem()) {
    window.localStorage.darkFollowSystem = "true";
    window.localStorage.dark = String(!!darkMQ.matches);
  }

  window.cwuTheme = {
    isFollowingSystem: isFollowingSystem,
    getSystemDark: function () {
      return !!(darkMQ && darkMQ.matches);
    },
    setFollowSystem: function (enabled, vm) {
      const on = !!enabled;
      window.localStorage.darkFollowSystem = String(on);
      if (on && darkMQ) {
        applyDarkMode(darkMQ.matches, vm);
      }
    },
    setManualDark: function (isDark, vm) {
      window.localStorage.darkFollowSystem = "false";
      applyDarkMode(isDark, vm);
    },
  };

  function onSystemSchemeChange(ev) {
    if (!isFollowingSystem()) return;
    applyDarkMode(!!(ev && ev.matches));
  }

  if (darkMQ) {
    if (typeof darkMQ.addEventListener === "function") {
      darkMQ.addEventListener("change", onSystemSchemeChange);
    } else if (typeof darkMQ.addListener === "function") {
      darkMQ.addListener(onSystemSchemeChange);
    }
  }

  // WebKit/Safari backdrop-filter compatibility fallback
  try {
    const styleEl = document.createElement("style");
    styleEl.textContent =
      "[style*='backdrop-filter']{-webkit-backdrop-filter:blur(16px)}";
    const head = document.head || document.documentElement;
    if (head) head.appendChild(styleEl);
  } catch (_) {}

  // Cross-platform titlebar dragging (works in WebKit/WKWebView on macOS,
  // where CSS -webkit-app-region: drag is stripped at parse time)
  function isInteractiveTarget(target) {
    if (!target || target.nodeType !== 1 || typeof target.closest !== "function") {
      return false;
    }
    return !!target.closest(
      'button, a, input, select, textarea, .window-control-btn, .cwu-max-btn, .cwu-nav-back-btn, .cwu-nav-icon-btn, [role="button"], [data-no-drag]'
    );
  }

  function isDragSurface(target) {
    if (!target || target.nodeType !== 1 || typeof target.closest !== "function") {
      return false;
    }
    if (isInteractiveTarget(target)) return false;
    if (target.closest(".v-system-bar") || target.closest("[data-tauri-drag-region]")) {
      return true;
    }
    let el = target;
    while (el && el !== document && el.nodeType === 1) {
      const style = el.style;
      let region = "";
      if (style) {
        region =
          style.webkitAppRegion ||
          (typeof style.getPropertyValue === "function"
            ? style.getPropertyValue("-webkit-app-region")
            : "");
      }
      if (!region && typeof window.getComputedStyle === "function") {
        const cs = window.getComputedStyle(el);
        region = cs.webkitAppRegion || cs.getPropertyValue("-webkit-app-region") || "";
      }
      region = String(region || "").trim().toLowerCase();
      if (region === "no-drag") return false;
      if (region === "drag") return true;
      el = el.parentElement;
    }
    return false;
  }

  function toggleMaximizeWindow() {
    const tauri = getTauri();
    if (tauri && tauri.window && typeof tauri.window.getCurrentWindow === "function") {
      try {
        const win = tauri.window.getCurrentWindow();
        if (win && typeof win.toggleMaximize === "function") {
          win.toggleMaximize().catch(function () {
            window.ipcRenderer.send("window.toggleMaximize");
          });
          return;
        }
      } catch (_) {}
    }
    window.ipcRenderer.send("window.toggleMaximize");
  }

  document.addEventListener(
    "mousedown",
    function (e) {
      if (e.button !== 0 || e.detail !== 1) return;
      if (!isDragSurface(e.target)) return;
      const tauri = getTauri();
      if (tauri && tauri.window && typeof tauri.window.getCurrentWindow === "function") {
        try {
          const win = tauri.window.getCurrentWindow();
          if (win && typeof win.startDragging === "function") {
            win.startDragging().catch(function () {});
          }
        } catch (_) {}
      }
    },
    false
  );

  document.addEventListener(
    "dblclick",
    function (e) {
      if (e.button !== 0) return;
      if (!isDragSurface(e.target)) return;
      toggleMaximizeWindow();
    },
    false
  );

  // ─── Single-Window Embedded Browser Global Back Toolbar ───
  let browserState = { open: false, url: "", title: "" };

  function renderBrowserBar() {
    const bar = document.querySelector(".v-system-bar");
    if (!bar) return;
    bar.classList.toggle("cwu-browser-active", !!browserState.open);
    let overlay = bar.querySelector(".cwu-browser-bar");
    if (!browserState.open) {
      if (overlay) overlay.remove();
      return;
    }
    if (!overlay) {
      overlay = document.createElement("div");
      overlay.className = "cwu-browser-bar";
      overlay.innerHTML =
        '<div class="cwu-nav-left">' +
        '<button type="button" class="cwu-nav-back-btn" data-act="close" title="返回春戊客户端" aria-label="返回春戊客户端">' +
        '<i class="v-icon notranslate mdi mdi-arrow-left" aria-hidden="true"></i>' +
        "<span>返回</span></button>" +
        "</div>" +
        '<span class="cwu-nav-title"></span>' +
        '<div class="cwu-nav-right">' +
        '<button type="button" class="cwu-nav-icon-btn" data-act="reload" title="刷新网页" aria-label="刷新网页">' +
        '<i class="v-icon notranslate mdi mdi-refresh" aria-hidden="true"></i></button>' +
        '<button type="button" class="cwu-nav-icon-btn" data-act="ext" title="在外部浏览器打开" aria-label="在外部浏览器打开">' +
        '<i class="v-icon notranslate mdi mdi-open-in-new" aria-hidden="true"></i></button>' +
        "</div>";
      overlay.querySelector('[data-act="close"]').addEventListener("click", function (ev) {
        ev.stopPropagation();
        closeBrowserWithWin8Exit();
      });
      overlay.querySelector('[data-act="reload"]').addEventListener("click", function (ev) {
        ev.stopPropagation();
        window.ipcRenderer.send("browser.reload");
      });
      overlay.querySelector('[data-act="ext"]').addEventListener("click", function (ev) {
        ev.stopPropagation();
        window.ipcRenderer.send("browser.openExternal");
      });
      // Insert before right-side window controls (on Windows/Linux) so - [] x stay visible
      const rightControls = bar.querySelector(".window-control-btn");
      if (rightControls && rightControls.parentElement && rightControls.parentElement.parentElement === bar) {
        bar.insertBefore(overlay, rightControls.parentElement);
      } else {
        bar.appendChild(overlay);
      }
    }
    const titleEl = overlay.querySelector(".cwu-nav-title");
    if (titleEl) {
      titleEl.textContent = browserState.title || browserState.url || "网页浏览";
      titleEl.title = browserState.url || "";
    }
  }

  // ─── Host-Level Full-Bleed Windows 8 Launch (Preload-Before-Reveal) & Shared-Element Exit ───
  let lastWin8Launch = null;
  let activeHostStage = null;
  let hostSplashTimer = null;
  let launchSafetyTimer = null;
  let launchState = null; // { id, flipDone, pageLoaded, revealed, stage }
  let launchSeq = 0;

  function clearHostSplash() {
    if (hostSplashTimer) {
      clearTimeout(hostSplashTimer);
      hostSplashTimer = null;
    }
    if (launchSafetyTimer) {
      clearTimeout(launchSafetyTimer);
      launchSafetyTimer = null;
    }
    if (activeHostStage && activeHostStage.parentNode) {
      activeHostStage.parentNode.removeChild(activeHostStage);
    }
    activeHostStage = null;
  }

  function postToAnydoorFrames(msg) {
    const frames = document.querySelectorAll("iframe.ad-frame, iframe.subj-frame");
    for (let i = 0; i < frames.length; i++) {
      try {
        if (frames[i].contentWindow) {
          frames[i].contentWindow.postMessage(msg, "*");
        }
      } catch (_) {}
    }
  }

  function getBarHeightPx() {
    const bar = document.querySelector(".v-system-bar");
    if (bar) {
      const h = bar.getBoundingClientRect().height;
      if (h > 0) return h;
    }
    return window.cwuPlatform === "macos" ? 30 : 32;
  }

  function findSourceFrameRect(sourceWin) {
    const barH = getBarHeightPx();
    const frames = document.querySelectorAll("iframe.ad-frame, iframe.subj-frame");
    for (let i = 0; i < frames.length; i++) {
      if (frames[i].contentWindow === sourceWin) {
        return frames[i].getBoundingClientRect();
      }
    }
    if (frames.length > 0) return frames[0].getBoundingClientRect();
    return { left: 0, top: barH };
  }

  function buildHostSplashDom(info, startExpanded) {
    clearHostSplash();
    const stage = document.createElement("div");
    stage.className = "cwu-host-splash-stage" + (startExpanded ? " is-scrim" : "");
    const card = document.createElement("div");
    card.className = "cwu-host-splash-card" + (startExpanded ? " is-expanded" : "");

    if (startExpanded) {
      card.style.left = "0px";
      card.style.top = "0px";
      card.style.width = "100%";
      card.style.height = "100%";
    } else {
      card.style.left = info.left + "px";
      card.style.top = info.top + "px";
      card.style.width = info.width + "px";
      card.style.height = info.height + "px";
    }

    const front = document.createElement("div");
    front.className = "cwu-host-splash-face cwu-host-splash-front";
    front.style.background = info.bg || "#1266bb";
    if (info.svg) {
      front.innerHTML = info.svg;
      const frontSvg = front.querySelector("svg");
      if (frontSvg && info.iconSize > 0) {
        frontSvg.style.width = info.iconSize + "px";
        frontSvg.style.height = info.iconSize + "px";
      }
    }
    const frontLbl = document.createElement("div");
    frontLbl.className = "cwu-host-splash-front-label";
    if (info.fontSize) {
      frontLbl.style.fontSize = info.fontSize;
    }
    frontLbl.textContent = info.title || "";
    front.appendChild(frontLbl);

    const back = document.createElement("div");
    back.className = "cwu-host-splash-face cwu-host-splash-back";
    back.style.background = info.bg || "#1266bb";
    if (info.svg) {
      back.innerHTML = info.svg;
    }
    const backTitle = document.createElement("div");
    backTitle.className = "cwu-host-splash-title";
    backTitle.textContent = info.title || "";
    back.appendChild(backTitle);

    const dots = document.createElement("div");
    dots.className = "cwu-host-splash-dots";
    dots.innerHTML = "<span></span><span></span><span></span><span></span><span></span>";
    back.appendChild(dots);

    card.appendChild(front);
    card.appendChild(back);
    stage.appendChild(card);
    document.body.appendChild(stage);
    activeHostStage = stage;
    return { stage, card };
  }

  function tryRevealPreloadedBrowser() {
    if (!launchState || launchState.revealed) return;
    if (!launchState.flipDone || !launchState.pageLoaded) return;
    launchState.revealed = true;
    if (launchSafetyTimer) {
      clearTimeout(launchSafetyTimer);
      launchSafetyTimer = null;
    }
    const st = launchState;
    window.ipcRenderer.send("browser.reveal");
    const card = st.stage ? st.stage.querySelector(".cwu-host-splash-card") : null;
    if (card) card.classList.add("is-landed");
    // Keep fading splash briefly (~120ms) while native child WebView composites its already-loaded frame
    hostSplashTimer = setTimeout(function () {
      if (activeHostStage === st.stage) {
        clearHostSplash();
      }
      postToAnydoorFrames({ type: "cwu:win8-cleanup" });
    }, 120);
  }

  function startWin8HostLaunch(payload, sourceWin) {
    const reduced = !!(window.matchMedia && window.matchMedia("(prefers-reduced-motion: reduce)").matches);
    const url = String(payload.url || "");
    const title = String(payload.title || "");
    if (!url) return;
    if (reduced) {
      window.ipcRenderer.send("webview.open", { url: url, title: title, preload: false });
      return;
    }

    const barH = getBarHeightPx();
    const frameRect = findSourceFrameRect(sourceWin);
    const r = payload.rect || {};
    const info = {
      left: Math.round(frameRect.left + (Number(r.left) || 0)),
      top: Math.round(frameRect.top - barH + (Number(r.top) || 0)),
      width: Math.max(40, Math.round(Number(r.width) || 140)),
      height: Math.max(40, Math.round(Number(r.height) || 80)),
      bg: String(payload.bg || "#1266bb"),
      svg: String(payload.svg || ""),
      iconSize: Number(payload.iconSize) || 0,
      fontSize: String(payload.fontSize || ""),
      title: title,
    };
    lastWin8Launch = info;

    const { stage, card } = buildHostSplashDom(info, false);
    const seq = ++launchSeq;
    launchState = {
      id: seq,
      flipDone: false,
      pageLoaded: false,
      revealed: false,
      stage: stage,
    };

    // Start hidden preload IMMEDIATELY in parallel with the 180° flip so the page is ready when flip lands!
    window.ipcRenderer.send("webview.open", { url: url, title: title, preload: true });

    requestAnimationFrame(function () {
      requestAnimationFrame(function () {
        if (!launchState || launchState.id !== seq) return;
        stage.classList.add("is-scrim");
        card.style.left = "0px";
        card.style.top = "0px";
        card.style.width = "100%";
        card.style.height = "100%";
        card.classList.add("is-expanded");
      });
    });

    // When the 180° flip lands (860ms): reveal immediately if loaded, otherwise show subtle Metro dots
    hostSplashTimer = setTimeout(function () {
      if (!launchState || launchState.id !== seq) return;
      launchState.flipDone = true;
      if (launchState.pageLoaded) {
        tryRevealPreloadedBrowser();
      } else {
        stage.classList.add("is-loading");
      }
    }, 860);

    // Safety cap: if a slow external resource never fires load-finished within 8s, reveal anyway
    launchSafetyTimer = setTimeout(function () {
      if (!launchState || launchState.id !== seq || launchState.revealed) return;
      launchState.flipDone = true;
      launchState.pageLoaded = true;
      tryRevealPreloadedBrowser();
    }, 8000);
  }

  let pendingExitAnim = false;
  let exitTargetRect = null;

  function closeBrowserWithWin8Exit() {
    launchState = null;
    if (launchSafetyTimer) {
      clearTimeout(launchSafetyTimer);
      launchSafetyTimer = null;
    }
    const reduced = !!(window.matchMedia && window.matchMedia("(prefers-reduced-motion: reduce)").matches);
    if (!reduced && lastWin8Launch) {
      pendingExitAnim = true;
      exitTargetRect = null;
      // Ask iframe to hide ONLY the returning tile slot and report its live pixel rect (handles resize/scroll)
      postToAnydoorFrames({ type: "cwu:prepare-return" });
      // Mount full-bleed splash BEHIND the closing child WebView so there is zero flash frame
      buildHostSplashDom(lastWin8Launch, true);
    }
    window.ipcRenderer.send("browser.close");
  }

  window.addEventListener("message", function (ev) {
    const d = ev && ev.data;
    if (!d || typeof d !== "object") return;
    if (d.type === "cwu:win8-launch" && d.url) {
      startWin8HostLaunch(d, ev.source);
    } else if (d.type === "cwu:return-target" && d.rect) {
      const barH = getBarHeightPx();
      const frameRect = findSourceFrameRect(ev.source);
      exitTargetRect = {
        left: Math.round(frameRect.left + (Number(d.rect.left) || 0)),
        top: Math.round(frameRect.top - barH + (Number(d.rect.top) || 0)),
        width: Math.max(40, Math.round(Number(d.rect.width) || 140)),
        height: Math.max(40, Math.round(Number(d.rect.height) || 80)),
      };
    }
  });

  window.ipcRenderer.on("browser.loaded", function () {
    if (!launchState || launchState.revealed) return;
    launchState.pageLoaded = true;
    tryRevealPreloadedBrowser();
  });

  window.ipcRenderer.on("browser.state", function (_evt, payload) {
    if (!payload || typeof payload !== "object") return;
    const wasOpen = !!browserState.open;
    const nextOpen = !!payload.open;
    browserState = {
      open: nextOpen,
      url: String(payload.url || ""),
      title: String(payload.title || ""),
    };
    renderBrowserBar();
    if (wasOpen && !nextOpen) {
      launchState = null;
      const stage = activeHostStage;
      const card = stage ? stage.querySelector(".cwu-host-splash-card") : null;
      const doExit = pendingExitAnim && stage && card && lastWin8Launch;
      pendingExitAnim = false;

      // Wait for native child WebView to detach, then reverse-flip directly onto exact live tile slot
      setTimeout(function () {
        requestAnimationFrame(function () {
          postToAnydoorFrames({ type: "cwu:browser-closed" });
          if (doExit) {
            const target = exitTargetRect || lastWin8Launch;
            stage.classList.remove("is-scrim", "is-loading");
            card.classList.add("is-exiting");
            card.classList.remove("is-expanded");
            card.style.left = target.left + "px";
            card.style.top = target.top + "px";
            card.style.width = target.width + "px";
            card.style.height = target.height + "px";
            // Right as the card lands flush on the tile slot, reveal the real tile and crossfade out cleanly
            hostSplashTimer = setTimeout(function () {
              postToAnydoorFrames({ type: "cwu:return-landed" });
              card.classList.add("is-landed");
              hostSplashTimer = setTimeout(clearHostSplash, 150);
            }, 620);
          } else {
            postToAnydoorFrames({ type: "cwu:return-landed" });
            clearHostSplash();
          }
        });
      }, 35);
    }
  });

  // Inject Maximize / Restore button on Windows & Linux right before the close button
  function mountMaximizeButton() {
    if (window.cwuPlatform === "macos") return;
    const bar = document.querySelector(".v-system-bar");
    if (!bar || bar.querySelector(".cwu-max-btn")) return;
    const btns = bar.querySelectorAll(".window-control-btn");
    if (btns.length < 2) return;
    const closeBtn = btns[btns.length - 1];
    const container = closeBtn.parentElement;
    if (!container) return;

    const maxBtn = document.createElement("button");
    maxBtn.type = "button";
    maxBtn.className = "cwu-max-btn";
    maxBtn.setAttribute("tabindex", "-1");
    maxBtn.setAttribute("aria-label", "最大化");
    maxBtn.setAttribute("title", "最大化");

    const icon = document.createElement("i");
    icon.className = "v-icon notranslate mdi mdi-window-maximize";
    icon.style.fontSize = "14px";
    icon.setAttribute("aria-hidden", "true");
    maxBtn.appendChild(icon);

    maxBtn.addEventListener("click", function (ev) {
      ev.stopPropagation();
      toggleMaximizeWindow();
    });

    function syncMaxIcon() {
      const tauri = getTauri();
      if (!tauri || !tauri.window || typeof tauri.window.getCurrentWindow !== "function") {
        return;
      }
      try {
        const win = tauri.window.getCurrentWindow();
        if (win && typeof win.isMaximized === "function") {
          win
            .isMaximized()
            .then(function (isMax) {
              if (isMax) {
                icon.className = "v-icon notranslate mdi mdi-window-restore";
                maxBtn.setAttribute("aria-label", "还原");
                maxBtn.setAttribute("title", "还原");
              } else {
                icon.className = "v-icon notranslate mdi mdi-window-maximize";
                maxBtn.setAttribute("aria-label", "最大化");
                maxBtn.setAttribute("title", "最大化");
              }
            })
            .catch(function () {});
        }
      } catch (_) {}
    }

    container.insertBefore(maxBtn, closeBtn);
    syncMaxIcon();
    window.addEventListener("resize", syncMaxIcon);
  }

  function observeForSystemBar() {
    mountMaximizeButton();
    renderBrowserBar();
    if (typeof MutationObserver !== "function") return;
    const obs = new MutationObserver(function () {
      const hasBar = !!document.querySelector(".v-system-bar");
      if (hasBar) {
        if (window.cwuPlatform !== "macos") mountMaximizeButton();
        if (browserState.open) renderBrowserBar();
        if (window.cwuPlatform === "macos" || document.querySelector(".v-system-bar .cwu-max-btn")) {
          obs.disconnect();
        }
      }
    });
    const root = document.body || document.documentElement;
    if (root) {
      obs.observe(root, { childList: true, subtree: true });
    }
  }

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", observeForSystemBar, { once: true });
  } else {
    observeForSystemBar();
  }

  // Shortcut blocking matching original Electron preload.js (supports Ctrl on Windows and Cmd on macOS)
  document.addEventListener(
    "keydown",
    function (e) {
      const target = e.target;
      if (
        target &&
        (target.tagName === "INPUT" ||
          target.tagName === "SELECT" ||
          target.tagName === "TEXTAREA" ||
          target.isContentEditable)
      ) {
        return;
      }
      const key = String(e.key || "").toLowerCase();
      const mod = e.ctrlKey || e.metaKey;
      const shift = e.shiftKey;

      const blocked =
        key === "alt" ||
        key === "f11" ||
        (mod && !shift && (key === "r" || key === "0" || key === "-" || key === "m" || key === "w")) ||
        (mod && shift && (key === "r" || key === "i" || key === "=" || key === "+")) ||
        (e.metaKey && e.altKey && key === "i");

      if (blocked) {
        e.preventDefault();
        e.stopPropagation();
      }
    },
    true
  );
})();
