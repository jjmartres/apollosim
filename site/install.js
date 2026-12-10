// Download button: the archive of the latest release for the visitor's system, with a
// selector for another platform. The architecture is known on Chromium browsers (User-Agent
// Client Hints); elsewhere Macs default to Apple Silicon and PCs to x86_64.
"use strict";

(async () => {
  const box = document.getElementById("download");
  const main = document.getElementById("dl-main");
  const sum = document.getElementById("dl-sum");
  const label = document.getElementById("dl-label");
  const select = document.getElementById("dl-select");
  const version = box.dataset.version;
  const base = `https://github.com/jjmartres/apollosim/releases/download/${version}/apollosim-${version}-`;

  const show = (target, detected) => {
    const ext = target.includes("windows") ? "zip" : "tar.gz";
    main.href = `${base}${target}.${ext}`;
    sum.href = `${base}${target}.sha256`;
    main.textContent = `Download for ${select.querySelector(`option[value="${target}"]`).textContent}`;
    label.textContent = detected ? "Detected from your browser" : "Your choice";
    select.value = target;
  };
  select.addEventListener("change", () => show(select.value, false));
  document.getElementById("dl-choose").hidden = false;

  const ua = navigator.userAgent;
  const hints = navigator.userAgentData;
  const platform = (hints && hints.platform) || navigator.platform || "";
  let os = null;
  if (/iPhone|iPad|Android/i.test(ua)) os = null; // no terminal to run it in
  else if (/Win/i.test(platform) || /Windows/i.test(ua)) os = "windows";
  else if (/Mac/i.test(platform) || /Mac OS X/i.test(ua)) os = "macos";
  else if (/Linux|X11/i.test(platform + ua)) os = "linux";

  let arm = /aarch64|arm64/i.test(platform + ua) ? true : null;
  if (os && hints && hints.getHighEntropyValues) {
    try {
      const v = await hints.getHighEntropyValues(["architecture"]);
      if (v.architecture) arm = v.architecture === "arm";
    } catch {
      // Not available: keep the guess.
    }
  }

  if (!os) {
    // Phones and unknown systems: the button keeps leading to all downloads.
    main.textContent = "All downloads";
    label.textContent = "For a desktop terminal: Linux, macOS or Windows";
    select.value = "";
    return;
  }
  show({
    macos: arm === false ? "x86_64-apple-darwin" : "aarch64-apple-darwin",
    linux: arm ? "aarch64-unknown-linux-gnu" : "x86_64-unknown-linux-gnu",
    windows: "x86_64-pc-windows-msvc",
  }[os], true);
})();
