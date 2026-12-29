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
      function buildThemedUrl(baseUrl, dark, tick) {
        var sep = baseUrl.indexOf("?") === -1 ? "?" : "&";
        var url = baseUrl + sep + "cwu_theme=" + (dark ? "dark" : "light");
        if (tick) url += "&_r=" + tick;
        return url;
      }
      var render = function () {
        var vm = this;
        var h = vm._self._c;
        var isDark = !!vm.$vuetify.theme.dark;
        return h(
          "div",
          {
            staticClass: "ad-full-wrap",
            class: isDark ? "ad-dark" : "ad-light",
          },
          [
            h("iframe", {
              ref: "frame",
              staticClass: "ad-frame",
              attrs: {
                src: vm.frameSrc,
                title: "春晖中学de任意门",
                frameborder: "0",
                allow: "fullscreen; clipboard-write",
              },
              on: {
                load: function () {
                  return vm.syncTheme(vm.$vuetify.theme.dark);
                },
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
                    h(VIcon.A, { attrs: { size: 15 } }, [vm._v("mdi-refresh")]),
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
                    h(VIcon.A, { attrs: { size: 14 } }, [
                      vm._v("mdi-open-in-new"),
                    ]),
                  ]
                ),
              ]
            ),
          ]
        );
      };
      var staticRenderFns = [];
      var component = {
        data: function () {
          return {
            anydoorBase: resolveAnydoorBase(),
            initialDark: !!(this.$vuetify && this.$vuetify.theme && this.$vuetify.theme.dark),
            refreshTick: 0,
          };
        },
        computed: {
          frameSrc: function () {
            return buildThemedUrl(this.anydoorBase, this.initialDark, this.refreshTick);
          },
          externalPortalUrl: function () {
            var real =
              window.anydoorBaseUrl && String(window.anydoorBaseUrl).trim();
            return (real || "http://10.181.201.182:3008").replace(/\/+$/, "") + "/";
          },
        },
        watch: {
          "$vuetify.theme.dark": function (isDark) {
            this.syncTheme(isDark);
          },
        },
        mounted: function () {
          var self = this;
          this._onFrameMsg = function (ev) {
            var d = ev && ev.data;
            if (!d || typeof d !== "object") return;
            if ("cwu:anydoor-ready" === d.type) {
              self.syncTheme(self.$vuetify.theme.dark);
            } else if ("cwu:webview-open" === d.type && d.url) {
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
          syncTheme: function (isDark) {
            var fr = this.$refs && this.$refs.frame;
            if (fr && fr.contentWindow) {
              try {
                fr.contentWindow.postMessage(
                  { type: "cwu:theme", dark: !!isDark },
                  "*"
                );
              } catch (_) {}
            }
          },
          reloadFrame: function () {
            this.anydoorBase = resolveAnydoorBase();
            this.initialDark = !!this.$vuetify.theme.dark;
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