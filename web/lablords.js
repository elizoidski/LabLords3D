// Lab Lords 3D in the browser: the saved game, the voices, the pointer and the keyboard. The other half is src/web.rs.
"use strict";
(function () {
    const SLOTS = ["LabLords3D.save", "LabLords3D.auto.save"]; // the player's own, the autosave; with ".when" the time
    const LEVEL = "LabLords3D.graphics"; // 0 low, 1 medium, 2 high, 3 ultra low
    const DISPLAY = "LabLords3D.display"; // resolution and the like, as text
    let display = null;
    let slot = null; // the saved game's bytes, read once
    let voice = null, waiting = false;
    let inside = true, playing = false;

    function read(k) {
        try {
            const s = localStorage.getItem(SLOTS[k]);
            return s === null ? null : Uint8Array.from(atob(s), (c) => c.charCodeAt(0));
        } catch (e) {
            console.warn("no saved game could be read", e);
            return null;
        }
    }
    function level() {
        try {
            const n = parseInt(localStorage.getItem(LEVEL), 10);
            return n >= 0 && n <= 3 ? n : -1;
        } catch (e) {
            return -1;
        }
    }
    // smooth edges cost a weak computer a lot, so Low (what everyone starts on) and Ultra Low go without
    const context = canvas.getContext;
    canvas.getContext = (kind, o) => context.call(canvas, kind, Object.assign({ antialias: level() === 1 || level() === 2, alpha: false }, o));
    function hush() {
        if (voice) { voice.onplaying = voice.onerror = null; voice.pause(); }
        voice = null;
        waiting = false;
    }

    miniquad_add_plugin({
        name: "lablords",
        version: 1,
        register_plugin: function (imports) {
            Object.assign(imports.env, {
                // (gl.js has everything the game draws with except this one)
                glDepthMask: (on) => gl.depthMask(!!on),
                // the first picture is drawn: the page's own loading screen can go
                ll_shown: () => { if (window.gameShown) window.gameShown(); },
                ll_save: function (k, p, n) {
                    const b = new Uint8Array(wasm_memory.buffer, p, n);
                    let s = "";
                    for (let i = 0; i < n; i += 8192) s += String.fromCharCode.apply(null, b.subarray(i, i + 8192));
                    try {
                        localStorage.setItem(SLOTS[k], btoa(s));
                        localStorage.setItem(SLOTS[k] + ".when", String(Date.now() / 1000));
                        return true;
                    } catch (e) {
                        console.warn("the game could not be saved", e);
                        return false;
                    }
                },
                ll_saved_len: function (k) { slot = read(k); return slot ? slot.length : -1; },
                ll_saved_get: function (p) { new Uint8Array(wasm_memory.buffer, p, slot.length).set(slot); slot = null; },
                ll_saved_when: function (k) { try { return parseFloat(localStorage.getItem(SLOTS[k] + ".when")) || 0; } catch (e) { return 0; } },
                ll_voice_play: function (p, n, vol) {
                    hush();
                    const a = voice = new Audio("voices/" + UTF8ToString(p, n));
                    const ready = () => { if (voice === a) waiting = false; };
                    waiting = true;
                    a.volume = vol;
                    a.onplaying = a.onerror = ready;
                    a.play().catch(ready);
                    setTimeout(ready, 8000);
                },
                ll_voice_stop: hush,
                ll_voice_waiting: () => waiting,
                ll_pointer_in: () => inside && document.hasFocus(),
                ll_full_screen: () => document.fullscreenElement !== null,
                ll_graphics: level,
                ll_keep_graphics: (n) => { try { localStorage.setItem(LEVEL, String(n)); } catch (e) { /* asked again next time */ } },
                ll_display_len: () => {
                    try { const s = localStorage.getItem(DISPLAY); display = s === null ? null : new TextEncoder().encode(s); } catch (e) { display = null; }
                    return display ? display.length : -1;
                },
                ll_display_get: (p) => { new Uint8Array(wasm_memory.buffer, p, display.length).set(display); },
                ll_keep_display: (p, n) => { try { localStorage.setItem(DISPLAY, UTF8ToString(p, n)); } catch (e) { /* normal again next time */ } },
                ll_playing: (on) => { playing = !!on; },
            });
        },
    });

    const down = new Set();
    document.documentElement.addEventListener("mouseleave", () => { inside = false; });
    document.documentElement.addEventListener("mouseenter", () => { inside = true; });
    canvas.addEventListener("contextmenu", (e) => e.preventDefault());
    canvas.addEventListener("pointerdown", (e) => {
        canvas.focus();
        // a drag that ends outside the window still has to end
        if (e.pointerType === "mouse") canvas.setPointerCapture(e.pointerId);
    });
    canvas.addEventListener("mousedown", (e) => { if (e.button !== 0) e.preventDefault(); });
    canvas.addEventListener("auxclick", (e) => e.preventDefault());
    canvas.addEventListener("keydown", (e) => {
        down.add(e.code);
        // keep the browser's own shortcuts off the game's keys (Ctrl+W, T, N and Ctrl+number stay the browser's)
        if (e.ctrlKey || e.altKey || e.code === "F11") e.preventDefault();
    });
    canvas.addEventListener("keyup", (e) => { down.delete(e.code); if (e.code.startsWith("Alt")) e.preventDefault(); });
    // keys let go while another window was active
    window.addEventListener("blur", () => {
        for (const code of [...down]) canvas.dispatchEvent(new KeyboardEvent("keyup", { code }));
        down.clear();
    });
    // the game counts notches: turn a touchpad's many small steps into a few
    let roll = 0;
    canvas.addEventListener("wheel", (e) => {
        e.preventDefault();
        e.stopImmediatePropagation();
        const d = e.deltaY * (e.deltaMode === 1 ? 33 : e.deltaMode === 2 ? 400 : 1);
        roll = Math.sign(d) === Math.sign(roll) ? roll + d : d;
        if (Math.abs(roll) >= 50) { wasm_exports.mouse_wheel(0, -Math.sign(roll)); roll = 0; }
    }, { capture: true, passive: false });
    // quiet while the tab is hidden (the game itself stands still then)
    document.addEventListener("visibilitychange", () => {
        const a = window.ll_audio && window.ll_audio();
        if (document.hidden) { if (a) a.suspend(); if (voice) voice.pause(); }
        else { if (a) a.resume(); if (voice) voice.play().catch(() => {}); }
    });
    window.addEventListener("beforeunload", (e) => { if (playing) e.preventDefault(); });
}());
