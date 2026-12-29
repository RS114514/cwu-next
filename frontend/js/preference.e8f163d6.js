"use strict";
(self["webpackChunkcwu"] = self["webpackChunkcwu"] || []).push([
  [516],
  {
    6922: function (e, t, n) {
      n.r(t);
      n.d(t, {
        default: function () {
          return v;
        },
      });
      var VBtn = n(6099),
        VCard = n(89),
        VContainer = n(8122),
        VDivider = n(9975),
        VIcon = n(2029),
        VSelect = n(5379),
        VSwitch = n(5769),
        VTextField = n(4636);

      function formatAppVersion() {
        var raw = String(window.cwuAppVersion || "3.0.0-beta.3").trim().replace(/^v/i, "");
        var m = raw.match(/^(.+)-beta\.(\d+)$/i);
        if (m) return "版本 " + raw + "（Beta " + m[2] + " 测试版）";
        var rc = raw.match(/^(.+)-rc\.(\d+)$/i);
        if (rc) return "版本 " + raw + "（RC " + rc[2] + " 候选版）";
        return "版本 " + raw;
      }

      var render = function () {
        var vm = this,
          h = vm._self._c;
        return h(VContainer.A, { staticClass: "d-flex align-start justify-center" }, [
          vm.loading
            ? vm._e()
            : h(
                "div",
                { staticStyle: { width: "580px", "max-width": "100%" } },
                vm._l(vm.preference, function (group, gi) {
                  return h("div", { key: gi, staticClass: "mt-4" }, [
                    vm._v(" " + vm._s(group.name) + " "),
                    h(
                      VCard.A,
                      { staticClass: "mt-2 pa-0", staticStyle: { width: "100%" } },
                      vm._l(group.value, function (item, ii) {
                        return h("div", { key: ii }, [
                          0 !== ii ? h(VDivider.A) : vm._e(),
                          h("span", { staticClass: "py-3 px-4 text-body-1 d-flex" }, [
                            "info" == item.type ||
                            ("button" == item.type && "春戊客户端" == item.title)
                              ? h("img", {
                                  staticClass: "my-auto mr-4",
                                  staticStyle: { width: "30px", height: "30px" },
                                  attrs: { src: "/cwu.ico" },
                                })
                              : vm._e(),
                            h(
                              "span",
                              {
                                staticClass: "my-auto pr-5",
                                staticStyle: {
                                  "line-height": "120%",
                                  "min-width": "0",
                                  flex: "1",
                                },
                              },
                              [
                                vm._v(vm._s(item.title)),
                                h("br"),
                                h("span", { staticClass: "text-body-2 text--secondary" }, [
                                  vm._v(" " + vm._s(item.subtitle) + " "),
                                ]),
                              ]
                            ),
                            "select" == item.type
                              ? h(VSelect.A, {
                                  staticClass: "my-auto ml-auto",
                                  staticStyle: { width: "150px", "max-width": "150px" },
                                  attrs: {
                                    items: item.options,
                                    "item-text": "0",
                                    "item-value": "1",
                                    outlined: "",
                                    dense: "",
                                    "hide-details": "",
                                  },
                                  on: { change: item.onChange },
                                  model: {
                                    value: item.value,
                                    callback: function (val) {
                                      vm.$set(item, "value", val);
                                    },
                                    expression: "item.value",
                                  },
                                })
                              : "switch" == item.type
                                ? h(VSwitch.A, {
                                    staticClass: "my-auto ml-auto",
                                    attrs: { color: "info", dense: "", "hide-details": "" },
                                    on: { change: item.onChange },
                                    model: {
                                      value: item.value,
                                      callback: function (val) {
                                        vm.$set(item, "value", val);
                                      },
                                      expression: "item.value",
                                    },
                                  })
                                : "button" == item.type
                                  ? h(
                                      VBtn.A,
                                      {
                                        staticClass: "my-auto ml-auto",
                                        attrs: { color: "info", elevation: "2", small: "" },
                                        on: {
                                          click: function () {
                                            return item.onChange();
                                          },
                                        },
                                      },
                                      [vm._v(vm._s(item.btn))]
                                    )
                                  : "pathButton" == item.type
                                    ? h(
                                        VBtn.A,
                                        {
                                          staticClass: "my-auto ml-auto",
                                          attrs: { color: "info", elevation: "2", small: "" },
                                          on: {
                                            click: function () {
                                              return item.onSelect();
                                            },
                                          },
                                        },
                                        [vm._v("浏览文件夹")]
                                      )
                                    : "pathField" == item.type
                                      ? h(VTextField.A, {
                                          staticClass: "my-auto ml-auto",
                                          staticStyle: { "min-width": "260px" },
                                          attrs: {
                                            label: "",
                                            outlined: "",
                                            dense: "",
                                            "hide-details": "",
                                            "append-outer-icon": "mdi-folder-open",
                                          },
                                          on: {
                                            change: item.onChange,
                                            "click:append-outer": function () {
                                              return item.onSelect();
                                            },
                                          },
                                          model: {
                                            value: item.value,
                                            callback: function (val) {
                                              vm.$set(item, "value", val);
                                            },
                                            expression: "item.value",
                                          },
                                        })
                                      : "icon" == item.type
                                        ? h(
                                            VBtn.A,
                                            {
                                              staticClass: "my-auto ml-auto",
                                              attrs: { icon: "", small: "" },
                                              on: {
                                                click: function () {
                                                  return item.onChange();
                                                },
                                              },
                                            },
                                            [h(VIcon.A, [vm._v(vm._s(item.icon))])]
                                          )
                                        : vm._e(),
                          ]),
                        ]);
                      }),
                      0
                    ),
                  ]);
                }),
                0
              ),
        ]);
      };

      var staticRenderFns = [];
      var component = {
        data: function () {
          var self = this;
          return {
            loading: true,
            preference: [
              {
                name: "外观",
                value: [
                  {
                    title: "跟随系统外观",
                    subtitle: "自动与 macOS / Windows 深浅色模式保持一致",
                    type: "switch",
                    value: false,
                    onChange: function (val) {
                      if (window.cwuTheme) {
                        window.cwuTheme.setFollowSystem(val, self);
                        self.preference[0].value[1].value = !!self.$vuetify.theme.dark;
                      } else {
                        window.localStorage.darkFollowSystem = String(!!val);
                      }
                    },
                  },
                  {
                    title: "深色模式",
                    subtitle: "手动切换浅色 / 深色（切换后将关闭跟随系统）",
                    type: "switch",
                    value: false,
                    onChange: function (val) {
                      if (window.cwuTheme) {
                        window.cwuTheme.setManualDark(val, self);
                        self.preference[0].value[0].value = false;
                      } else {
                        self.$vuetify.theme.dark = val;
                        window.localStorage.dark = val;
                        window.localStorage.darkFollowSystem = "false";
                        window.ipcRenderer.send("dark.toggle", val);
                      }
                      window.$analyst && window.$analyst("config_darkMode_toggle_" + val);
                    },
                  },
                ],
              },
              {
                name: "行为",
                value: [
                  {
                    title: "开机自启动",
                    subtitle: "开机时在后台静默启动（macOS 请先移至“应用程序”后再开启）",
                    type: "switch",
                    value: false,
                    onChange: function (val) {
                      window.ipcRenderer.send("preference.setAutoLaunch", val);
                      window.$analyst && window.$analyst("config_autoLaunch_toggle_" + val);
                    },
                  },
                  {
                    title: "公告提醒",
                    subtitle: "收到新公告后发送通知",
                    type: "switch",
                    value: false,
                    onChange: function (val) {
                      window.ipcRenderer.send("preference.setNotifyWhenUpdate", val);
                      window.$analyst && window.$analyst("config_notifyWhenUpdate_toggle_" + val);
                    },
                  },
                  {
                    title: "壁纸更换",
                    subtitle: "自动更换每日精选壁纸，如果没有正常切换请重启客户端",
                    type: "switch",
                    value: false,
                    onChange: function (val) {
                      window.ipcRenderer.send("preference.setAutoChangeWallpaper", val);
                      window.$analyst &&
                        window.$analyst("config_autoChangeWallpaper_toggle_" + val);
                    },
                  },
                ],
              },
              {
                name: "文件",
                value: [
                  {
                    title: "下载位置",
                    subtitle: "选择下载文件时的默认保存位置",
                    type: "select",
                    value: "",
                    options: [
                      ["桌面", "desktop"],
                      ["下载文件夹", "downloads"],
                      ["每次询问我", "query"],
                    ],
                    onChange: function (val) {
                      window.ipcRenderer.send("preference.setAutoSavePath", val);
                    },
                  },
                  {
                    title: "云上春晖班级文件夹",
                    subtitle: "设置班级共享文件夹的路径",
                    type: "pathButton",
                    value: "",
                    onSelect: function () {
                      var item = this;
                      window.ipcRenderer.send("cloud.files.selectDirectory");
                      window.ipcRenderer.once("cloud.files.selectDirectory.reply", function (_e, res) {
                        if (res && res.path) {
                          item.value = res.path;
                          item.subtitle = res.path;
                          window.ipcRenderer.send("preference.setCloudLocalPath", res.path);
                          window.ipcRenderer.send("preference.setCloudRootPath", res.path);
                        }
                      });
                    },
                  },
                  {
                    title: "显示隐藏的项目",
                    subtitle: "云上春晖显示隐藏的项目",
                    type: "switch",
                    value: false,
                    onChange: function (val) {
                      window.ipcRenderer.send("preference.setShowHiddenItems", val);
                    },
                  },
                  {
                    title: "显示后缀名",
                    subtitle: "云上春晖显示文件后缀名",
                    type: "switch",
                    value: false,
                    onChange: function (val) {
                      window.ipcRenderer.send("preference.setShowFileExtensions", val);
                    },
                  },
                ],
              },
              {
                name: "高级",
                value: [
                  {
                    title: "开发者工具",
                    subtitle: "随意修改页面参数可能导致应用异常，请谨慎操作",
                    type: "button",
                    btn: "打开",
                    onChange: function () {
                      window.ipcRenderer.send("preference.openDevTools");
                    },
                  },
                ],
              },
              {
                name: "关于",
                value: [
                  {
                    title: "春戊客户端",
                    subtitle: formatAppVersion(),
                    type: "button",
                    btn: "检查更新",
                    onChange: function () {
                      window.ipcRenderer.send("preference.checkUpdate");
                    },
                  },
                ],
              },
            ],
          };
        },
        watch: {
          "$vuetify.theme.dark": function (val) {
            this.preference[0].value[1].value = !!val;
          },
        },
        mounted: function () {
          var self = this;
          this.preference[0].value[0].value = window.cwuTheme
            ? window.cwuTheme.isFollowingSystem()
            : window.localStorage.darkFollowSystem === "true";
          this.preference[0].value[1].value = !!this.$vuetify.theme.dark;
          this.preference[4].value[0].subtitle = formatAppVersion();
          window.ipcRenderer.send("preference.get");
          window.ipcRenderer.once("preference.get.reply", function (_e, res) {
            if (false === res) {
              self.$store.commit("openDialog", {
                title: "出错了",
                text: "数据库连接失败，请退出应用后重试",
                btna: "我知道了",
                btnb: "",
                funa: function () {
                  self.$router.go(-1);
                },
                funb: function () {},
              });
              return;
            }
            self.loading = false;
            self.preference[1].value[0].value = res.autoLaunch;
            self.preference[1].value[1].value = res.notifyWhenUpdate;
            self.preference[1].value[2].value = res.autoChangeWallpaper;
            self.preference[2].value[0].value = res.autoSavePath || "downloads";
            var cloudPath = res.cloudRootPath || res.cloudLocalPath || "";
            self.preference[2].value[1].value = cloudPath;
            if (cloudPath) self.preference[2].value[1].subtitle = cloudPath;
            if (undefined !== res.showHiddenItems) {
              self.preference[2].value[2].value = res.showHiddenItems;
            }
            if (undefined !== res.showFileExtensions) {
              self.preference[2].value[3].value = res.showFileExtensions;
            }
          });
        },
      };
      var normalize = n(1656);
      var m = (0, normalize.A)(component, render, staticRenderFns, false, null, null, null);
      var v = m.exports;
    },
  },
]);