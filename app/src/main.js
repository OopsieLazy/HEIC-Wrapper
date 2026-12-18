import "./styles.css";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { open } from "@tauri-apps/plugin-dialog";

// The same page runs in a plain browser during `npm run dev`; Tauri injects
// this object only inside the desktop webview.
const isTauri = "__TAURI_INTERNALS__" in window;

const FORMATS = ["jpeg", "webp", "png"];
const CORNERS = ["bottom-right", "bottom-left", "top-right", "top-left"];

// localStorage keys. One prefix keeps the app's data easy to find and clear.
const KEYS = {
  format: "dropstation.format",
  quality: "dropstation.quality",
  screen: "dropstation.screen",
  corner: "dropstation.corner",
  saveRoot: "dropstation.saveRoot",
  overwrite: "dropstation.overwrite",
  openOnDone: "dropstation.openOnDone",
  phoneAuto: "dropstation.phoneAuto",
};

// Everything the page remembers between clicks. Rust gets a copy of this
// through `show_menu`; Rust does not store settings itself.
const state = {
  inputs: [],
  format: "jpeg",
  quality: 95,
  outputRoot: "",
  batchDir: "",
  running: false,
  screen: 0,
  screens: 1,
  corner: "bottom-right",
  overwrite: false,
  openOnDone: false,
  phoneAuto: true,
  phoneOn: false,
  phoneInfo: null,
  lastReport: null,
  menuOpen: false,
  pendingPhone: false,
};

const phone = { timer: 0 };

const el = {
  titlebar: document.getElementById("titlebar"),
  menuBtn: document.getElementById("menuBtn"),
  minBtn: document.getElementById("minBtn"),
  closeBtn: document.getElementById("closeBtn"),
  prompt: document.getElementById("prompt"),
  results: document.getElementById("results"),
  statusText: document.getElementById("statusText"),
  summary: document.getElementById("summary"),
  list: document.getElementById("list"),
  resultFoot: document.getElementById("resultFoot"),
  batchPath: document.getElementById("batchPath"),
  openBatch: document.getElementById("openBatch"),
  metaBtn: document.getElementById("metaBtn"),
  phoneBtn: document.getElementById("phoneBtn"),
  convertBtn: document.getElementById("convertBtn"),
  dropOverlay: document.getElementById("dropOverlay"),
  phoneSheet: document.getElementById("phoneSheet"),
  sheetClose: document.getElementById("sheetClose"),
  qrBox: document.getElementById("qrBox"),
  phoneUrl: document.getElementById("phoneUrl"),
  phoneHint: document.getElementById("phoneHint"),
  copyUrl: document.getElementById("copyUrl"),
  stopPhone: document.getElementById("stopPhone"),
  toast: document.getElementById("toast"),
};

/* ---------- small helpers ---------- */

function baseName(path) {
  const parts = String(path).split(/[\\/]/).filter(Boolean);
  return parts.length ? parts[parts.length - 1] : String(path);
}

