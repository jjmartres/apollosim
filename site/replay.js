// Replay of the Apollo 11 powered descent (data in timeline.js) and the theme toggle.
// The whole display is a pure function of the replay time, so pausing, seeking and
// restarting never leave a lamp or a gauge behind.
"use strict";

(() => {
  const $ = (id) => document.getElementById(id);
  const reduceMotion = window.matchMedia("(prefers-reduced-motion: reduce)");

  // ---------- Theme ----------

  const root = document.documentElement;
  const darkQuery = window.matchMedia("(prefers-color-scheme: dark)");
  const stored = () => {
    try {
      return localStorage.getItem("apollosim-theme");
    } catch {
      return null;
    }
  };
  const effectiveTheme = () => root.dataset.theme || (darkQuery.matches ? "dark" : "light");
  const toggle = $("theme-toggle");
  const syncToggle = () => {
    const dark = effectiveTheme() === "dark";
    toggle.setAttribute("aria-pressed", String(dark));
    toggle.setAttribute("aria-label", dark ? "Switch to light theme" : "Switch to dark theme");
  };
  toggle.addEventListener("click", () => {
    const next = effectiveTheme() === "dark" ? "light" : "dark";
    root.dataset.theme = next;
    try {
      localStorage.setItem("apollosim-theme", next);
    } catch {
      // Private browsing: the choice lasts for this visit only.
    }
    syncToggle();
  });
  darkQuery.addEventListener("change", () => {
    if (!stored()) {
      root.dataset.theme = darkQuery.matches ? "dark" : "light";
      syncToggle();
    }
  });
  root.dataset.theme = effectiveTheme();
  toggle.hidden = false; // Without JavaScript the system preference applies and there is no toggle.
  syncToggle();

  // ---------- Timeline ----------

  const seconds = (get) => {
    const [h, m, s] = get.split(":").map(Number);
    return h * 3600 + m * 60 + s;
  };
  const events = TIMELINE.map((e) => ({ ...e, t: seconds(e.get), set: e.set || {} }));
  const T0 = events[0].t;
  const TEND = events[events.length - 1].t + 6;
  const STOP = events.find((e) => e.set.throttle === "OFF" && e.t > T0).t;

  // Interpolated quantities: the values called out, joined by straight lines.
  const tracks = {};
  for (const key of ["alt", "hdot", "fwd"]) {
    tracks[key] = events.filter((e) => key in e.set).map((e) => [e.t, e.set[key]]);
  }
  const interpolate = (key, t) => {
    const pts = tracks[key];
    if (!pts.length || t < pts[0][0]) return null;
    for (let i = 1; i < pts.length; i++) {
      const [t1, v1] = pts[i];
      if (t <= t1) {
        const [t0, v0] = pts[i - 1];
        return t1 === t0 ? v1 : v0 + ((v1 - v0) * (t - t0)) / (t1 - t0);
      }
    }
    return pts[pts.length - 1][1];
  };

  // Discrete state: every event up to t applied in order.
  const stateAt = (t) => {
    const s = {
      prog: null, verb: null, noun: null, alarm: null, lamps: {}, lpd: null, fuel: null,
      dh: null, throttle: "OFF", quantity: false, contact: false, bingo: null, count: 0,
    };
    for (const e of events) {
      if (e.t > t) break;
      s.count++;
      for (const [k, v] of Object.entries(e.set)) {
        if (k === "lamps") Object.assign(s.lamps, v);
        else if (k === "bingo") s.bingo = { from: e.t, left: v };
        else if (!(k in tracks)) s[k] = v;
      }
    }
    for (const key of Object.keys(tracks)) s[key] = interpolate(key, t);
    return s;
  };

  // ---------- Rendering ----------

  const pad = (n, w) => String(Math.abs(Math.round(n))).padStart(w, "0");
  const getText = (t) => {
    const s = Math.floor(t);
    return `${pad(Math.floor(s / 3600), 3)}:${pad(Math.floor(s / 60) % 60, 2)}:${pad(s % 60, 2)}`;
  };
  // DSKY register: sign and five digits; `tenths` for the xxxx.x nouns.
  const reg = (v, tenths) => {
    if (v === null || v === undefined) return "      ";
    const n = tenths ? v * 10 : v;
    return (n < 0 ? "-" : "+") + pad(n, 5);
  };
  const two = (v) => (v === null || v === undefined ? "  " : pad(v, 2));
  const num = (v, digits = 0) =>
    v === null ? "--" : Number(v).toLocaleString("en-US", { maximumFractionDigits: digits });

  const PHASES = { 63: "BRAKING", 64: "APPROACH", 66: "LANDING" };
  const DSKY_LAMPS = ["UPLINK ACTY", "TEMP", "NO ATT", "GIMBAL LOCK", "STBY", "PROG",
    "KEY REL", "RESTART", "OPR ERR", "TRACKER", "ALT", "VEL"];
  const lampBox = $("dsky-lamps");
  const lampEls = {};
  for (const name of DSKY_LAMPS) {
    const el = document.createElement("span");
    el.className = "lamp";
    el.textContent = name;
    lampBox.append(el);
    lampEls[name.split(" ")[0]] = el;
  }

  const set = (id, text) => {
    const el = $(id);
    if (el.textContent !== text) el.textContent = text;
  };
  const lamp = (el, on) => el.classList.toggle("on", Boolean(on));

  const log = $("log");
  let shown = -1;
  const addLine = (e) => {
    if (!e.text) return;
    const li = document.createElement("li");
    const cells = [
      ["t", e.get],
      ["who " + (e.who === "—" ? "sys" : e.who), e.who === "—" ? "Journal" : e.who],
      ["q", e.text],
      ["src", e.src],
    ];
    for (const [cls, text] of cells) {
      const span = document.createElement("span");
      span.className = cls;
      span.textContent = text;
      li.append(span);
    }
    log.append(li);
  };
  const renderLog = (count) => {
    if (count === shown) return;
    if (count < shown || count - shown > 8) {
      log.replaceChildren();
      for (const e of events.slice(Math.max(0, count - 40), count)) addLine(e);
    } else {
      for (const e of events.slice(shown, count)) addLine(e);
    }
    shown = count;
    log.scrollTop = log.scrollHeight;
  };

  let activity = false;
  let lastFlicker = 0;
  const render = (t, now) => {
    const s = stateAt(t);
    set("get", "GET " + getText(t));
    set("prog-pill", s.prog ? "P" + s.prog : "P--");
    set("phase", t >= STOP ? "ON THE MOON" : t < events[3].t ? "IGNITION" : PHASES[s.prog]);

    // Altitude tape: logarithmic, so the last hundred feet stay visible.
    const alt = s.alt ?? 0;
    const frac = Math.min(1, Math.log10(1 + alt) / Math.log10(1 + 50000));
    $("alt-fill").style.transform = `scaleY(${frac})`;
    $("alt-lm").style.bottom = `${frac * 100}%`;

    set("v-alt", s.alt === null ? "--" : num(s.alt));
    set("v-hdot", s.hdot === null ? "--" : num(s.hdot, 1));
    set("v-fwd", s.fwd === null ? "--" : num(s.fwd, 1));
    set("v-fuel", s.fuel === null ? "--" : String(s.fuel));
    set("v-throttle", s.throttle);
    set("v-lpd", s.prog === 64 && s.lpd !== null ? String(s.lpd) : "--");
    let bingo = "--";
    if (s.bingo) {
      const left = s.bingo.left - (Math.min(t, STOP) - s.bingo.from);
      bingo = String(Math.max(0, Math.ceil(left)));
    }
    set("v-bingo", bingo);
    for (const id of ["v-alt", "v-hdot", "v-fwd", "v-fuel", "v-lpd", "v-bingo"]) {
      $(id).classList.toggle("dim", $(id).textContent === "--");
    }

    lamp($("c-qty"), s.quantity);
    lamp($("c-contact"), s.contact);
    lamp($("c-alarm"), s.alarm);
    set("c-alarm", s.alarm ? "ALARM " + s.alarm : "ALARM");
    for (const [name, el] of Object.entries(lampEls)) lamp(el, s.lamps[name]);

    // DSKY: program, verb, noun and the three registers of the noun on display.
    set("d-prog", two(s.prog));
    set("d-verb", two(s.verb));
    set("d-noun", two(s.noun));
    let r = ["      ", "      ", "      "];
    if (s.noun === 9) r = [s.alarm ? " " + s.alarm.padStart(5, "0") : "      ", "      ", "      "];
    else if (s.noun === 68) r = ["      ", "      ", reg(s.dh)];
    else if (s.noun === 64) r = ["+--" + " " + two(s.lpd), reg(s.hdot, true), reg(s.alt)];
    else if (s.noun === 60) r = [reg(s.fwd, true), reg(s.hdot, true), reg(s.alt)];
    set("d-r1", r[0]);
    set("d-r2", r[1]);
    set("d-r3", r[2]);
    if (playing && !reduceMotion.matches && t < STOP && now - lastFlicker > 180) {
      activity = Math.random() < 0.45;
      lastFlicker = now;
    } else if (!playing || t >= STOP) {
      activity = false;
    }
    $("d-acty").classList.toggle("off", !activity);

    renderLog(s.count);
    seek.value = String(Math.round(t - T0));
    seek.setAttribute("aria-valuetext", "GET " + getText(t));
  };

  // ---------- Clock and controls ----------

  const playBtn = $("play");
  const seek = $("seek");
  seek.max = String(TEND - T0);
  let t = T0;
  let speed = 4;
  let playing = false;
  let last = null;

  const label = () => {
    playBtn.textContent = playing ? "Pause" : t >= TEND ? "Replay" : "Play";
  };
  const frame = (now) => {
    if (!playing) return;
    if (last !== null) {
      // Clamp the step: a tab coming back from the background resumes where it was.
      t = Math.min(TEND, t + (Math.min(now - last, 250) / 1000) * speed);
    }
    last = now;
    if (t >= TEND) playing = false;
    render(t, now);
    label();
    if (playing) requestAnimationFrame(frame);
  };
  const play = () => {
    if (t >= TEND) t = T0;
    playing = true;
    last = null;
    label();
    requestAnimationFrame(frame);
  };
  const pause = () => {
    playing = false;
    label();
    render(t, performance.now());
  };

  playBtn.addEventListener("click", () => (playing ? pause() : play()));
  $("restart").addEventListener("click", () => {
    t = T0;
    render(t, performance.now());
    play();
  });
  for (const radio of document.querySelectorAll('input[name="speed"]')) {
    radio.addEventListener("change", () => {
      speed = Number(radio.value);
    });
    if (radio.checked) speed = Number(radio.value);
  }
  seek.addEventListener("input", () => {
    t = T0 + Number(seek.value);
    render(t, performance.now());
    label();
  });
  $("term").addEventListener("keydown", (ev) => {
    if (ev.key === " " && ev.target === ev.currentTarget) {
      ev.preventDefault();
      playing ? pause() : play();
    }
  });

  // Show the live terminal instead of the still picture.
  $("term").hidden = false;
  $("replay-controls").hidden = false;
  $("fallback").hidden = true;
  // ?t=102:42:19 opens the replay, paused, at that GET (to point at a moment).
  const start = new URLSearchParams(location.search).get("t");
  const startT = start && /^\d{3}:\d{2}:\d{2}$/.test(start) ? seconds(start) : null;
  if (startT !== null && startT >= T0 && startT <= TEND) t = startT;
  render(t, performance.now());
  label();
  if (!reduceMotion.matches && startT === null) play();
})();
