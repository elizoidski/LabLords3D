// Lab Lords 3D in the browser: the saved game, the voices, the pointer and the keyboard. The other half is src/web.rs.
"use strict";
(function () {
    const SLOTS = ["LabLords3D.save", "LabLords3D.auto.save"]; // the player's own, the autosave; with ".when" the time
    const LEVEL = "LabLords3D.graphics"; // 0 low, 1 medium, 2 high, 3 ultra low
    const DISPLAY = "LabLords3D.display"; // resolution and the like, as text
    let display = null;
    const TOUCH = "LabLords3D.touch"; // touch controls: 0 by the device, 1 on, 2 off
    let slot = null; // the saved game's bytes, read once
    // one player for every recording: iPhones only let one make a sound that was first started by a tap
    const player = new Audio();
    let voice = 0, waiting = false; // the number of the recording being played, 0 for none
    let voices = 0;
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
        if (voice) player.pause();
        player.onplaying = player.onerror = player.onended = null;
        voice = 0;
        waiting = false;
    }

    // ---------- phones: the size of the picture, which way round it is, and what covers its edges ----------
    const coarse = matchMedia("(pointer: coarse)");
    const apple = "standalone" in navigator; // iPhone and iPad
    const app = () => navigator.standalone === true || matchMedia("(display-mode: standalone), (display-mode: fullscreen)").matches && !document.fullscreenElement;
    let wish = 0;
    try { wish = parseInt(localStorage.getItem(TOUCH), 10) || 0; } catch (e) { /* by the device */ }
    const fingers = () => wish === 1 || (wish === 0 && coarse.matches);
    let turned = false, wide = 0, leaving = false;
    // (the page can only be asked for these through a style)
    const probe = document.createElement("div");
    probe.style.cssText = "position:fixed;visibility:hidden;pointer-events:none;padding:env(safe-area-inset-top) env(safe-area-inset-right) env(safe-area-inset-bottom) env(safe-area-inset-left)";
    document.body.appendChild(probe);
    let inset = [0, 0, 0, 0]; // left, top, right, bottom of the picture

    // A phone held upright shows the picture lying down: turn the phone and it is right, even with the turning locked.
    function lay() {
        const w = window.innerWidth, h = window.innerHeight;
        turned = fingers() && h > w && w < 700;
        wide = w;
        Object.assign(canvas.style, turned
            ? { position: "fixed", left: 0, top: 0, width: h + "px", height: w + "px", transformOrigin: "0 0", transform: `translateX(${w}px) rotate(90deg)` }
            : { position: "", left: "", top: "", width: "", height: "", transform: "" });
        const p = getComputedStyle(probe), px = (k) => parseFloat(p["padding" + k]) || 0;
        const [l, t, r, b] = [px("Left"), px("Top"), px("Right"), px("Bottom")];
        inset = turned ? [t, r, b, l] : [l, t, r, b];
        if (wasm_exports) resize(canvas, wasm_exports.resize);
    }
    window.ll_view = {
        // (more than 2 is work that nobody can see)
        ratio: () => fingers() ? Math.min(window.devicePixelRatio || 1, 2) : 1,
        point: (cx, cy) => {
            const k = window.ll_view.ratio();
            if (turned) return { x: cy * k, y: (wide - cx) * k };
            const r = canvas.getBoundingClientRect();
            return { x: (cx - r.left) * k, y: (cy - r.top) * k };
        },
    };
    lay();
    // (the size is not always the final one when the news comes)
    let again = 0;
    function settle() {
        lay();
        clearTimeout(again);
        again = setTimeout(lay, 350);
    }
    window.addEventListener("resize", settle);
    window.addEventListener("orientationchange", settle);
    document.addEventListener("fullscreenchange", settle);
    coarse.addEventListener("change", settle);

    // a note over the page, for what only the page knows
    function hint(text) {
        const el = document.createElement("div");
        el.textContent = text;
        el.style.cssText = "position:fixed;left:50%;bottom:calc(env(safe-area-inset-bottom) + 18px);transform:translateX(-50%);width:max-content;max-width:82vw;box-sizing:border-box;padding:12px 18px;border-radius:12px;border:1px solid #b6ff3c;color:#dfe6ea;background:#141a20f2;font:15px/1.4 system-ui,sans-serif;text-align:center";
        const gone = () => el.remove();
        el.addEventListener("click", gone);
        document.body.appendChild(el);
        setTimeout(gone, 9000);
    }
    function full(on) {
        if (app()) return;
        if (!on) return document.exitFullscreen && document.exitFullscreen().catch(() => {});
        // (the whole page, so that a turned picture stays turned)
        const el = fingers() ? document.documentElement : canvas;
        if (fingers() && (apple || !el.requestFullscreen)) return hint("For the whole screen: tap Share in your browser, then Add to Home Screen, and start Lab Lords from there.");
        el.requestFullscreen({ navigationUI: "hide" }).then(() => {
            if (fingers() && screen.orientation && screen.orientation.lock) return screen.orientation.lock("landscape");
        }).catch(() => {});
    }
    async function awake() {
        // (a phone would go dark while the player only watches)
        try { if (fingers() && navigator.wakeLock) await navigator.wakeLock.request("screen"); } catch (e) { /* low battery: let it sleep */ }
    }
    let tapped = false;
    function first_tap() {
        const a = window.ll_audio && window.ll_audio();
        if (a && a.state !== "running" && !document.hidden) a.resume();
        if (tapped || !fingers()) return;
        tapped = true;
        // a moment of silence, so that recordings may be played later on
        if (!voice) { player.src = "data:audio/wav;base64,UklGRiQAAABXQVZFZm10IBAAAAABAAEAQB8AAEAfAAABAAgAZGF0YQAAAAA="; player.play().catch(() => {}); }
        // (on an iPad every swipe down would leave full screen again)
        if (!apple && !app()) full(true);
        awake();
        history.pushState("game", "");
    }
    document.addEventListener("touchend", first_tap, { capture: true, passive: true });
    // the back button closes what is open, like Esc, as long as there is something to lose
    window.addEventListener("popstate", () => {
        if (!playing || !fingers()) return;
        history.pushState("game", "");
        press("Escape");
    });
    function press(code) {
        canvas.dispatchEvent(new KeyboardEvent("keydown", { code }));
        setTimeout(() => canvas.dispatchEvent(new KeyboardEvent("keyup", { code })), 120);
    }
    for (const kind of ["gesturestart", "dblclick", "selectstart"]) document.addEventListener(kind, (e) => { if (fingers()) e.preventDefault(); });
    // a good shake of the phone, and the crew dances (iPhones would ask first, so they go without)
    let shook = 0, shakes = 0;
    if (!apple) window.addEventListener("devicemotion", (e) => {
        const a = e.acceleration;
        if (!a || !tapped || Math.hypot(a.x || 0, a.y || 0, a.z || 0) < 17) return;
        const now = performance.now();
        if (now - shook < 120) return;
        shakes = now - shook < 700 ? shakes + 1 : 1;
        shook = now;
        if (shakes === 4) { shakes = -12; press("KeyY"); }
    });
    // the last frame before the page goes out of sight saves the game: phones close pages that nobody looks at
    function leave() {
        if (!wasm_exports || !wasm_memory || !fingers()) return;
        leaving = true;
        try { wasm_exports.frame(); } finally { leaving = false; }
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
                    const a = voice = ++voices;
                    const ready = () => { if (voice === a) waiting = false; };
                    waiting = true;
                    player.src = "voices/" + UTF8ToString(p, n);
                    player.volume = vol;
                    player.onplaying = player.onerror = ready;
                    player.onended = () => { if (voice === a) voice = 0; };
                    player.play().catch(ready);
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
                ll_coarse: () => coarse.matches,
                ll_touch_wish: () => wish,
                ll_keep_touch_wish: (n) => {
                    wish = n;
                    try { localStorage.setItem(TOUCH, String(n)); } catch (e) { /* by the device next time */ }
                    // (not in the middle of a frame)
                    setTimeout(lay, 0);
                },
                ll_ratio: () => window.ll_view.ratio(),
                ll_inset: (side) => inset[side],
                ll_buzz: (ms) => { if (navigator.vibrate) navigator.vibrate(ms); },
                ll_leaving: () => leaving,
                ll_installed: app,
                sapp_set_fullscreen: full,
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
        if (document.hidden) { leave(); if (a) a.suspend(); if (voice) player.pause(); }
        else { if (a) a.resume(); if (voice) player.play().catch(() => {}); awake(); settle(); }
    });
    window.addEventListener("beforeunload", (e) => { if (playing) e.preventDefault(); });
}());
