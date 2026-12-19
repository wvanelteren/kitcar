(function () {
  var hostNow = __kitcarGraphNow;
  var hostEntropy = __kitcarGraphEntropy;
  var hostUuid = __kitcarGraphUuid;
  var hostDigest = __kitcarGraphDigest;
  var hostEntries = __kitcarGraphEntries;
  var hostPage = __kitcarGraphPage;
  var hostMedia = __kitcarGraphMedia;
  var hostSend = __kitcarGraphSend;
  var hostMiss = __kitcarGraphMiss;

  var page = hostPage();
  var embedderWindow = globalThis.__kitcarEmbedder || null;
  delete globalThis.__kitcarEmbedder;
  var timers = [];
  var deferred = [];
  var MAX_DELAY = 5000;

  var spare = [];
  var frames = new Map();

  (function () {
    var count = globalThis.__kitcarFrameCount || 0;
    delete globalThis.__kitcarFrameCount;

    for (var index = 0; index < count; index += 1) {
      var view = globalThis["__kitcarFrameView" + index];
      var env = globalThis["__kitcarFrameEnv" + index];
      var pump = globalThis["__kitcarFramePump" + index];

      delete globalThis["__kitcarFrameView" + index];
      delete globalThis["__kitcarFrameEnv" + index];
      delete globalThis["__kitcarFramePump" + index];

      if (!view || !env) continue;

      spare.push({ view: view, env: env, pump: pump });
    }
  })();

  var schedule = function (id, delay, extra) {
    var wait = typeof delay === "number" && isFinite(delay) ? delay : 0;
    if (wait < 0) wait = 0;
    if (wait > MAX_DELAY) wait = MAX_DELAY;
    timers.push({ id: id, due: hostNow() + wait, extra: extra || [] });
  };

  var unschedule = function (id) {
    for (var index = 0; index < timers.length; index += 1) {
      if (timers[index].id === id) {
        timers.splice(index, 1);
        return;
      }
    }
  };

  var due = function () {
    var now = hostNow();
    var ready = [];
    var kept = [];

    for (var index = 0; index < timers.length; index += 1) {
      if (timers[index].due <= now) ready.push(timers[index]);
      else kept.push(timers[index]);
    }

    timers = kept;
    ready.sort(function (left, right) { return left.due - right.due; });
    return ready;
  };

  var BASE64 = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

  var toBase64 = function (bytes) {
    var out = "";

    for (var index = 0; index < bytes.length; index += 3) {
      var first = bytes[index];
      var second = index + 1 < bytes.length ? bytes[index + 1] : 0;
      var third = index + 2 < bytes.length ? bytes[index + 2] : 0;
      var word = (first << 16) | (second << 8) | third;

      out += BASE64.charAt((word >> 18) & 63);
      out += BASE64.charAt((word >> 12) & 63);
      out += index + 1 < bytes.length ? BASE64.charAt((word >> 6) & 63) : "=";
      out += index + 2 < bytes.length ? BASE64.charAt(word & 63) : "=";
    }

    return out;
  };

  var fromBase64 = function (text) {
    var clean = String(text).replace(/[^A-Za-z0-9+/]/g, "");
    var bytes = [];
    var held = 0;
    var bits = 0;

    for (var index = 0; index < clean.length; index += 1) {
      held = (held << 6) | BASE64.indexOf(clean.charAt(index));
      bits += 6;

      if (bits >= 8) {
        bits -= 8;
        bytes.push((held >> bits) & 255);
      }
    }

    return bytes;
  };

  var hexOf = function (bytes) {
    var digits = "0123456789abcdef";
    var out = "";
    for (var index = 0; index < bytes.length; index += 1) {
      out += digits.charAt(bytes[index] >> 4) + digits.charAt(bytes[index] & 15);
    }
    return out;
  };

  var bytesOfHex = function (hex) {
    var out = [];
    for (var index = 0; index + 1 < hex.length; index += 2) {
      out.push(parseInt(hex.slice(index, index + 2), 16));
    }
    return out;
  };

  var bodyOf = function (body) {
    if (body === null || body === undefined) return null;
    if (typeof body === "string") return { text: body };

    if (body instanceof ArrayBuffer) return { bytes: toBase64(new Uint8Array(body)) };
    if (ArrayBuffer.isView(body)) {
      return { bytes: toBase64(new Uint8Array(body.buffer, body.byteOffset, body.byteLength)) };
    }

    return { text: String(body) };
  };

  var sources = globalThis.__SOURCES || new WeakMap();
  delete globalThis.__SOURCES;

  globalThis.__BRIDGE = {
    sources: sources,

    embedder: function () {
      return embedderWindow;
    },

    frameElement: function () {
      return globalThis.__kitcarFrameElement || null;
    },

    now: function () {
      return hostNow();
    },

    random: function (count) {
      return hexOf(fromBase64(hostEntropy(count)));
    },

    uuid: function () {
      return hostUuid();
    },

    digest: function (algorithm, hex) {
      var out = hostDigest(String(algorithm), toBase64(bytesOfHex(String(hex))));
      return out === null ? null : hexOf(fromBase64(out));
    },

    entries: function (type) {
      return hostEntries(String(type));
    },

    pageUrl: function () {
      return page.url;
    },

    referrer: function () {
      return page.referrer;
    },

    initialCookies: function () {
      return String(page.cookies || "");
    },

    canPlayType: function (type) {
      return hostMedia(String(type));
    },

    schedule: schedule,
    unschedule: unschedule,

    request: function (method, url, headerJson, body, callback) {
      var carried = bodyOf(body);

      var headers = {};

      try {
        headers = JSON.parse(String(headerJson || "{}")) || {};
      } catch (error) {
        headers = {};
      }

      var answer = hostSend({
        method: String(method || "GET"),
        url: String(url || ""),
        headers: headers,
        body: carried && carried.text !== undefined ? carried.text : null,
        bodyBytes: carried && carried.bytes !== undefined ? carried.bytes : null
      });

      deferred.push([callback, answer]);
    },

    createFrame: function () {
      var pool = globalThis.__kitcarSparePool;
      var held = pool && typeof pool.shift === "function" ? pool.shift() : spare.shift();

      if (!held) {
        hostMiss("no spare child realm for an iframe");
        return null;
      }

      if (held.env && typeof held.env.setParentWindow === "function") {
        held.env.setParentWindow(globalThis);
      }
      frames.set(held.view, held);
      return held.view;
    },

    setFrameUrl: function (view, url) {
      var held = frames.get(view);
      if (held && held.env && typeof held.env.setUrl === "function") {
        held.env.setUrl(String(url || ""));
      }
    },

    setFrameCookies: function (view, value) {
      var held = frames.get(view);
      if (held && held.env && typeof held.env.setCookies === "function") {
        held.env.setCookies(String(value || ""));
      }
    },

    setFrameNavigation: function (view, url, started, duration, bytes) {
      var held = frames.get(view);
      if (held && held.env && typeof held.env.setNavigation === "function") {
        held.env.setNavigation(String(url || ""), started, duration, bytes);
      }
    },

    setFrameResource: function (view, name, initiator, started, duration, bytes) {
      var held = frames.get(view);
      if (held && held.env && typeof held.env.addResource === "function") {
        held.env.addResource(String(name || ""), String(initiator || ""), started, duration, bytes);
      }
    },

    broadcastCookies: function (value) {
      var text = String(value || "");
      frames.forEach(function (held) {
        if (!held.env) return;
        if (typeof held.env.setCookies === "function") held.env.setCookies(text);
        if (typeof held.env.broadcastCookies === "function") held.env.broadcastCookies(text);
      });
    },

    runInFrame: function (view, source, name, inline) {
      var held = frames.get(view);
      if (!held) return false;

      try {
        held.env.beginScript(String(name || "frame.js"), Boolean(inline), String(source));
        return held.env.evaluate(String(source));
      } catch (error) {
        hostMiss("frame script " + String(name) + ": " + String(error && error.message));
        return false;
      } finally {
        held.env.endScript();
      }
    },

    deliverMessage: function (view, message, origin, source) {
      var held = frames.get(view);
      if (!held) return false;

      try {
        held.env.deliverMessage(message, origin, source);
        return true;
      } catch (error) {
        hostMiss("frame postMessage: " + String(error && error.message));
        return false;
      }
    },

    miss: function (what) {
      hostMiss(String(what));
    }
  };

  globalThis.__PUMP = {
    step: function (env) {
      var owner = env || globalThis.__ENV;
      var ran = 0;
      var waiting = deferred;
      deferred = [];

      for (var index = 0; index < waiting.length; index += 1) {
        var answer = waiting[index][1];
        var headers = {};

        (answer.headers || []).forEach(function (pair) { headers[pair[0]] = pair[1]; });

        try {
          waiting[index][0](answer.status, JSON.stringify(headers), answer.body || "");
          ran += 1;
        } catch (error) {
          hostMiss("response callback: " + String(error && error.message));
        }
      }

      var ready = due();

      for (var at = 0; at < ready.length; at += 1) {
        try {
          owner.fire(ready[at].id, ready[at].extra);
          ran += 1;
        } catch (error) {
          hostMiss("timer " + ready[at].id + ": " + String(error && error.message));
        }
      }

      frames.forEach(function (held) {
        if (!held.pump) return;
        try {
          ran += held.pump.step(held.env);
        } catch (error) {
          hostMiss("frame pump: " + String(error && error.message));
        }
      });

      return ran;
    },

    pending: function () {
      var waiting = timers.length + deferred.length;

      frames.forEach(function (held) {
        if (held.pump) waiting += held.pump.pending();
      });

      return waiting;
    }
  };

  delete globalThis.__kitcarGraphNow;
  delete globalThis.__kitcarGraphEntropy;
  delete globalThis.__kitcarGraphUuid;
  delete globalThis.__kitcarGraphDigest;
  delete globalThis.__kitcarGraphEntries;
  delete globalThis.__kitcarGraphPage;
  delete globalThis.__kitcarGraphMedia;
  delete globalThis.__kitcarGraphSend;
  delete globalThis.__kitcarGraphMiss;
})();
