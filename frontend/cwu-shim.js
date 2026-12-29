(function () {
  "use strict";

  const bootstrap = window.__CWU_BOOTSTRAP__ || {};
  window.apiUrl = bootstrap.apiUrl || "http://10.181.201.165:1908/";
  window.loginBaseURL = bootstrap.loginBaseURL || "http://10.181.200.3";
  window.anydoorProxyUrl = bootstrap.anydoorProxyUrl || "";
  window.anydoorBaseUrl = bootstrap.anydoorBaseUrl || "http://10.181.201.182:3008";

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
      'button, a, input, select, textarea, .window-control-btn, .cwu-max-btn, [role="button"], [data-no-drag]'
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
    // Fallback for any custom element that still preserves inline/computed -webkit-app-region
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
    if (window.cwuPlatform === "macos") return;
    mountMaximizeButton();
    if (typeof MutationObserver !== "function") return;
    const obs = new MutationObserver(function () {
      if (document.querySelector(".v-system-bar .cwu-max-btn")) {
        obs.disconnect();
        return;
      }
      mountMaximizeButton();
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
