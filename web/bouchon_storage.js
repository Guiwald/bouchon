// Plugin miniquad : sauvegarde de Bouchon ! dans le localStorage du navigateur.
(function () {
    var pending = null;
    function str(ptr, len) {
        return new TextDecoder().decode(new Uint8Array(wasm_memory.buffer, ptr, len));
    }
    // Copie à l'ancienne (zone de texte cachée), si le navigateur n'a pas navigator.clipboard.
    function copy_fallback(text) {
        try {
            var t = document.createElement("textarea");
            t.value = text;
            t.setAttribute("readonly", "");
            t.style.position = "fixed";
            t.style.opacity = "0";
            document.body.appendChild(t);
            t.select();
            var ok = document.execCommand("copy");
            document.body.removeChild(t);
            var c = document.getElementById("glcanvas");
            if (c) c.focus();
            return ok;
        } catch (e) { return false; }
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
        // Défi du jour (v0.7) : la date locale, AAAAMMJJ.
        importObject.env.bouchon_today = function () {
            var d = new Date();
            return d.getFullYear() * 10000 + (d.getMonth() + 1) * 100 + d.getDate();
        };
        // Copie du texte de partage, juste après le toucher : 1 si la copie a été demandée au navigateur.
        importObject.env.bouchon_copy = function (p, l) {
            var text = str(p, l);
            try {
                if (navigator.clipboard && navigator.clipboard.writeText && window.isSecureContext) {
                    navigator.clipboard.writeText(text).catch(function () { copy_fallback(text); });
                    return 1;
                }
            } catch (e) { }
            return copy_fallback(text) ? 1 : 0;
        };
        importObject.env.bouchon_storage_set = function (kp, kl, vp, vl) {
            try { window.localStorage.setItem(str(kp, kl), str(vp, vl)); } catch (e) { }
        };
    }
    miniquad_add_plugin({ register_plugin: register_plugin, name: "bouchon_storage", version: 1 });
})();
