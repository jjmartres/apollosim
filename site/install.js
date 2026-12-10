// Install section: offer the archive that matches the visitor's system.
// Architecture is known on Chromium browsers (User-Agent Client Hints); elsewhere the most
// common one is assumed and the other stays one click away under "Other platforms".
"use strict";

(async () => {
  const TARGETS = {
    "x86_64-unknown-linux-gnu": { name: "Linux (x86_64)", os: "linux" },
    "aarch64-unknown-linux-gnu": { name: "Linux (ARM64)", os: "linux" },
    "aarch64-apple-darwin": { name: "macOS (Apple Silicon)", os: "macos" },
    "x86_64-apple-darwin": { name: "macOS (Intel)", os: "macos" },
    "x86_64-pc-windows-msvc": { name: "Windows", os: "windows" },
  };
  const ua = navigator.userAgent;
  const hints = navigator.userAgentData;
  const platform = (hints && hints.platform) || navigator.platform || "";

  let os = null;
  if (/iPhone|iPad|Android/i.test(ua)) os = null; // no terminal app to run it
  else if (/Win/i.test(platform) || /Windows/i.test(ua)) os = "windows";
  else if (/Mac/i.test(platform) || /Mac OS X/i.test(ua)) os = "macos";
  else if (/Linux|X11/i.test(platform + ua)) os = "linux";

  let arm = /aarch64|arm64/i.test(platform + ua) ? true : null;
  if (hints && hints.getHighEntropyValues) {
    try {
      const v = await hints.getHighEntropyValues(["architecture"]);
      if (v.architecture) arm = v.architecture === "arm";
    } catch {
      // Not available: keep the guess.
    }
  }

  const main = document.getElementById("dl-main");
  const label = document.getElementById("dl-label");
  if (!os) {
    main.textContent = "All downloads";
    label.textContent = "apollosim runs in a desktop terminal: Linux, macOS or Windows";
    return;
  }
  // Macs default to Apple Silicon, PCs to x86_64, when the browser does not say.
  const target = {
    macos: arm === false ? "x86_64-apple-darwin" : "aarch64-apple-darwin",
    linux: arm ? "aarch64-unknown-linux-gnu" : "x86_64-unknown-linux-gnu",
    windows: "x86_64-pc-windows-msvc",
  }[os];

  const link = document.querySelector(`.dl-other a[data-target="${target}"]`);
  main.href = link.href;
  main.textContent = `Download for ${TARGETS[target].name}`;
  label.textContent = "Detected from your browser";
  const sum = document.getElementById("dl-sum");
  sum.href = link.href.replace(/\.(tar\.gz|zip)$/, ".sha256");
  link.hidden = true;

  const extract = document.getElementById("step-extract");
  const run = document.getElementById("step-run");
  if (os === "windows") {
    extract.innerHTML = "<strong>Extract</strong> it: right-click the zip, <em>Extract All</em>.";
    run.innerHTML = "<strong>Run</strong> <code>.\\apollosim.exe</code> in Windows Terminal.";
  } else if (os === "macos") {
    extract.innerHTML = "<strong>Extract</strong> it: double-click the archive in Finder.";
    run.innerHTML = "<strong>Run</strong> <code>./apollosim</code> in a true-color terminal with a " +
      '<a href="https://www.nerdfonts.com">Nerd Font</a> (iTerm2, kitty, WezTerm, Ghostty — not Terminal.app).';
  } else {
    extract.innerHTML = "<strong>Extract</strong> it: <code>tar -xzf apollosim-*.tar.gz</code>";
    run.innerHTML = "<strong>Run</strong> <code>./apollosim</code> in a true-color terminal with a " +
      '<a href="https://www.nerdfonts.com">Nerd Font</a> (kitty, WezTerm, Ghostty, GNOME Terminal, Konsole).';
  }
})();
