"use strict";
(self["webpackChunkcwu"] = self["webpackChunkcwu"] || []).push([
  [962],
  {
    1846: function (t, e, n) {
      n.r(e);
      n.d(e, {
        default: function () {
          return f;
        },
      });
      var VIcon = n(2029);
      function resolveAnydoorBase() {
        var p = window.anydoorProxyUrl && String(window.anydoorProxyUrl).trim();
        if (p) return p.endsWith("/") ? p : p + "/";
        try {
          var qs = new URLSearchParams(window.location.search).get("anydoor");
          if (qs && /^https?:\/\//i.test(qs.trim())) {
            var s = qs.trim();
            return s.endsWith("/") ? s : s + "/";
          }
        } catch (_) {}
        var real = window.anydoorBaseUrl && String(window.anydoorBaseUrl).trim();
        var base = real || "http://10.181.201.182:3008";
        return base.endsWith("/") ? base : base + "/";
      }
      var render = function () {
        var vm = this;
        var h = vm._self._c;
        return h("div", { staticClass: "ad-full-wrap" }, [
          h("iframe", {
            staticClass: "ad-frame",
            attrs: {
              src: vm.frameSrc,
              title: "春晖中学de任意门",
              frameborder: "0",
              allow: "fullscreen; clipboard-write",
            },
          }),
          h(
            "div",
            {
              staticClass: "ad-float-bar",
              attrs: { role: "toolbar", "aria-label": "任意门操作" },
            },
            [
              h(
                "button",
                {
                  staticClass: "ad-float-btn",
                  attrs: {
                    type: "button",
                    title: "刷新并同步最新网页 UI",
                    "aria-label": "刷新并同步最新网页 UI",
                  },
                  on: { click: vm.reloadFrame },
                },
                [
                  h(VIcon.A, { attrs: { size: 15, color: "#e8eaed" } }, [
                    vm._v("mdi-refresh"),
                  ]),
                ]
              ),
              h("span", { staticClass: "ad-float-sep" }),
              h(
                "button",
                {
                  staticClass: "ad-float-btn",
                  attrs: {
                    type: "button",
                    title: "在外部浏览器中打开原版任意门",
                    "aria-label": "在外部浏览器中打开原版任意门",
                  },
                  on: { click: vm.openExternalPortal },
                },
                [
                  h(VIcon.A, { attrs: { size: 14, color: "#e8eaed" } }, [
                    vm._v("mdi-open-in-new"),
                  ]),
                ]
              ),
            ]
          ),
        ]);
      };
      var staticRenderFns = [];
      var component = {
        data: function () {
          return {
            anydoorBase: resolveAnydoorBase(),
            refreshTick: 0,
          };
        },
        computed: {
          frameSrc: function () {
            if (!this.refreshTick) return this.anydoorBase;
            return this.anydoorBase + "?_r=" + this.refreshTick;
          },
          externalPortalUrl: function () {
            var real =
              window.anydoorBaseUrl && String(window.anydoorBaseUrl).trim();
            return (real || "http://10.181.201.182:3008").replace(/\/+$/, "") + "/";
          },
        },
        mounted: function () {
          var self = this;
          this._onFrameMsg = function (ev) {
            var d = ev && ev.data;
            if (!d || typeof d !== "object") return;
            if ("cwu:webview-open" === d.type && d.url) {
              self.openInApp(d.url, d.title);
            } else if ("cwu:external-open" === d.type && d.url) {
              self.openExternal(d.url);
            } else if ("cwu:navigate-route" === d.type && d.path) {
              self.$router &&
                self.$router.push({
                  path: d.path,
                  query: d.query || {},
                });
            }
          };
          window.addEventListener("message", this._onFrameMsg);
        },
        beforeDestroy: function () {
          if (this._onFrameMsg) {
            window.removeEventListener("message", this._onFrameMsg);
          }
        },
        methods: {
          reloadFrame: function () {
            this.anydoorBase = resolveAnydoorBase();
            this.refreshTick = Date.now();
          },
          openExternalPortal: function () {
            this.openExternal(this.externalPortalUrl);
          },
          openInApp: function (url, title) {
            if (!url) return;
            if (window.__TAURI__ && window.ipcRenderer) {
              window.ipcRenderer.send("webview.open", {
                url: url,
                title: title || "",
              });
            } else {
              window.open(url, "_blank", "noopener");
            }
          },
          openExternal: function (url) {
            if (!url) return;
            if (window.__TAURI__ && window.ipcRenderer) {
              window.ipcRenderer.send("message.notice.urlOpen", url);
            } else {
              window.open(url, "_blank", "noopener");
            }
          },
        },
      };
      var normalize = n(1656);
      var v = (0, normalize.A)(
        component,
        render,
        staticRenderFns,
        false,
        null,
        "5083b0e8",
        null
      );
      var f = v.exports;
    },
  },
]);