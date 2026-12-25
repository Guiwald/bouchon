// Plugin miniquad : sauvegarde de Bouchon ! dans le localStorage du navigateur.
(function () {
    var pending = null;
    // Copie du texte de partage : 0 rien, 1 en cours, 2 copié, 3 refusé (lu par le jeu à chaque image).
    var copy_state = 0;
    // Un autre onglet a enregistré (l'événement « storage » ne vient jamais de l'onglet qui écrit).
    var changed = 0;
    window.addEventListener("storage", function (e) {
        if (e.key === "bouchon_save_v2" && e.newValue !== null) changed = 1;
    });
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
        importObject.env.bouchon_storage_changed = function () {
            var c = changed;
            changed = 0;
            return c;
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
        // Copie du texte de partage, juste après le toucher. Le résultat arrive plus tard : bouchon_copy_state.
        importObject.env.bouchon_copy = function (p, l) {
            var text = str(p, l);
            copy_state = 1;
            try {
                if (navigator.clipboard && navigator.clipboard.writeText && window.isSecureContext) {
                    navigator.clipboard.writeText(text).then(
                        function () { copy_state = 2; },
                        function () { copy_state = copy_fallback(text) ? 2 : 3; });
                    return 1;
                }
            } catch (e) { }
            copy_state = copy_fallback(text) ? 2 : 3;
            return 1;
        };
        importObject.env.bouchon_copy_state = function () { return copy_state; };
        importObject.env.bouchon_storage_set = function (kp, kl, vp, vl) {
            try { window.localStorage.setItem(str(kp, kl), str(vp, vl)); }
            catch (e) { console.error("Bouchon ! : sauvegarde impossible", e); }
        };
    }
    miniquad_add_plugin({ register_plugin: register_plugin, name: "bouchon_storage", version: 1 });
})();
