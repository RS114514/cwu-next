"use strict";
(self["webpackChunkcwu"] = self["webpackChunkcwu"] || []).push([
  [508],
  {
    3107: function (e, t, o) {
      o.r(t);
      o.d(t, {
        default: function () {
          return f;
        },
      });
      var VCard = o(89);
      var VCardText = o(1253);
      var VCol = o(1231);
      var VContainer = o(8122);
      var VIcon = o(2029);
      var VRow = o(2369);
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
      var SUBJECT_REL = "%E5%B0%8F%E9%97%A8%E6%88%B7/xueke.html";
      var render = function () {
        var vm = this;
        var h = vm._self._c;
        var isDark = vm.$vuetify.theme.dark;
        var isSubject = "subject" === vm.tab;
        return h(
          "div",
          {
            staticClass: "tools-shell",
            class: [
              isDark ? "theme--dark" : "theme--light",
              isSubject ? "tools-shell-subject" : "tools-shell-basic",
            ],
          },
          [
            h(
              "div",
              {
                staticClass: "tools-header",
                class: isSubject ? "tools-header-compact" : "tools-header-normal",
              },
              [
                isSubject
                  ? h("span", { staticClass: "text-h6 heading tools-compact-title" }, [
                      vm._v("工具箱"),
                    ])
                  : h("div", { staticClass: "text-center mt-5 mb-3" }, [
                      h("span", { staticClass: "text-h4 heading" }, [
                        vm._v("工具箱"),
                      ]),
                    ]),
                h("div", { staticClass: "tools-tabs-wrap" }, [
                  h(
                    "div",
                    {
                      staticClass: "tools-tabs-track",
                      class: isDark ? "dark-track" : "light-track",
                      attrs: { role: "tablist" },
                    },
                    [
                      h(
                        "div",
                        {
                          staticClass: "tools-tab-seg",
                          class: "basic" === vm.tab ? "active" : "inactive",
                          attrs: {
                            role: "tab",
                            tabindex: "0",
                            "aria-selected": "basic" === vm.tab,
                          },
                          on: {
                            click: function () {
                              vm.tab = "basic";
                            },
                          },
                        },
                        [vm._v("常用工具")]
                      ),
                      h(
                        "div",
                        {
                          staticClass: "tools-tab-seg",
                          class: "subject" === vm.tab ? "active" : "inactive",
                          attrs: {
                            role: "tab",
                            tabindex: "0",
                            "aria-selected": "subject" === vm.tab,
                          },
                          on: {
                            click: function () {
                              vm.tab = "subject";
                            },
                          },
                        },
                        [vm._v("学科工具")]
                      ),
                    ]
                  ),
                ]),
              ]
            ),
            isSubject
              ? h("div", { staticClass: "subj-frame-wrap" }, [
                  h("iframe", {
                    staticClass: "subj-frame",
                    attrs: {
                      src: vm.subjectFrameSrc,
                      title: "春晖学科工具",
                      frameborder: "0",
                      allow: "fullscreen; clipboard-write",
                    },
                  }),
                  h(
                    "div",
                    {
                      staticClass: "subj-float-bar",
                      attrs: { role: "toolbar", "aria-label": "学科工具操作" },
                    },
                    [
                      h(
                        "button",
                        {
                          staticClass: "subj-float-btn",
                          attrs: {
                            type: "button",
                            title: "刷新并同步最新网页 UI",
                            "aria-label": "刷新并同步最新网页 UI",
                          },
                          on: { click: vm.reloadSubjectFrame },
                        },
                        [
                          h(VIcon.A, { attrs: { size: 15, color: "#e8eaed" } }, [
                            vm._v("mdi-refresh"),
                          ]),
                        ]
                      ),
                      h("span", { staticClass: "subj-float-sep" }),
                      h(
                        "button",
                        {
                          staticClass: "subj-float-btn",
                          attrs: {
                            type: "button",
                            title: "在外部浏览器中打开原版学科工具",
                            "aria-label": "在外部浏览器中打开原版学科工具",
                          },
                          on: { click: vm.openExternalSubject },
                        },
                        [
                          h(VIcon.A, { attrs: { size: 14, color: "#e8eaed" } }, [
                            vm._v("mdi-open-in-new"),
                          ]),
                        ]
                      ),
                    ]
                  ),
                ])
              : h(
                  VContainer.A,
                  { staticClass: "pt-4 pb-12" },
                  [
                    h(VRow.A, { attrs: { align: "start", justify: "center" } }, [
                      h(
                        VCol.A,
                        { staticStyle: { "max-width": "540px" }, attrs: { cols: "12" } },
                        vm._l(vm.item, function (group, gIdx) {
                          return h(
                            VRow.A,
                            { key: gIdx },
                            vm._l(group, function (tool, tIdx) {
                              return h(VCol.A, { key: tIdx, attrs: { cols: "6" } }, [
                                h(
                                  VCard.A,
                                  {
                                    staticClass: "tool-card",
                                    attrs: { elevation: "8" },
                                    on: {
                                      click: function () {
                                        return vm.handleClick(tool);
                                      },
                                    },
                                  },
                                  [
                                    h(VCardText.ri, { staticClass: "tool-card-title" }, [
                                      tool.icon
                                        ? h(
                                            VIcon.A,
                                            {
                                              staticClass: "tool-basic-icon",
                                              attrs: {
                                                color: tool.color || "primary",
                                                size: 26,
                                              },
                                            },
                                            [vm._v(vm._s(tool.icon))]
                                          )
                                        : vm._e(),
                                      h("div", { staticClass: "tool-title-block" }, [
                                        h("div", { staticClass: "tool-title-name" }, [
                                          vm._v(vm._s(tool.name)),
                                        ]),
                                        tool.desc
                                          ? h("div", { staticClass: "tool-title-desc" }, [
                                              vm._v(vm._s(tool.desc)),
                                            ])
                                          : vm._e(),
                                      ]),
                                      h(VIcon.A, { attrs: { color: "primary" } }, [
                                        vm._v(" mdi-arrow-right "),
                                      ]),
                                    ]),
                                  ]
                                ),
                              ]);
                            }),
                            1
                          );
                        }),
                        1
                      ),
                    ]),
                  ]
                ),
          ]
        );
      };
      var staticRenderFns = [];
      var component = {
        data: function () {
          return {
            tab: "basic",
            anydoorBase: resolveAnydoorBase(),
            refreshTick: 0,
            item: {
              amuse: [
                {
                  name: "学号抽奖",
                  desc: "内置课堂随机抽号",
                  icon: "mdi-dice-multiple-outline",
                  color: "#a7c05a",
                  click: function () {
                    window.ipcRenderer &&
                      window.ipcRenderer.send("tool.open", { name: "lottery" });
                  },
                },
                {
                  name: "真心话大冒险",
                  desc: "内置课堂趣味互动",
                  icon: "mdi-cards-heart-outline",
                  color: "#e08bb0",
                  click: function () {
                    window.ipcRenderer &&
                      window.ipcRenderer.send("tool.open", { name: "truth" });
                  },
                },
              ],
            },
          };
        },
        computed: {
          subjectFrameSrc: function () {
            var base = this.anydoorBase + SUBJECT_REL;
            if (!this.refreshTick) return base;
            return base + "?_r=" + this.refreshTick;
          },
          externalSubjectUrl: function () {
            var real =
              window.anydoorBaseUrl && String(window.anydoorBaseUrl).trim();
            return (
              (real || "http://10.181.201.182:3008").replace(/\/+$/, "") +
              "/" +
              SUBJECT_REL
            );
          },
        },
        watch: {
          "$route.query.tab": function (v) {
            if ("subject" === v) this.tab = "subject";
            else if ("basic" === v) this.tab = "basic";
          },
        },
        mounted: function () {
          var self = this;
          this.$route &&
            this.$route.query &&
            "subject" === this.$route.query.tab &&
            (this.tab = "subject");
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
          handleClick: function (tool) {
            tool && tool.click && tool.click();
          },
          reloadSubjectFrame: function () {
            this.anydoorBase = resolveAnydoorBase();
            this.refreshTick = Date.now();
          },
          openExternalSubject: function () {
            this.openExternal(this.externalSubjectUrl);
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
      var normalize = o(1656);
      var g = (0, normalize.A)(
        component,
        render,
        staticRenderFns,
        false,
        null,
        "35fa0b8b",
        null
      );
      var f = g.exports;
    },
  },
]);