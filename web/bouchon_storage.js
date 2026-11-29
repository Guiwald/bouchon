// Plugin miniquad : sauvegarde de Bouchon ! dans le localStorage du navigateur.
(function () {
    var pending = null;
    function str(ptr, len) {
        return new TextDecoder().decode(new Uint8Array(wasm_memory.buffer, ptr, len));
    }
    function register_plugin(importObject) {
        importObject.env.bouchon_storage_get = function (kp, kl) {
            var v = null;
            try { v = window.localStorage.getItem(str(kp, kl)); } catch (e) { v = null; }
            if (v === null) { pending = null; return 0; }
            pending = new TextEncoder().encode(v);
            return pending.length;
        };
        importObject.env.bouchon_storage_take = function (dst, len) {
            if (pending === null) return;
            new Uint8Array(wasm_memory.buffer, dst, len).set(pending.subarray(0, len));
            pending = null;
        };
        importObject.env.bouchon_locale_get = function () {
            var langs = (navigator.languages && navigator.languages.length) ? navigator.languages : [navigator.language || ""];
            pending = new TextEncoder().encode(String(langs[0] || ""));
            return pending.length;
        };
        importObject.env.bouchon_vibrate = function (ms) {
            try { if (navigator.vibrate) navigator.vibrate(ms); } catch (e) { }
        };
        importObject.env.bouchon_storage_set = function (kp, kl, vp, vl) {
            try { window.localStorage.setItem(str(kp, kl), str(vp, vl)); } catch (e) { }
        };
    }
    miniquad_add_plugin({ register_plugin: register_plugin, name: "bouchon_storage", version: 1 });
})();
