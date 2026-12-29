(function () {
  var cfg = window.__CWU_ANYDOOR_CFG__ || {};
  var UPSTREAM = String(cfg.upstream || "http://10.181.201.182:3008").replace(/\/+$/, "");
  var IS_FALLBACK = !!cfg.isFallback;

  function safeDecode(p) {
    try {
      return decodeURIComponent(p || "");
    } catch (_) {
      return p || "";
    }
  }

  function resolveTarget(raw) {
    if (!raw) return "";
    var t = String(raw).trim();
    if (!t || t[0] === "#" || /^javascript:/i.test(t) || /^mailto:/i.test(t)) return "";
    try {
      var u = new URL(t, UPSTREAM + window.location.pathname);
      if (u.origin === window.location.origin) {
        return UPSTREAM + u.pathname + u.search + u.hash;
      }
      return u.href;
    } catch (_) {
      return t;
    }
  }

  function dispatchLink(url, title, external) {
    if (!url || !window.parent || window.parent === window) return false;
    var curDec = safeDecode(window.location.pathname);
    var inXueke = /\/xueke\.html$/i.test(curDec);
    if (!external) {
      try {
        var parsed = new URL(url);
        var upOrigin = new URL(UPSTREAM).origin;
        var tgtDec = safeDecode(parsed.pathname);
        if (parsed.origin === upOrigin) {
          if (!inXueke && /\/xueke\.html$/i.test(tgtDec)) {
            window.parent.postMessage(
              { type: "cwu:navigate-route", path: "/tools", query: { tab: "subject" } },
              "*"
            );
            return true;
          }
          if (inXueke && (tgtDec === "/" || /^\/index\.html$/i.test(tgtDec))) {
            window.parent.postMessage({ type: "cwu:navigate-route", path: "/" }, "*");
            return true;
          }
        }
      } catch (_) {}
    }
    if (external) {
      window.parent.postMessage({ type: "cwu:external-open", url: url }, "*");
    } else {
      window.parent.postMessage(
        { type: "cwu:webview-open", url: url, title: title || "" },
        "*"
      );
    }
    return true;
  }

  function onAnchorEvent(e, isAux) {
    if (isAux && e.button !== 1) return;
    if (!e.target || !e.target.closest) return;
    var a = e.target.closest("a[href]");
    if (!a) return;
    if (document.body && document.body.classList.contains("admin") && a.closest(".nav-item")) {
      return;
    }
    var rawHref = a.getAttribute("href");
    var resolved = resolveTarget(rawHref);
    if (!resolved) return;
    var label = (a.getAttribute("title") || a.textContent || "")
      .trim()
      .replace(/\s+/g, " ")
      .slice(0, 48);
    var ext = !!(isAux || e.ctrlKey || e.metaKey || e.shiftKey);
    if (dispatchLink(resolved, label, ext)) {
      e.preventDefault();
      e.stopPropagation();
    }
  }

  document.addEventListener("click", function (e) { onAnchorEvent(e, false); }, true);
  document.addEventListener("auxclick", function (e) { onAnchorEvent(e, true); }, true);

  try {
    var origOpen = window.open;
    window.open = function (url, target, features) {
      var resolved = resolveTarget(url);
      if (resolved && dispatchLink(resolved, "", false)) return null;
      return origOpen ? origOpen.call(window, url, target, features) : null;
    };
  } catch (_) {}

  function buildLightLogoDataUrl(img) {
    try {
      var w = img.naturalWidth;
      var h = img.naturalHeight;
      if (!w || !h) return "";
      var cv = document.createElement("canvas");
      cv.width = w;
      cv.height = h;
      var ctx = cv.getContext("2d");
      if (!ctx) return "";
      ctx.drawImage(img, 0, 0);
      var imgData = ctx.getImageData(0, 0, w, h);
      var d = imgData.data;
      var changed = false;
      for (var i = 0; i < d.length; i += 4) {
        var a = d[i + 3];
        if (a === 0) continue;
        var r = d[i];
        var g = d[i + 1];
        var b = d[i + 2];
        var max = r > g ? (r > b ? r : b) : (g > b ? g : b);
        var min = r < g ? (r < b ? r : b) : (g < b ? g : b);
        var sat = max - min;
        var lum = (r + g + b) / 3;
        if (sat < 42 && lum > 155) {
          if (lum > 220) {
            d[i] = 30;
            d[i + 1] = 41;
            d[i + 2] = 59;
          } else {
            d[i] = 71;
            d[i + 1] = 85;
            d[i + 2] = 105;
          }
          changed = true;
        }
      }
      if (!changed) return "";
      ctx.putImageData(imgData, 0, 0);
      return cv.toDataURL("image/png");
    } catch (_) {
      return "";
    }
  }

  function adaptSingleLogo(img, isLight) {
    if (!img) return;
    if (!img.dataset.cwuOrigSrc) {
      img.dataset.cwuOrigSrc = img.getAttribute("src") || img.src || "";
    }
    if (!isLight) {
      if (img.dataset.cwuOrigSrc && img.getAttribute("src") !== img.dataset.cwuOrigSrc) {
        img.src = img.dataset.cwuOrigSrc;
      }
      return;
    }
    if (img.dataset.cwuLightSrc) {
      if (img.src !== img.dataset.cwuLightSrc) {
        img.src = img.dataset.cwuLightSrc;
      }
      return;
    }
    if (!img.complete) {
      if (!img.dataset.cwuLoadHooked) {
        img.dataset.cwuLoadHooked = "1";
        img.addEventListener("load", function () {
          if (document.documentElement.classList.contains("cwu-light")) {
            adaptSingleLogo(img, true);
          }
        }, { once: true });
      }
      return;
    }
    var lightUrl = buildLightLogoDataUrl(img);
    if (lightUrl) {
      img.dataset.cwuLightSrc = lightUrl;
      img.src = lightUrl;
    }
  }

  function adaptLogos(isLight) {
    var imgs = document.querySelectorAll('.logo img, img[src*="logo-2"]');
    for (var i = 0; i < imgs.length; i++) {
      adaptSingleLogo(imgs[i], isLight);
    }
  }

  function updateOfflineBadgeTheme(isLight) {
    var host = document.getElementById("__cwu_offline_badge__");
    if (!host || !host.shadowRoot) return;
    var btn = host.shadowRoot.querySelector("button");
    if (!btn) return;
    if (isLight) {
      btn.style.background = "rgba(255,255,255,0.88)";
      btn.style.color = "#b45309";
      btn.style.borderColor = "rgba(217,119,6,0.45)";
    } else {
      btn.style.background = "rgba(24,26,32,0.82)";
      btn.style.color = "#e9b455";
      btn.style.borderColor = "rgba(233,180,85,0.45)";
    }
  }

  function applyTheme(dark) {
    var isLight = !dark;
    document.documentElement.classList.toggle("cwu-light", isLight);
    adaptLogos(isLight);
    updateOfflineBadgeTheme(isLight);
  }

  var initialTheme = "";
  try {
    initialTheme = String(new URLSearchParams(window.location.search).get("cwu_theme") || "").toLowerCase();
  } catch (_) {}
  if (initialTheme === "light") {
    applyTheme(false);
  } else if (initialTheme === "dark") {
    applyTheme(true);
  }

  function syncOnReady() {
    var isLight = document.documentElement.classList.contains("cwu-light");
    if (isLight) {
      adaptLogos(true);
      updateOfflineBadgeTheme(true);
    }
  }
  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", syncOnReady, { once: true });
  } else {
    syncOnReady();
  }

  window.addEventListener("message", function (ev) {
    var d = ev && ev.data;
    if (!d || typeof d !== "object") return;
    if (d.type === "cwu:theme" && typeof d.dark === "boolean") {
      applyTheme(d.dark);
    }
  });

  try {
    if (window.parent && window.parent !== window) {
      window.parent.postMessage({ type: "cwu:anydoor-ready", live: !IS_FALLBACK }, "*");
    }
  } catch (_) {}

  if (IS_FALLBACK) {
    function mountBadge() {
      if (document.getElementById("__cwu_offline_badge__")) return;
      var root = document.body || document.documentElement;
      if (!root) return;
      var host = document.createElement("div");
      host.id = "__cwu_offline_badge__";
      host.style.cssText = "position:fixed;left:12px;top:12px;z-index:2147483646;";
      var sh = host.attachShadow ? host.attachShadow({ mode: "open" }) : host;
      var st = document.createElement("style");
      st.textContent =
        ".b{appearance:none;border:1px solid rgba(233,180,85,0.45);background:rgba(24,26,32,0.82);color:#e9b455;border-radius:999px;padding:4px 10px;font-size:11.5px;cursor:pointer;backdrop-filter:blur(8px);-webkit-backdrop-filter:blur(8px);font-family:'PingFang SC','Microsoft YaHei',sans-serif;opacity:0.86;transition:opacity .15s}.b:hover{opacity:1}";
      var btn = document.createElement("button");
      btn.type = "button";
      btn.className = "b";
      btn.textContent = "离线快照 · 点击刷新";
      btn.addEventListener("click", function () { location.reload(); });
      sh.appendChild(st);
      sh.appendChild(btn);
      root.appendChild(host);
      updateOfflineBadgeTheme(document.documentElement.classList.contains("cwu-light"));
    }
    if (document.body) mountBadge();
    else document.addEventListener("DOMContentLoaded", mountBadge, { once: true });
  }
})();
