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
      var VContainer = n(8122);
      var VIcon = n(2029);
      var render = function () {
        var vm = this;
        var h = vm._self._c;
        return h(
          VContainer.A,
          {
            staticClass: "anydoor-page",
            class: vm.$vuetify.theme.dark ? "ad-dark" : "ad-light",
            attrs: { fluid: "" },
          },
          [
            h("div", { staticClass: "ad-shell" }, [
              h("header", { staticClass: "ad-header" }, [
                h("div", { staticClass: "ad-brand" }, [
                  h("img", {
                    staticClass: "ad-emblem",
                    attrs: {
                      src: "./img/chunhui-emblem.png",
                      alt: "春晖中学校徽",
                    },
                  }),
                  h("h1", { staticClass: "ad-title" }, [
                    h("span", { staticClass: "ad-title-cwu" }, [vm._v("春戊")]),
                    h("span", { staticClass: "ad-title-de" }, [
                      vm._v("de任意门"),
                    ]),
                  ]),
                ]),
                h("div", { staticClass: "ad-subbar" }, [
                  h("span", { staticClass: "ad-sub" }, [
                    vm._v("推开这扇门，去想去的地方"),
                  ]),
                  h(
                    "div",
                    { staticClass: "ad-pills" },
                    vm._l(vm.quickActions, function (q) {
                      return h(
                        "div",
                        { key: q.name, staticClass: "ad-pill-wrap" },
                        [
                          h(
                            "button",
                            {
                              staticClass: "ad-pill",
                              attrs: { type: "button", title: q.name },
                              on: {
                                click: function () {
                                  return vm.openInApp(q.to, q.name);
                                },
                              },
                            },
                            [
                              h(
                                VIcon.A,
                                { staticClass: "ad-pill-ic", attrs: { size: 15 } },
                                [vm._v(vm._s(q.icon))]
                              ),
                              h("span", [vm._v(vm._s(q.name))]),
                            ]
                          ),
                          h(
                            "button",
                            {
                              staticClass: "ad-pill-ext",
                              attrs: {
                                type: "button",
                                title: "在外部浏览器中打开 " + q.name,
                                "aria-label": "在外部浏览器中打开 " + q.name,
                              },
                              on: {
                                click: function (ev) {
                                  ev.stopPropagation();
                                  return vm.openExternal(q.to);
                                },
                              },
                            },
                            [
                              h(VIcon.A, { attrs: { size: 12 } }, [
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
              h(
                "nav",
                { staticClass: "ad-grid", attrs: { "aria-label": "春戊任意门导航" } },
                vm._l(vm.item.basic, function (tile, idx) {
                  var isHero = (tile.rowSpan || 1) >= 2;
                  return h(
                    "div",
                    {
                      key: idx,
                      staticClass: "ad-tile-wrap",
                      style: {
                        gridColumn: "span " + (tile.colSpan || 2),
                        gridRow: "span " + (tile.rowSpan || 1),
                      },
                    },
                    [
                      h(
                        "button",
                        {
                          staticClass: "ad-tile",
                          class: { "ad-tile-hero": isHero },
                          style: { backgroundColor: tile.color || "#1976d2" },
                          attrs: {
                            type: "button",
                            title:
                              tile.name +
                              (tile.name === "学科工具"
                                ? "（切换至工具箱）"
                                : "（点击在软件内打开）"),
                          },
                          on: {
                            click: function () {
                              return vm.handleTileClick(tile);
                            },
                          },
                        },
                        [
                          h("div", { staticClass: "ad-tile-inner" }, [
                            h(
                              VIcon.A,
                              {
                                staticClass: "ad-tile-icon",
                                attrs: { size: isHero ? 36 : 22, color: "#fff" },
                              },
                              [vm._v(vm._s(tile.icon))]
                            ),
                            h("span", { staticClass: "ad-tile-label" }, [
                              vm._v(vm._s(tile.name)),
                            ]),
                          ]),
                        ]
                      ),
                      h(
                        "button",
                        {
                          staticClass: "ad-tile-ext",
                          attrs: {
                            type: "button",
                            title: "在外部浏览器中打开",
                            "aria-label": "在外部浏览器中打开 " + tile.name,
                          },
                          on: {
                            click: function (ev) {
                              ev.stopPropagation();
                              return vm.openExternal(tile.to);
                            },
                          },
                        },
                        [
                          h(
                            VIcon.A,
                            { attrs: { size: 13, color: "#fff" } },
                            [vm._v("mdi-open-in-new")]
                          ),
                        ]
                      ),
                    ]
                  );
                }),
                0
              ),
              h("section", { staticClass: "ad-cd" }, [
                h("div", { staticClass: "ad-cd-ic" }, [
                  h(VIcon.A, { attrs: { size: 28, color: "#e09f2d" } }, [
                    vm._v("mdi-timer-sand"),
                  ]),
                ]),
                h("div", { staticClass: "ad-cd-main" }, [
                  h("div", { staticClass: "ad-cd-title" }, [
                    vm._v(vm._s(vm.countdown.title)),
                  ]),
                  h("div", { staticClass: "ad-cd-date" }, [
                    vm._v(vm._s(vm.countdown.dateLabel)),
                  ]),
                ]),
                h("div", { staticClass: "ad-cd-num" }, [
                  h("span", { staticClass: "ad-cd-n" }, [
                    vm._v(vm._s(vm.countdownDays)),
                  ]),
                  h("span", { staticClass: "ad-cd-unit" }, [vm._v("天")]),
                ]),
              ]),
            ]),
          ]
        );
      };
      var staticRenderFns = [];
      var component = {
        data: function () {
          return {
            quickActions: [
              {
                name: "云上春晖 AI",
                to: "http://10.181.201.181/chat/",
                icon: "mdi-brain",
              },
              {
                name: "任意门网页版",
                to: "http://10.181.201.182:3008/",
                icon: "mdi-web",
              },
            ],
            item: {
              basic: [
                { icon: "mdi-school-outline", name: "校园网", to: "http://10.181.200.3/home/home4pc/", color: "#471100", colSpan: 2, rowSpan: 2 },
                { icon: "mdi-cloud-outline", name: "云上春晖（网页）", to: "http://10.181.201.188:5000/", color: "#087bee", colSpan: 2, rowSpan: 1 },
                { icon: "mdi-image", name: "春晖图库", to: "http://10.181.201.188/photo/", color: "#e9b455", colSpan: 2, rowSpan: 1 },
                { icon: "mdi-video", name: "春晖视频", to: "http://10.181.201.185:82/", color: "#e8756a", colSpan: 2, rowSpan: 1 },
                { icon: "mdi-cloud-upload-outline", name: "素材上传通道", to: "http://10.181.201.182:3002/", color: "#9d8ce6", colSpan: 2, rowSpan: 1 },
                { icon: "mdi-email-outline", name: "互动云笺", to: "http://10.181.201.182:3003/", color: "#4fb3a9", colSpan: 2, rowSpan: 1 },
                { icon: "mdi-cards-heart-outline", name: "真心话大冒险", to: "http://10.181.201.182:3008/Truth%20or%20Dare.html", color: "#e08bb0", colSpan: 2, rowSpan: 1 },
                { icon: "mdi-dice-multiple-outline", name: "学号抽奖", to: "http://10.181.201.182:3008/Student%20ID%20Raffle.html", color: "#a7c05a", colSpan: 2, rowSpan: 1 },
                { icon: "mdi-star-outline", name: "评分系统", to: "http://10.181.201.182:3001/", color: "#6fbf8f", colSpan: 2, rowSpan: 1 },
                { icon: "mdi-magnify", name: "失物招领", to: "http://10.181.200.3/lostAndFound/lostAndFoundList/", color: "#ffa0dc", colSpan: 2, rowSpan: 1 },
                { icon: "mdi-seat-outline", name: "班级排座", to: "http://10.181.201.182:3012/", color: "#13a9e0", colSpan: 2, rowSpan: 1 },
                { icon: "mdi-timer-sand", name: "倒计时", to: "http://10.181.201.182:3008/Countdown.html", color: "#736755", colSpan: 2, rowSpan: 1 },
                { icon: "mdi-clipboard-text-outline", name: "作业提交与批阅", to: "http://10.181.201.182:3010/", color: "#c28ce6", colSpan: 2, rowSpan: 1 },
                { icon: "mdi-wrench-outline", name: "报修系统", to: "http://10.181.201.182:3011/", color: "#38616e", colSpan: 2, rowSpan: 1 },
                { icon: "mdi-calendar-clock", name: "课表查询", to: "http://10.181.200.3/subjectArrangement/ClassClassArrangement_JustForView/", color: "#8083a9", colSpan: 2, rowSpan: 1 },
                { icon: "mdi-television-classic", name: "春晖直播", to: "http://10.181.201.182:3008/%E6%98%A5%E6%99%96%E7%9B%B4%E6%92%AD.html", color: "#1d2500", colSpan: 2, rowSpan: 1 },
                { icon: "mdi-clock-outline", name: "全屏时钟", to: "http://10.181.201.182:3008/%E6%97%B6%E9%92%9F.html", color: "#a52949", colSpan: 2, rowSpan: 1 },
                { icon: "mdi-music-note-outline", name: "春晖之声投稿/点歌", to: "http://10.181.203.65:3002/", color: "#e98f55", colSpan: 2, rowSpan: 1 },
                { icon: "mdi-book-open-page-variant-outline", name: "学科工具", to: "http://10.181.201.182:3008/%E5%B0%8F%E9%97%A8%E6%88%B7/xueke.html", color: "#1266bb", colSpan: 2, rowSpan: 1 },
              ],
            },
            countdown: {
              title: "离2027届首考还有",
              dateLabel: "2027年1月6日",
              date: "2027-01-06",
            },
            liveLoaded: false,
          };
        },
        computed: {
          countdownDays: function () {
            var parts = String(this.countdown.date || "")
              .split("-")
              .map(Number);
            if (parts.length !== 3 || parts.some(isNaN)) return "--";
            var target = new Date(parts[0], parts[1] - 1, parts[2]);
            var now = new Date();
            var today = new Date(
              now.getFullYear(),
              now.getMonth(),
              now.getDate()
            );
            var diff = Math.round(
              (target.getTime() - today.getTime()) / 86400000
            );
            return diff < 0 ? 0 : diff;
          },
        },
        mounted: function () {
          var self = this;
          if (window.__TAURI__ && window.ipcRenderer) {
            this._anydoorNavHandler = function (ev, payload) {
              if (
                payload &&
                payload.ok &&
                Array.isArray(payload.items) &&
                payload.items.length > 0
              ) {
                self.item.basic = payload.items;
                self.liveLoaded = !!payload.live;
              }
            };
            this._anydoorCdHandler = function (ev, payload) {
              if (payload && payload.ok && payload.data && payload.data.date) {
                self.countdown = payload.data;
              }
            };
            window.ipcRenderer.on(
              "anydoor.nav.get.reply",
              this._anydoorNavHandler
            );
            window.ipcRenderer.on(
              "anydoor.countdown.get.reply",
              this._anydoorCdHandler
            );
            window.ipcRenderer.send("anydoor.nav.get");
            window.ipcRenderer.send("anydoor.countdown.get");
          }
        },
        beforeDestroy: function () {
          if (window.ipcRenderer) {
            if (this._anydoorNavHandler) {
              window.ipcRenderer.removeListener(
                "anydoor.nav.get.reply",
                this._anydoorNavHandler
              );
            }
            if (this._anydoorCdHandler) {
              window.ipcRenderer.removeListener(
                "anydoor.countdown.get.reply",
                this._anydoorCdHandler
              );
            }
          }
        },
        methods: {
          handleTileClick: function (tile) {
            if (!tile) return;
            if (
              tile.name === "学科工具" ||
              (tile.to && tile.to.indexOf("xueke.html") !== -1)
            ) {
              if (this.$router) {
                this.$router.push({ path: "/tools", query: { tab: "subject" } });
                return;
              }
            }
            this.openInApp(tile.to, tile.name);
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