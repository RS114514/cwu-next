!(function (e) {
  var t = {};
  function n(r) {
    if (t[r]) return t[r].exports;
    var o = (t[r] = { i: r, l: !1, exports: {} });
    return (e[r].call(o.exports, o, o.exports, n), (o.l = !0), o.exports);
  }
  ((n.m = e),
    (n.c = t),
    (n.d = function (e, t, r) {
      n.o(e, t) || Object.defineProperty(e, t, { enumerable: !0, get: r });
    }),
    (n.r = function (e) {
      ("undefined" != typeof Symbol &&
        Symbol.toStringTag &&
        Object.defineProperty(e, Symbol.toStringTag, { value: "Module" }),
        Object.defineProperty(e, "__esModule", { value: !0 }));
    }),
    (n.t = function (e, t) {
      if ((1 & t && (e = n(e)), 8 & t)) return e;
      if (4 & t && "object" == typeof e && e && e.__esModule) return e;
      var r = Object.create(null);
      if (
        (n.r(r),
        Object.defineProperty(r, "default", { enumerable: !0, value: e }),
        2 & t && "string" != typeof e)
      )
        for (var o in e)
          n.d(
            r,
            o,
            function (t) {
              return e[t];
            }.bind(null, o),
          );
      return r;
    }),
    (n.n = function (e) {
      var t =
        e && e.__esModule
          ? function () {
              return e.default;
            }
          : function () {
              return e;
            };
      return (n.d(t, "a", t), t);
    }),
    (n.o = function (e, t) {
      return Object.prototype.hasOwnProperty.call(e, t);
    }),
    (n.p = ""),
    n((n.s = 2)));
})([
  function (e, t) {
    e.exports = require("electron");
  },
  function (e, t, n) {
    var r;
    !(function (o, i, a) {
      if (o) {
        for (
          var c,
            l = {
              8: "backspace",
              9: "tab",
              13: "enter",
              16: "shift",
              17: "ctrl",
              18: "alt",
              20: "capslock",
              27: "esc",
              32: "space",
              33: "pageup",
              34: "pagedown",
              35: "end",
              36: "home",
              37: "left",
              38: "up",
              39: "right",
              40: "down",
              45: "ins",
              46: "del",
              91: "meta",
              93: "meta",
              224: "meta",
            },
            u = {
              106: "*",
              107: "+",
              109: "-",
              110: ".",
              111: "/",
              186: ";",
              187: "=",
              188: ",",
              189: "-",
              190: ".",
              191: "/",
              192: "`",
              219: "[",
              220: "\\",
              221: "]",
              222: "'",
            },
            s = {
              "~": "`",
              "!": "1",
              "@": "2",
              "#": "3",
              $: "4",
              "%": "5",
              "^": "6",
              "&": "7",
              "*": "8",
              "(": "9",
              ")": "0",
              _: "-",
              "+": "=",
              ":": ";",
              '"': "'",
              "<": ",",
              ">": ".",
              "?": "/",
              "|": "\\",
            },
            f = {
              option: "alt",
              command: "meta",
              return: "enter",
              escape: "esc",
              plus: "+",
              mod: /Mac|iPod|iPhone|iPad/.test(navigator.platform)
                ? "meta"
                : "ctrl",
            },
            p = 1;
          p < 20;
          ++p
        )
          l[111 + p] = "f" + p;
        for (p = 0; p <= 9; ++p) l[p + 96] = p.toString();
        ((b.prototype.bind = function (e, t, n) {
          return (
            (e = e instanceof Array ? e : [e]),
            this._bindMultiple.call(this, e, t, n),
            this
          );
        }),
          (b.prototype.unbind = function (e, t) {
            return this.bind.call(this, e, function () {}, t);
          }),
          (b.prototype.trigger = function (e, t) {
            return (
              this._directMap[e + ":" + t] &&
                this._directMap[e + ":" + t]({}, e),
              this
            );
          }),
          (b.prototype.reset = function () {
            return ((this._callbacks = {}), (this._directMap = {}), this);
          }),
          (b.prototype.stopCallback = function (e, t) {
            if ((" " + t.className + " ").indexOf(" mousetrap ") > -1)
              return !1;
            if (
              (function e(t, n) {
                return null !== t && t !== i && (t === n || e(t.parentNode, n));
              })(t, this.target)
            )
              return !1;
            if ("composedPath" in e && "function" == typeof e.composedPath) {
              var n = e.composedPath()[0];
              n !== e.target && (t = n);
            }
            return (
              "INPUT" == t.tagName ||
              "SELECT" == t.tagName ||
              "TEXTAREA" == t.tagName ||
              t.isContentEditable
            );
          }),
          (b.prototype.handleKey = function () {
            var e = this;
            return e._handleKey.apply(e, arguments);
          }),
          (b.addKeycodes = function (e) {
            for (var t in e) e.hasOwnProperty(t) && (l[t] = e[t]);
            c = null;
          }),
          (b.init = function () {
            var e = b(i);
            for (var t in e)
              "_" !== t.charAt(0) &&
                (b[t] = (function (t) {
                  return function () {
                    return e[t].apply(e, arguments);
                  };
                })(t));
          }),
          b.init(),
          (o.Mousetrap = b),
          e.exports && (e.exports = b),
          void 0 ===
            (r = function () {
              return b;
            }.call(t, n, t, e)) || (e.exports = r));
      }
      function d(e, t, n) {
        e.addEventListener
          ? e.addEventListener(t, n, !1)
          : e.attachEvent("on" + t, n);
      }
      function h(e) {
        if ("keypress" == e.type) {
          var t = String.fromCharCode(e.which);
          return (e.shiftKey || (t = t.toLowerCase()), t);
        }
        return l[e.which]
          ? l[e.which]
          : u[e.which]
            ? u[e.which]
            : String.fromCharCode(e.which).toLowerCase();
      }
      function y(e) {
        return "shift" == e || "ctrl" == e || "alt" == e || "meta" == e;
      }
      function m(e, t, n) {
        return (
          n ||
            (n = (function () {
              if (!c)
                for (var e in ((c = {}), l))
                  (e > 95 && e < 112) || (l.hasOwnProperty(e) && (c[l[e]] = e));
              return c;
            })()[e]
              ? "keydown"
              : "keypress"),
          "keypress" == n && t.length && (n = "keydown"),
          n
        );
      }
      function v(e, t) {
        var n,
          r,
          o,
          i = [];
        for (
          n = (function (e) {
            return "+" === e
              ? ["+"]
              : (e = e.replace(/\+{2}/g, "+plus")).split("+");
          })(e),
            o = 0;
          o < n.length;
          ++o
        )
          ((r = n[o]),
            f[r] && (r = f[r]),
            t && "keypress" != t && s[r] && ((r = s[r]), i.push("shift")),
            y(r) && i.push(r));
        return { key: r, modifiers: i, action: (t = m(r, i, t)) };
      }
      function b(e) {
        var t = this;
        if (((e = e || i), !(t instanceof b))) return new b(e);
        ((t.target = e), (t._callbacks = {}), (t._directMap = {}));
        var n,
          r = {},
          o = !1,
          a = !1,
          c = !1;
        function l(e) {
          e = e || {};
          var t,
            n = !1;
          for (t in r) e[t] ? (n = !0) : (r[t] = 0);
          n || (c = !1);
        }
        function u(e, n, o, i, a, c) {
          var l,
            u,
            s,
            f,
            p = [],
            d = o.type;
          if (!t._callbacks[e]) return [];
          for (
            "keyup" == d && y(e) && (n = [e]), l = 0;
            l < t._callbacks[e].length;
            ++l
          )
            if (
              ((u = t._callbacks[e][l]),
              (i || !u.seq || r[u.seq] == u.level) &&
                d == u.action &&
                (("keypress" == d && !o.metaKey && !o.ctrlKey) ||
                  ((s = n),
                  (f = u.modifiers),
                  s.sort().join(",") === f.sort().join(","))))
            ) {
              var h = !i && u.combo == a,
                m = i && u.seq == i && u.level == c;
              ((h || m) && t._callbacks[e].splice(l, 1), p.push(u));
            }
          return p;
        }
        function s(e, n, r, o) {
          t.stopCallback(n, n.target || n.srcElement, r, o) ||
            (!1 === e(n, r) &&
              ((function (e) {
                e.preventDefault ? e.preventDefault() : (e.returnValue = !1);
              })(n),
              (function (e) {
                e.stopPropagation ? e.stopPropagation() : (e.cancelBubble = !0);
              })(n)));
        }
        function f(e) {
          "number" != typeof e.which && (e.which = e.keyCode);
          var n = h(e);
          n &&
            ("keyup" != e.type || o !== n
              ? t.handleKey(
                  n,
                  (function (e) {
                    var t = [];
                    return (
                      e.shiftKey && t.push("shift"),
                      e.altKey && t.push("alt"),
                      e.ctrlKey && t.push("ctrl"),
                      e.metaKey && t.push("meta"),
                      t
                    );
                  })(e),
                  e,
                )
              : (o = !1));
        }
        function p(e, t, i, a) {
          function u(t) {
            return function () {
              ((c = t), ++r[e], clearTimeout(n), (n = setTimeout(l, 1e3)));
            };
          }
          function f(t) {
            (s(i, t, e), "keyup" !== a && (o = h(t)), setTimeout(l, 10));
          }
          r[e] = 0;
          for (var p = 0; p < t.length; ++p) {
            var d = p + 1 === t.length ? f : u(a || v(t[p + 1]).action);
            m(t[p], d, a, e, p);
          }
        }
        function m(e, n, r, o, i) {
          t._directMap[e + ":" + r] = n;
          var a,
            c = (e = e.replace(/\s+/g, " ")).split(" ");
          c.length > 1
            ? p(e, c, n, r)
            : ((a = v(e, r)),
              (t._callbacks[a.key] = t._callbacks[a.key] || []),
              u(a.key, a.modifiers, { type: a.action }, o, e, i),
              t._callbacks[a.key][o ? "unshift" : "push"]({
                callback: n,
                modifiers: a.modifiers,
                action: a.action,
                seq: o,
                level: i,
                combo: e,
              }));
        }
        ((t._handleKey = function (e, t, n) {
          var r,
            o = u(e, t, n),
            i = {},
            f = 0,
            p = !1;
          for (r = 0; r < o.length; ++r)
            o[r].seq && (f = Math.max(f, o[r].level));
          for (r = 0; r < o.length; ++r)
            if (o[r].seq) {
              if (o[r].level != f) continue;
              ((p = !0),
                (i[o[r].seq] = 1),
                s(o[r].callback, n, o[r].combo, o[r].seq));
            } else p || s(o[r].callback, n, o[r].combo);
          var d = "keypress" == n.type && a;
          (n.type != c || y(e) || d || l(i), (a = p && "keydown" == n.type));
        }),
          (t._bindMultiple = function (e, t, n) {
            for (var r = 0; r < e.length; ++r) m(e[r], t, n);
          }),
          d(e, "keypress", f),
          d(e, "keydown", f),
          d(e, "keyup", f));
      }
    })(
      "undefined" != typeof window ? window : null,
      "undefined" != typeof window ? document : null,
    );
  },
  function (e, t, n) {
    e.exports = n(3);
  },
  function (e, t, n) {
    "use strict";
    n.r(t);
    var r = n(0),
      o = n(1),
      i = n.n(o);
    ((window.ipcRenderer = r.ipcRenderer),
      (window.apiUrl = process.env.apiUrl),
      (window.loginBaseURL = process.env.loginBaseURL),
      i.a.bind(
        [
          "alt",
          "ctrl+r",
          "ctrl+shift+r",
          "ctrl+shift+i",
          "ctrl+0",
          "ctrl+-",
          "ctrl+shift+=",
          "f11",
          "ctrl+m",
          "ctrl+w",
        ],
        () => !1,
      ));
  },
]);
