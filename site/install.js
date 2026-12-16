// Download button: the archive of the latest release for the visitor's system. The
// architecture is known on Chromium browsers (User-Agent Client Hints); elsewhere Macs default
// to Apple Silicon and PCs to x86_64. "Other platforms" leads to the release page.
"use strict";

(async () => {
  const NAMES = {
    "x86_64-unknown-linux-gnu": "Linux (x86_64)",
    "aarch64-unknown-linux-gnu": "Linux (ARM64)",
    "aarch64-apple-darwin": "macOS (Apple Silicon)",
    "x86_64-apple-darwin": "macOS (Intel)",
    "x86_64-pc-windows-msvc": "Windows",
  };
  const main = document.getElementById("dl-main");
  const version = document.getElementById("download").dataset.version;

  const ua = navigator.userAgent;
  const hints = navigator.userAgentData;
  const platform = (hints && hints.platform) || navigator.platform || "";
  let os = null;
  if (/iPhone|iPad|Android/i.test(ua)) os = null; // no terminal to run it in
  else if (/Win/i.test(platform) || /Windows/i.test(ua)) os = "windows";
  else if (/Mac/i.test(platform) || /Mac OS X/i.test(ua)) os = "macos";
  else if (/Linux|X11/i.test(platform + ua)) os = "linux";
  if (!os) return; // the button keeps leading to the release page

  let arm = /aarch64|arm64/i.test(platform + ua) ? true : null;
  if (hints && hints.getHighEntropyValues) {
    try {
      const v = await hints.getHighEntropyValues(["architecture"]);
      if (v.architecture) arm = v.architecture === "arm";
    } catch {
      // Not available: keep the guess.
    }
  }
  const target = {
    macos: arm === false ? "x86_64-apple-darwin" : "aarch64-apple-darwin",
    linux: arm ? "aarch64-unknown-linux-gnu" : "x86_64-unknown-linux-gnu",
    windows: "x86_64-pc-windows-msvc",
  }[os];
  const ext = os === "windows" ? "zip" : "tar.gz";
  main.href = `https://github.com/jjmartres/apollosim/releases/download/${version}/apollosim-${version}-${target}.${ext}`;
  main.textContent = `Download for ${NAMES[target]}`;
})();
