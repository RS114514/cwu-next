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
      var VBtn = o(6099);
      var VCard = o(89);
      var VCardText = o(1253);
      var VCol = o(1231);
      var VContainer = o(8122);
      var VIcon = o(2029);
      var VProgressCircular = o(8557);
      var VRow = o(2369);
      var render = function () {
        var vm = this;
        var h = vm._self._c;
        return h(
          VContainer.A,
          {
            staticClass: "tools-container pb-16",
            class: vm.$vuetify.theme.dark ? "theme--dark" : "theme--light",
          },
          [
            h(VRow.A, { attrs: { align: "start", justify: "center" } }, [
              h(VCol.A, { staticClass: "text-center mt-5", attrs: { cols: "10" } }, [
                h("span", { staticClass: "text-h4 heading" }, [vm._v("工具箱")]),
              ]),
              h(VCol.A, { staticClass: "pt-0 pb-2", attrs: { cols: "12" } }, [
                h("div", { staticClass: "tools-tabs-wrap" }, [
                  h(
                    "div",
                    {
                      staticClass: "tools-tabs-track",
                      class: vm.$vuetify.theme.dark ? "dark-track" : "light-track",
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
              ]),
              "basic" === vm.tab
                ? h(
                    VCol.A,
                    { staticStyle: { "max-width": "500px" }, attrs: { cols: "12" } },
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
                                    ? h("img", {
                                        staticClass: "tool-icon-img",
                                        attrs: { src: tool.icon },
                                      })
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
                                  tool.showLoading && vm.loadingItems[tool.name]
                                    ? h(VProgressCircular.A, {
                                        attrs: {
                                          size: 20,
                                          width: 2,
                                          color: "primary",
                                          indeterminate: "",
                                        },
                                      })
                                    : h(VIcon.A, { attrs: { color: "primary" } }, [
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
                  )
                : h(VCol.A, { staticClass: "pt-1", attrs: { cols: "12" } }, [
                    h("div", { staticClass: "subj-shell" }, [
                      h("div", { staticClass: "subj-subbar" }, [
                        h("span", { staticClass: "subj-hint" }, [
                          vm._v("点击磁贴在软件内打开 · 悬停右上角可在浏览器打开"),
                        ]),
                        h("div", { staticClass: "subj-pill-wrap" }, [
                          h(
                            "button",
                            {
                              staticClass: "subj-pill",
                              attrs: { type: "button", title: "打开学科门户网页版" },
                              on: {
                                click: function () {
                                  return vm.openInApp(
                                    vm.subjectPortalUrl,
                                    "学科工具门户"
                                  );
                                },
                              },
                            },
                            [
                              h(VIcon.A, { staticClass: "subj-pill-ic", attrs: { size: 14 } }, [
                                vm._v("mdi-web"),
                              ]),
                              h("span", [vm._v("学科门户网页版")]),
                            ]
                          ),
                          h(
                            "button",
                            {
                              staticClass: "subj-pill-ext",
                              attrs: {
                                type: "button",
                                title: "在外部浏览器中打开学科门户网页版",
                                "aria-label": "在外部浏览器中打开学科门户网页版",
                              },
                              on: {
                                click: function (ev) {
                                  ev.stopPropagation();
                                  return vm.openExternal(vm.subjectPortalUrl);
                                },
                              },
                            },
                            [
                              h(VIcon.A, { attrs: { size: 12 } }, [
                                vm._v("mdi-open-in-new"),
                              ]),
                            ]
                          ),
                        ]),
                      ]),
                      h(
                        "nav",
                        { staticClass: "subj-grid", attrs: { "aria-label": "学科工具导航" } },
                        vm._l(vm.subjectTools, function (tool, idx) {
                          var isHero = (tool.rowSpan || 1) >= 2;
                          return h(
                            "div",
                            {
                              key: idx,
                              staticClass: "subj-tile-wrap",
                              style: {
                                gridColumn: "span " + (tool.colSpan || 2),
                                gridRow: "span " + (tool.rowSpan || 1),
                              },
                            },
                            [
                              h(
                                "button",
                                {
                                  staticClass: "subj-tile",
                                  class: { "subj-tile-hero": isHero },
                                  style: {
                                    backgroundColor: tool.color || "#1976d2",
                                  },
                                  attrs: {
                                    type: "button",
                                    title:
                                      tool.name +
                                      (tool.desc ? " — " + tool.desc : ""),
                                  },
                                  on: {
                                    click: function () {
                                      return vm.openInApp(tool.to, tool.name);
                                    },
                                  },
                                },
                                [
                                  h("div", { staticClass: "subj-tile-inner" }, [
                                    h(
                                      VIcon.A,
                                      {
                                        staticClass: "subj-tile-icon",
                                        attrs: {
                                          size: isHero ? 32 : 22,
                                          color: "#fff",
                                        },
                                      },
                                      [vm._v(vm._s(tool.icon))]
                                    ),
                                    h("span", { staticClass: "subj-tile-label" }, [
                                      vm._v(vm._s(tool.name)),
                                    ]),
                                  ]),
                                ]
                              ),
                              h(
                                "button",
                                {
                                  staticClass: "subj-tile-ext",
                                  attrs: {
                                    type: "button",
                                    title: "在外部浏览器中打开",
                                    "aria-label": "在外部浏览器中打开 " + tool.name,
                                  },
                                  on: {
                                    click: function (ev) {
                                      ev.stopPropagation();
                                      return vm.openExternal(tool.to);
                                    },
                                  },
                                },
                                [
                                  h(VIcon.A, { attrs: { size: 13, color: "#fff" } }, [
                                    vm._v("mdi-open-in-new"),
                                  ]),
                                ]
                              ),
                            ]
                          );
                        }),
                        0
                      ),
                    ]),
                  ]),
            ]),
            h(
              VBtn.A,
              {
                staticClass: "rounded-pill primary",
                attrs: {
                  dark: "",
                  fixed: "",
                  bottom: "",
                  right: "",
                  tile: "",
                  baseline: "",
                  to: "/preference",
                },
              },
              [
                h(VIcon.A, { attrs: { left: "" } }, [vm._v("mdi-cog")]),
                vm._v(" 工具设置 "),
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
            subjectPortalUrl:
              "http://10.181.201.182:3008/%E5%B0%8F%E9%97%A8%E6%88%B7/xueke.html",
            toolTextClass: "",
            toolDescClass: "",
            item: {
              amuse: [
                {
                  name: "学号抽奖",
                  click: function () {
                    window.ipcRenderer.send("tool.open", { name: "lottery" });
                  },
                },
                {
                  name: "真心话大冒险",
                  click: function () {
                    window.ipcRenderer.send("tool.open", { name: "truth" });
                  },
                },
                {
                  name: "Neon",
                  desc: "桌面小组件",
                  icon: o(5540),
                  click: function (cb) {
                    window.ipcRenderer.once("tool.open.reply", function (e, res) {
                      res && "not_found" === res.error && cb ? cb(false) : cb && cb(true);
                    });
                    window.ipcRenderer.send("tool.open", { name: "neon" });
                  },
                  showLoading: true,
                },
                {
                  name: "Presto",
                  desc: "课件同步/复制",
                  icon: o(9245),
                  click: function (cb) {
                    window.ipcRenderer.once("tool.open.reply", function (e, res) {
                      res && "not_found" === res.error && cb ? cb(false) : cb && cb(true);
                    });
                    window.ipcRenderer.send("tool.open", { name: "presto" });
                  },
                  showLoading: true,
                },
                {
                  name: "Random",
                  desc: "桌面随机数",
                  icon: o(4573),
                  showLoading: true,
                },
              ],
            },
            subjectTools: [
              { name: "（数）GeoGebra", desc: "动态几何与函数绘图", to: "http://10.181.201.182:3015/", icon: "mdi-function-variant", color: "#52bf8f", colSpan: 2, rowSpan: 2 },
              { name: "（数）数学 学科工具", desc: "数学教学交互工具集", to: "http://10.181.201.182:3008/%E5%B0%8F%E9%97%A8%E6%88%B7/%E5%AD%A6%E7%A7%91%E5%B7%A5%E5%85%B7/%E6%95%B0%E5%AD%A6/index.html", icon: "mdi-function-variant", color: "#52bf8f", colSpan: 2, rowSpan: 2 },
              { name: "（语）语文 学科工具", desc: "语文教学与阅读工具", to: "http://10.181.201.182:3008/%E5%B0%8F%E9%97%A8%E6%88%B7/%E5%AD%A6%E7%A7%91%E5%B7%A5%E5%85%B7/%E8%AF%AD%E6%96%87/index.html", icon: "mdi-book-open-variant", color: "#e9b455", colSpan: 2, rowSpan: 2 },
              { name: "（英）英语学科工具", desc: "英语听说读写辅助工具", to: "http://10.181.201.182:3008/%E5%B0%8F%E9%97%A8%E6%88%B7/%E5%AD%A6%E7%A7%91%E5%B7%A5%E5%85%B7/%E8%8B%B1%E8%AF%AD/index.html", icon: "mdi-translate", color: "#df67e6", colSpan: 2, rowSpan: 1 },
              { name: "2008-2026 高考真题检索（仅内部使用）", desc: "历年高考真题查询库", to: "http://10.181.201.182:3018/", icon: "mdi-file-document-edit-outline", color: "#7900ff", colSpan: 2, rowSpan: 2 },
              { name: "（英）英语词典", desc: "内网离线英语词典", to: "http://10.181.201.182:8000/", icon: "mdi-translate", color: "#df67e6", colSpan: 2, rowSpan: 1 },
              { name: "（物）物理虚拟实验室", desc: "PhET 与物理实验课件", to: "http://10.181.201.182:3008/%E5%B0%8F%E9%97%A8%E6%88%B7/%E5%AD%A6%E7%A7%91%E5%B7%A5%E5%85%B7/%E7%89%A9%E7%90%86/index.html", icon: "mdi-atom", color: "#195e8c", colSpan: 3, rowSpan: 1 },
              { name: "（化）铜匠实验室", desc: "化学 3D 虚拟实验课件", to: "http://10.181.201.182:3008/%E5%B0%8F%E9%97%A8%E6%88%B7/%E5%AD%A6%E7%A7%91%E5%B7%A5%E5%85%B7/%E9%93%9C%E5%8C%A0%E5%AE%9E%E9%AA%8C%E5%AE%A4/index.html", icon: "mdi-flask-outline", color: "#07a9e0", colSpan: 3, rowSpan: 1 },
              { name: "（化）化学活页课本", desc: "交互式化学活页课本", to: "http://10.181.201.182:3008/%E5%B0%8F%E9%97%A8%E6%88%B7/%E5%AD%A6%E7%A7%91%E5%B7%A5%E5%85%B7/%E5%8C%96%E5%AD%A6/%E5%8C%96%E5%AD%A6%E6%B4%BB%E9%A1%B5%E8%AF%BE%E6%9C%AC.html", icon: "mdi-flask-outline", color: "#07a9e0", colSpan: 2, rowSpan: 1 },
              { name: "（生）生物虚拟实验室", desc: "生物实验与模拟仿真", to: "http://10.181.201.182:3008/%E5%B0%8F%E9%97%A8%E6%88%B7/%E5%AD%A6%E7%A7%91%E5%B7%A5%E5%85%B7/%E7%94%9F%E7%89%A9/index.html", icon: "mdi-dna", color: "#143292", colSpan: 2, rowSpan: 1 },
              { name: "（政）政治学科工具", desc: "政治学科教学工具集", to: "http://10.181.201.182:3008/%E5%B0%8F%E9%97%A8%E6%88%B7/%E5%AD%A6%E7%A7%91%E5%B7%A5%E5%85%B7/%E6%94%BF%E6%B2%BB/index.html", icon: "mdi-scale-balance", color: "#9c0000", colSpan: 2, rowSpan: 1 },
              { name: "（历）历史学科工具", desc: "历史学科教学工具集", to: "http://10.181.201.182:3008/%E5%B0%8F%E9%97%A8%E6%88%B7/%E5%AD%A6%E7%A7%91%E5%B7%A5%E5%85%B7/%E5%8E%86%E5%8F%B2/%E5%8E%86%E5%8F%B2/index.html", icon: "mdi-bank-outline", color: "#e8756a", colSpan: 2, rowSpan: 1 },
              { name: "（史）华夏朝代四层联动查询", desc: "朝代年表与联动检索", to: "http://10.181.201.182:3008/%E5%B0%8F%E9%97%A8%E6%88%B7/%E5%AD%A6%E7%A7%91%E5%B7%A5%E5%85%B7/%E5%8E%86%E5%8F%B2/%E5%8D%8E%E5%A4%8F%E6%9C%9D%E4%BB%A3%E5%9B%9B%E5%B1%82%E8%81%94%E5%8A%A8%E6%9F%A5%E8%AF%A2.html", icon: "mdi-bank-outline", color: "#e8756a", colSpan: 2, rowSpan: 1 },
              { name: "（地）地理虚拟实验室", desc: "地理实验与模拟演示", to: "http://10.181.201.182:3008/%E5%B0%8F%E9%97%A8%E6%88%B7/%E5%AD%A6%E7%A7%91%E5%B7%A5%E5%85%B7/%E5%9C%B0%E7%90%86/index.html", icon: "mdi-earth", color: "#2e2a61", colSpan: 2, rowSpan: 1 },
              { name: "（地）地理活页课本", desc: "交互式地理活页课本", to: "http://10.181.201.182:3008/%E5%B0%8F%E9%97%A8%E6%88%B7/%E5%AD%A6%E7%A7%91%E5%B7%A5%E5%85%B7/%E5%9C%B0%E7%90%86/%E5%9C%B0%E7%90%86%E6%B4%BB%E9%A1%B5%E8%AF%BE%E6%9C%AC.html", icon: "mdi-earth", color: "#2e2a61", colSpan: 2, rowSpan: 1 },
            ],
            loadingItems: {},
          };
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
          if (window.__TAURI__ && window.ipcRenderer) {
            this._subjectsHandler = function (e, res) {
              res &&
                res.ok &&
                Array.isArray(res.items) &&
                res.items.length > 0 &&
                (self.subjectTools = res.items);
            };
            window.ipcRenderer.on(
              "anydoor.subjects.get.reply",
              this._subjectsHandler
            );
            window.ipcRenderer.send("anydoor.subjects.get");
          }
        },
        beforeDestroy: function () {
          window.ipcRenderer &&
            this._subjectsHandler &&
            window.ipcRenderer.removeListener(
              "anydoor.subjects.get.reply",
              this._subjectsHandler
            );
        },
        methods: {
          handleClick: function (tool) {
            var self = this;
            if ("Random" === tool.name) return this.handleRandomClick();
            tool.showLoading &&
              (this.$set(this.loadingItems, tool.name, true),
              setTimeout(function () {
                self.$set(self.loadingItems, tool.name, false);
              }, 2000));
            tool.click &&
              tool.click(function (ok) {
                false === ok &&
                  self.$store.commit("openDialog", {
                    title: "敬请期待",
                    text: "功能尚未上线，敬请期待",
                    btna: "我知道啦",
                    btnb: "",
                    funa: function () {},
                  });
              });
          },
          handleRandomClick: function () {
            var self = this;
            this.$set(this.loadingItems, "Random", true);
            setTimeout(function () {
              self.$set(self.loadingItems, "Random", false);
            }, 2000);
            window.ipcRenderer.once("tool.open.reply", function (e, res) {
              (res && res.success) ||
                (res && res.needInstall
                  ? self.$store.commit("openDialog", {
                      title: "安装 Random",
                      text:
                        "版本: " +
                        (res.version || "") +
                        "<br/><br/>是否下载并安装？",
                      btna: "确定",
                      btnb: "取消",
                      funa: function () {
                        window.ipcRenderer.send("tool.random.install");
                      },
                      funb: function () {},
                    })
                  : self.$store.commit("openSnackbar", {
                      message: (res && res.error) || "获取安装信息失败",
                      type: "error",
                      timeout: 5000,
                    }));
            });
            window.ipcRenderer.removeAllListeners("tool.random.install.reply");
            window.ipcRenderer.once(
              "tool.random.install.reply",
              function (e, res) {
                res &&
                  !res.ok &&
                  self.$store.commit("openSnackbar", {
                    message: res.error || "安装失败",
                    type: "error",
                    timeout: 5000,
                  });
              }
            );
            window.ipcRenderer.send("tool.open", { name: "random" });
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
    5540: function (e, t, o) {
      e.exports = o.p + "img/Neon.e9b8d0fc.png";
    },
    9245: function (e, t, o) {
      e.exports = o.p + "img/Presto.27fe5cd5.png";
    },
    4573: function (e, t, o) {
      e.exports = o.p + "img/Random.f82e7416.png";
    },
  },
]);