function mb(bytes) {
  if (!bytes) return "0";
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${Math.round(bytes / 1024)} K`;
  return `${(bytes / (1024 * 1024)).toFixed(1)} M`;
}

function seconds(ms) {
  return ms < 1000 ? `${Math.round(ms)} ms` : `${(ms / 1000).toFixed(1)} s`;
}

function itemWord(count) {
  return count === 1 ? "item" : "items";
}

/** "C:\\Users\\you\\Desktop\\HEIC Converted" -> "…\\HEIC Converted". */
function displayPath(path) {
  const parts = String(path).split(/[\\/]/).filter(Boolean);
  if (parts.length <= 2) return path;
  const separator = String(path).includes("\\") ? "\\" : "/";
  return `…${separator}${parts.slice(-2).join(separator)}`;
}

function cornerLabel(corner) {
  return corner
    .split("-")
    .map((word) => word[0].toUpperCase() + word.slice(1))
    .join(" ");
}

let toastTimer = 0;
function toast(message, isError = false) {
  el.toast.textContent = message;
  el.toast.classList.toggle("error", isError);
  el.toast.classList.add("show");
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => el.toast.classList.remove("show"), 2400);
}

function setStatus(text) {
  el.statusText.textContent = text;
}

function addLine(text, extraClass = "") {
  const line = document.createElement("div");
  line.className = "line" + (extraClass ? ` ${extraClass}` : "");
  line.textContent = text;
  el.list.append(line);
  el.list.scrollTop = el.list.scrollHeight;
}

/* ---------- persisted settings ---------- */

function load(key, fallback) {
  try {
    const value = localStorage.getItem(key);
    return value === null ? fallback : value;
  } catch {
    return fallback;
  }
}

function save(key, value) {
  try {
    localStorage.setItem(key, String(value));
  } catch {
    // A blocked storage area only costs the remembered choice.
  }
}

function loadBool(key, fallback) {
  return load(key, fallback ? "1" : "0") === "1";
}

function loadSettings() {
  const format = load(KEYS.format, "jpeg");
  state.format = FORMATS.includes(format) ? format : "jpeg";

  const quality = Number(load(KEYS.quality, "95"));
  state.quality = Number.isFinite(quality)
    ? Math.max(60, Math.min(100, Math.round(quality)))
    : 95;

  const screen = Number(load(KEYS.screen, "0"));
  state.screen = Number.isInteger(screen) && screen >= 0 ? screen : 0;

  const corner = load(KEYS.corner, "bottom-right");
  state.corner = CORNERS.includes(corner) ? corner : "bottom-right";

  state.outputRoot = load(KEYS.saveRoot, "");
  state.overwrite = loadBool(KEYS.overwrite, false);
  state.openOnDone = loadBool(KEYS.openOnDone, false);
  state.phoneAuto = loadBool(KEYS.phoneAuto, true);
}

/* ---------- the page's own labels ---------- */

function renderMeta() {
  const format = state.format === "jpeg" ? "JPEG" : state.format.toUpperCase();
  const quality = state.format === "jpeg" ? String(state.quality) : "lossless";
  const count = state.inputs.length;
  el.metaBtn.textContent = `${format} · ${quality} · ${count}`;
  el.metaBtn.title = `${format}, ${quality}, ${count} ${itemWord(count)}`;
}

function renderMode() {
  const showPrompt = !state.inputs.length && !state.lastReport;
  el.prompt.classList.toggle("hidden", !showPrompt);
  el.results.classList.toggle("hidden", showPrompt);
}

function updateInputUi() {
  el.convertBtn.disabled = state.inputs.length === 0 || state.running;
  renderMeta();
  renderMode();
}

function setFormat(format) {
  state.format = FORMATS.includes(format) ? format : "jpeg";
  save(KEYS.format, state.format);
  renderMeta();
}

function setQuality(value) {
  const number = Number(value);
  state.quality = Number.isFinite(number)
    ? Math.max(60, Math.min(100, Math.round(number)))
    : 95;
  save(KEYS.quality, state.quality);
  renderMeta();
}

/* ---------- native menu ---------- */

function menuState() {
  return {
    format: state.format,
    quality: state.quality,
    display: state.screen,
    displays: state.screens,
    corner: state.corner,
    saveDefault: !state.outputRoot,
    saveLabel: state.outputRoot ? displayPath(state.outputRoot) : null,
    overwrite: state.overwrite,
    openWhenDone: state.openOnDone,
    phoneAuto: state.phoneAuto,
    phoneOn: state.phoneOn,
    canConvert: state.inputs.length > 0 && !state.running,
    hasInputs: state.inputs.length > 0,
  };
}

async function openMenu() {
  if (!isTauri || state.menuOpen) return;
  state.menuOpen = true;
  try {
    await invoke("show_menu", { state: menuState() });
  } catch (error) {
    toast(String(error), true);
  } finally {
    state.menuOpen = false;
  }
}

function handleMenu(id) {
  if (typeof id !== "string") return;

  if (id === "phone") return void togglePhone();
  if (id === "files") return void pickFiles();
  if (id === "folder") return void pickFolder();
  if (id === "convert") return void convert();
  if (id === "clear") return clearAll();

  if (id.startsWith("format:")) return setFormat(id.slice(7));
  if (id.startsWith("quality:")) return setQuality(id.slice(8));
  if (id.startsWith("display:")) return void chooseDisplay(Number(id.slice(8)));
  if (id.startsWith("corner:")) return void chooseCorner(id.slice(7));

  if (id === "save:default") {
    state.outputRoot = "";
    save(KEYS.saveRoot, "");
    toast("Saving to Desktop");
    return;
  }
  if (id === "save:choose") return void pickOutput();
  if (id === "save:custom") return;

  if (id === "settings:overwrite") {
    state.overwrite = !state.overwrite;
    save(KEYS.overwrite, state.overwrite ? "1" : "0");
    toast(`Overwrite ${state.overwrite ? "on" : "off"}`);
    return;
  }
  if (id === "settings:open") {
    state.openOnDone = !state.openOnDone;
    save(KEYS.openOnDone, state.openOnDone ? "1" : "0");
    toast(`Open when done ${state.openOnDone ? "on" : "off"}`);
    return;
  }
  if (id === "settings:phone-auto") {
    state.phoneAuto = !state.phoneAuto;
    save(KEYS.phoneAuto, state.phoneAuto ? "1" : "0");
    toast(`Phone auto-convert ${state.phoneAuto ? "on" : "off"}`);
  }
}

/* ---------- inputs and list ---------- */

function resetResults() {
  state.lastReport = null;
  state.batchDir = "";
  el.summary.textContent = "No results";
  el.resultFoot.classList.add("hidden");
  el.list.innerHTML = "";
}

function renderInputPreview() {
  if (state.lastReport) return;
  el.list.innerHTML = "";
  if (!state.inputs.length) return;

  addLine(`${state.inputs.length} ${itemWord(state.inputs.length)} ready`, "dim");
  const names = state.inputs.map(baseName);
  const shown = names.slice(0, 6).join("  ·  ");
  const more = names.length > 6 ? `  +${names.length - 6} more` : "";
  addLine(shown + more, "dim wrap");
}

function addInputs(paths) {
  const clean = (paths || []).filter(
    (path) => typeof path === "string" && path.trim().length > 0,
  );
  if (!clean.length) return;

  const seen = new Set(state.inputs);
  for (const path of clean) {
    if (!seen.has(path)) {
      seen.add(path);
      state.inputs.push(path);
    }
  }

  resetResults();
  updateInputUi();
  renderInputPreview();
}

function clearAll() {
  if (state.running) {
    toast("Conversion in progress");
    return;
  }

  state.inputs = [];
  resetResults();
  updateInputUi();
}

/* ---------- pickers ---------- */

function busy() {
  if (state.running) {
    toast("Conversion in progress");
    return true;
  }
  return false;
}

function desktopOnly() {
  if (!isTauri) {
    toast("Run inside the desktop app", true);
    return true;
  }
  return false;
}

async function pickFiles() {
  if (busy() || desktopOnly()) return;

  const picked = await open({
    multiple: true,
    directory: false,
    title: "Choose HEIC photos",
    filters: [
      { name: "HEIC photos", extensions: ["heic", "heif"] },
      { name: "All files", extensions: ["*"] },
    ],
  });

  if (Array.isArray(picked)) addInputs(picked);
  else if (typeof picked === "string") addInputs([picked]);
}

async function pickFolder() {
  if (busy() || desktopOnly()) return;

  const folder = await open({
    directory: true,
    multiple: false,
    title: "Choose a folder of HEIC photos",
  });
  if (typeof folder === "string") addInputs([folder]);
}

async function pickOutput() {
  if (busy() || desktopOnly()) return;

  const folder = await open({
    directory: true,
    multiple: false,
    title: "Choose output folder",
  });
  if (typeof folder === "string") {
    state.outputRoot = folder;
    save(KEYS.saveRoot, folder);
    toast(`Saving to ${displayPath(folder)}`);
  }
}

/* ---------- placement ---------- */

async function placeWindow() {
  if (!isTauri) return;
  try {
    const count =
      Number(
        await invoke("place_window", {
          monitor: state.screen,
          corner: state.corner,
        }),
      ) || 1;
    state.screens = count;

    // A saved display can disappear when a monitor is unplugged.
    if (state.screen >= count) {
      state.screen = 0;
      save(KEYS.screen, 0);
      await invoke("place_window", { monitor: 0, corner: state.corner });
    }
  } catch (error) {
    console.error("could not place the window:", error);
  }
}

async function chooseDisplay(index) {
  if (!Number.isInteger(index) || index < 0) return;
  if (index >= state.screens) {
    toast("That display is not connected");
    return;
  }

  state.screen = index;
  save(KEYS.screen, index);
  await placeWindow();
  toast(`Display ${index + 1}`);
}

async function chooseCorner(corner) {
  if (!CORNERS.includes(corner)) return;

  state.corner = corner;
  save(KEYS.corner, corner);
  await placeWindow();
  toast(cornerLabel(corner));
}

/* ---------- conversion ---------- */

function addLiveRow(progress) {
  const status =
    progress.status === "ok" ? "ok" : progress.status === "skipped" ? "skipped" : "error";
  const row = document.createElement("div");
  row.className = `row ${status}`;

  const tag = document.createElement("span");
  tag.className = "tag";
  tag.textContent = status === "ok" ? "OK" : status === "skipped" ? "SKIP" : "ERR";

  const name = document.createElement("span");
  name.className = "name";
  name.textContent = progress.name || baseName(progress.source || "");

  const size = document.createElement("span");
  size.className = "size";
  size.textContent = "—";

  row.append(tag, name, size);
  el.list.append(row);
  el.list.scrollTop = el.list.scrollHeight;
}

function onProgress(event) {
  const progress = event.payload || {};
  const done = Number(progress.done) || 0;
  const total = Number(progress.total) || 0;
  el.summary.textContent = `${done}/${total}`;
  addLiveRow(progress);
}

async function convert() {
  if (state.running) return;
  if (!state.inputs.length) {
    toast("Add photos first", true);
    return;
  }
  if (desktopOnly()) return;

  state.running = true;
  el.convertBtn.disabled = true;
  el.convertBtn.textContent = "Working";
  el.prompt.classList.add("hidden");
  el.results.classList.remove("hidden");
  resetResults();

  const total = state.inputs.length;
  el.summary.textContent = `0/${total}`;
  setStatus("Converting");

  try {
    const report = await invoke("convert", {
      request: {
        inputs: state.inputs,
        outRoot: state.outputRoot || null,
        format: state.format,
        quality: state.quality,
        overwrite: state.overwrite,
      },
    });
    renderReport(report);

    if (state.openOnDone && report.batchDir) {
      try {
        await invoke("open_folder", { path: report.batchDir });
      } catch (error) {
        toast(String(error), true);
      }
    }
  } catch (error) {
    setStatus("Error");
    el.summary.textContent = "Failed";
    el.list.innerHTML = "";
    addLine(String(error), "error");
    toast(String(error), true);
  } finally {
    state.running = false;
    el.convertBtn.textContent = "Convert";
    updateInputUi();
    schedulePhoneConvert();
  }
}

function summaryText(report) {
  const parts = [`${report.converted} ok`, `${report.skipped} skip`, `${report.failed} fail`];
  if (report.videos) parts.push(`${report.videos} clips`);
  if (report.unreadable) parts.push(`${report.unreadable} unreadable`);
  parts.push(seconds(report.elapsedMs));
  return parts.join(" · ");
}

function renderReport(report) {
  state.lastReport = report;
  state.batchDir = report.batchDir || "";
  el.summary.textContent = summaryText(report);
  el.list.innerHTML = "";

  if (!report.files.length) {
    addLine("No HEIC or HEIF files found.", "dim");
    setStatus("No files");
    return;
  }

  for (const file of report.files) el.list.append(renderRow(file));
  el.list.scrollTop = 0;

  if (state.batchDir) {
    el.batchPath.textContent = displayPath(state.batchDir);
    el.batchPath.title = state.batchDir;
    el.resultFoot.classList.remove("hidden");
  }

  setStatus(report.failed > 0 ? "Done with errors" : "Done");
}

function actionButton(label, title, handler) {
  const button = document.createElement("button");
  button.type = "button";
  button.className = "act";
  button.textContent = label;
  button.title = title;
  button.setAttribute("aria-label", title);
  button.addEventListener("click", (event) => {
    event.stopPropagation();
    handler();
  });
  return button;
}

const DRAG_THRESHOLD = 6;

/**
 * A pointer drag past a small threshold starts the OS file drag (ADR-0009).
 * A plain click still reveals the file, so the pointer is armed on press and
 * disarmed on release unless it crosses the threshold.
 */
function wireRowDrag(row, file, onClick) {
  if (file.status === "error" || !file.target) return;

  row.classList.add("draggable");
  let press = null;
  let suppressClick = false;

  const stopListening = () => {
    window.removeEventListener("pointermove", onMove);
    window.removeEventListener("pointerup", onUp);
    window.removeEventListener("pointercancel", onUp);
    press = null;
  };

  function onMove(event) {
    if (!press || event.pointerId !== press.pointerId) return;
    const dx = event.clientX - press.x;
    const dy = event.clientY - press.y;
    if (dx * dx + dy * dy < DRAG_THRESHOLD * DRAG_THRESHOLD) return;

    stopListening();
    suppressClick = true;
    if (!isTauri) return;
    invoke("start_drag", { paths: [file.target] }).catch((error) => {
      toast(String(error), true);
    });
  }

  function onUp(event) {
    if (press && event && event.pointerId !== press.pointerId) return;
    stopListening();
  }

  row.addEventListener("pointerdown", (event) => {
    if (event.button !== 0 || event.isPrimary === false || event.target.closest("button")) return;
    suppressClick = false;
    press = { pointerId: event.pointerId, x: event.clientX, y: event.clientY };
    window.addEventListener("pointermove", onMove);
    window.addEventListener("pointerup", onUp);
    window.addEventListener("pointercancel", onUp);
  });

  row.addEventListener("click", (event) => {
    if (suppressClick) {
      suppressClick = false;
      return;
    }
    onClick(event);
  });
}

function renderRow(file) {
  const row = document.createElement("div");
  row.className = `row ${file.status}`;
  row.tabIndex = 0;

  const tag = document.createElement("span");
  tag.className = "tag";
  tag.textContent =
    file.status === "ok" ? "OK" : file.status === "skipped" ? "SKIP" : "ERR";

  const name = document.createElement("span");
  name.className = "name";
  name.textContent = baseName(file.target || file.source);
  name.title = file.target || file.source;

  if (file.status === "error") {
    const message = document.createElement("span");
    message.className = "msg";
    message.textContent = file.message || "failed";
    message.title = message.textContent;

    const acts = document.createElement("span");
    acts.className = "acts";
    acts.append(actionButton("C", "Copy source path", () => copyPath(file.source)));

    row.append(tag, name, message, acts);
    return row;
  }

  const size = document.createElement("span");
  size.className = "size";
  size.textContent = file.status === "skipped" ? "exists" : mb(file.bytesOut);
  size.title = `${mb(file.bytesIn)} in / ${mb(file.bytesOut)} out`;

  const acts = document.createElement("span");
  acts.className = "acts";
  acts.append(
    actionButton("S", "Show in folder", () => reveal(file.target)),
    actionButton("C", "Copy path", () => copyPath(file.target)),
  );

  row.append(tag, name, size, acts);
  wireRowDrag(row, file, (event) => {
    if (!event.target.closest("button")) reveal(file.target);
  });
  row.addEventListener("keydown", (event) => {
    if (event.key === "Enter") {
      event.preventDefault();
      reveal(file.target);
    }
  });
  return row;
}

async function reveal(path) {
  try {
    await invoke("reveal", { path });
  } catch (error) {
    toast(String(error), true);
  }
}

async function copyPath(path) {
  try {
    await invoke("copy_text", { text: path });
    toast("Path copied");
  } catch (error) {
    toast(String(error), true);
  }
}

async function openBatch() {
  if (!state.batchDir) return;
  try {
    await invoke("open_folder", { path: state.batchDir });
  } catch (error) {
    toast(String(error), true);
  }
}

/* ---------- phone ---------- */

function phoneHintText(info) {
  const base =
    info.address && info.address !== info.url
      ? `Same Wi-Fi. If nottco.local fails, use ${info.address}`
      : "Same Wi-Fi. Scan the QR or type the link.";
  if (!/Windows/i.test(navigator.userAgent)) return base;
  return `${base} If the phone cannot connect, allow Drop Station in Windows Firewall.`;
}

function showPhoneSheet() {
  el.phoneSheet.classList.remove("hidden");
}

function hidePhoneSheet() {
  el.phoneSheet.classList.add("hidden");
}

async function startPhone() {
  if (!isTauri) {
    toast("Run inside the desktop app", true);
    return;
  }
  if (state.phoneOn) {
    showPhoneSheet();
    return;
  }

  el.phoneUrl.textContent = "Starting…";
  el.phoneHint.textContent = "Same Wi-Fi. Scan or type the link.";
  el.qrBox.replaceChildren();
  showPhoneSheet();

  try {
    const info = await invoke("lan_start");
    state.phoneInfo = info;
    state.phoneOn = true;
    el.qrBox.innerHTML = info.qrSvg || "";
    el.phoneUrl.textContent = info.url || "";
    el.phoneHint.textContent = phoneHintText(info);
    el.phoneBtn.classList.add("on");
    toast("Phone upload ready");
  } catch (error) {
    state.phoneOn = false;
    el.phoneUrl.textContent = "Could not start";
    el.phoneHint.textContent = String(error);
    toast(String(error), true);
  }
}

async function stopPhone() {
  try {
    await invoke("lan_stop");
  } catch (error) {
    toast(String(error), true);
  }

  state.phoneOn = false;
  state.phoneInfo = null;
  el.qrBox.innerHTML = "";
  el.phoneUrl.textContent = "";
  el.phoneBtn.classList.remove("on");
  hidePhoneSheet();
  toast("Phone upload stopped");
}

async function togglePhone() {
  if (state.phoneOn) await stopPhone();
  else await startPhone();
}

function onPhoneButton() {
  if (state.phoneOn) showPhoneSheet();
  else void startPhone();
}

async function copyPhoneUrl() {
  if (!state.phoneInfo || !state.phoneInfo.url) return;
  try {
    await invoke("copy_text", { text: state.phoneInfo.url });
    toast("Link copied");
  } catch (error) {
    toast(String(error), true);
  }
}

/**
 * One upload request per photo arrives separately. Wait half a second after
 * the last one, then convert the whole set once, not once per photo.
 */
function schedulePhoneConvert() {
  if (!state.phoneAuto || !state.pendingPhone || state.running) return;
  clearTimeout(phone.timer);
  phone.timer = setTimeout(() => {
    phone.timer = 0;
    if (state.running || !state.pendingPhone) return;
    state.pendingPhone = false;
    void convert();
  }, 500);
}

function onPhoneUpload(event) {
  const paths = Array.isArray(event.payload) ? event.payload : [];
  if (!paths.length) return;

  addInputs(paths);
  toast(`${paths.length} ${itemWord(paths.length)} from phone`);

  if (state.phoneAuto) {
    state.pendingPhone = true;
    schedulePhoneConvert();
  }
}

// Rust stops the receiver after ten idle minutes and tells the page. That is
// why the button can turn itself off without the user clicking anything.
function onPhoneStopped() {
  state.phoneOn = false;
  state.phoneInfo = null;
  el.qrBox.replaceChildren();
  el.phoneUrl.textContent = "";
  el.phoneBtn.classList.remove("on");
  hidePhoneSheet();
  toast("Phone upload stopped after 10 idle minutes");
}

/* ---------- wiring ---------- */

function wireUi() {
  el.convertBtn.addEventListener("click", () => void convert());
  el.openBatch.addEventListener("click", () => void openBatch());
  el.sheetClose.addEventListener("click", hidePhoneSheet);
  el.copyUrl.addEventListener("click", () => void copyPhoneUrl());
  el.stopPhone.addEventListener("click", () => void stopPhone());
  el.phoneBtn.addEventListener("click", onPhoneButton);

  el.menuBtn.addEventListener("click", () => void openMenu());
  el.metaBtn.addEventListener("click", () => void openMenu());
  el.titlebar.addEventListener("contextmenu", (event) => {
    event.preventDefault();
    void openMenu();
  });

  window.addEventListener("keydown", (event) => {
    if (event.ctrlKey || event.metaKey || event.altKey) return;
    if (event.target instanceof HTMLInputElement) return;

    const key = event.key.toLowerCase();
    if (key === "f") {
      event.preventDefault();
      void pickFiles();
    } else if (key === "d") {
      event.preventDefault();
      void pickFolder();
    } else if (key === "c") {
      event.preventDefault();
      void convert();
    } else if (key === "p") {
      event.preventDefault();
      void togglePhone();
    } else if (key === "escape") {
      if (!el.phoneSheet.classList.contains("hidden")) hidePhoneSheet();
      else clearAll();
    }
  });
}

async function boot() {
  loadSettings();
  wireUi();
  updateInputUi();

  el.prompt.classList.remove("hidden");
  el.results.classList.add("hidden");

  if (!isTauri) {
    // Preview in a browser: buttons explain that the desktop shell is needed.
    return;
  }

  const appWindow = getCurrentWindow();
  el.minBtn.addEventListener("click", () => appWindow.minimize().catch(() => {}));
  el.closeBtn.addEventListener("click", () => appWindow.close().catch(() => {}));

  await placeWindow();

  try {
    await listen("convert-progress", onProgress);
  } catch (error) {
    console.error("progress listener failed:", error);
  }
  try {
    await listen("menu-action", (event) => handleMenu(event.payload));
  } catch (error) {
    console.error("menu listener failed:", error);
  }
  try {
    await listen("phone-upload", onPhoneUpload);
  } catch (error) {
    console.error("phone listener failed:", error);
  }
  try {
    await listen("phone-stopped", onPhoneStopped);
  } catch (error) {
    console.error("phone stop listener failed:", error);
  }

  getCurrentWebview()
    .onDragDropEvent((event) => {
      const type = event.payload?.type;
      if (type === "over") {
        el.dropOverlay.classList.remove("hidden");
      } else if (type === "drop") {
        el.dropOverlay.classList.add("hidden");
        addInputs(event.payload.paths || []);
      } else {
        el.dropOverlay.classList.add("hidden");
      }
    })
    .catch((error) => console.error("drag-drop listener failed:", error));
}

void boot();
