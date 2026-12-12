import "./styles.css";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { open } from "@tauri-apps/plugin-dialog";

const isTauri = "__TAURI_INTERNALS__" in window;
const FORMATS = ["jpeg", "webp", "png"];
const SCREEN_KEY = "dropstation.screen";

const state = {
  inputs: [],
  format: "jpeg",
  quality: 95,
  outputRoot: "",
  batchDir: "",
  running: false,
  selected: 0,
  screen: 0,
  screens: 1,
  lastReport: null,
};

const el = {
  minBtn: document.getElementById("minBtn"),
  closeBtn: document.getElementById("closeBtn"),
  menu: document.getElementById("menu"),
  menuItems: [...document.querySelectorAll("#menu .item")],
  formatGroup: document.getElementById("formatGroup"),
  qualityItem: document.getElementById("qualityItem"),
  qualityRange: document.getElementById("qualityRange"),
  qualityValue: document.getElementById("qualityValue"),
  qualityLossless: document.getElementById("qualityLossless"),
  outputPath: document.getElementById("outputPath"),
  screenValue: document.getElementById("screenValue"),
  convertValue: document.getElementById("convertValue"),
  statusText: document.getElementById("statusText"),
  progressWrap: document.getElementById("progressWrap"),
  progressFill: document.getElementById("progressFill"),
  progressLabel: document.getElementById("progressLabel"),
  summary: document.getElementById("summary"),
  list: document.getElementById("list"),
  logFoot: document.getElementById("logFoot"),
  batchPath: document.getElementById("batchPath"),
  openBatch: document.getElementById("openBatch"),
  dropOverlay: document.getElementById("dropOverlay"),
  toast: document.getElementById("toast"),
};

/* ---------- helpers ---------- */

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

function addLogLine(text, extraClass = "") {
  const line = document.createElement("div");
  line.className = "line" + (extraClass ? ` ${extraClass}` : "");
  line.textContent = text;
  el.list.append(line);
  el.list.scrollTop = el.list.scrollHeight;
}

/* ---------- menu selection + keyboard ---------- */

function selectMenu(index) {
  const count = el.menuItems.length;
  state.selected = ((index % count) + count) % count;
  el.menuItems.forEach((item, i) => item.classList.toggle("sel", i === state.selected));
}

function setFormat(format) {
  state.format = FORMATS.includes(format) ? format : "jpeg";
  for (const opt of el.formatGroup.querySelectorAll(".opt")) {
    opt.classList.toggle("active", opt.dataset.format === state.format);
  }
  renderQuality();
}

function cycleFormat(direction) {
  const current = FORMATS.indexOf(state.format);
  setFormat(FORMATS[(current + direction + FORMATS.length) % FORMATS.length]);
}

function setQuality(value) {
  state.quality = Math.max(60, Math.min(100, Math.round(value)));
  renderQuality();
}

function renderQuality() {
  const jpeg = state.format === "jpeg";
  el.qualityItem.classList.toggle("muted", !jpeg);
  el.qualityRange.classList.toggle("hidden", !jpeg);
  el.qualityValue.classList.toggle("hidden", !jpeg);
  el.qualityLossless.classList.toggle("hidden", jpeg);

  if (jpeg) {
    el.qualityRange.value = String(state.quality);
    el.qualityValue.textContent = String(state.quality);
    el.qualityRange.setAttribute("aria-valuetext", `${state.quality} of 100`);
  }
}

function activateMenu(index) {
  if (state.running) {
    toast("Conversion in progress");
    return;
  }

  const action = el.menuItems[index]?.dataset.action;
  switch (action) {
    case "files":
      pickFiles();
      break;
    case "folder":
      pickFolder();
      break;
    case "format":
      cycleFormat(1);
      break;
    case "quality":
      break;
    case "output":
      pickOutput();
      break;
    case "screen":
      cycleScreen(1);
      break;
    case "convert":
      convert();
      break;
  }
}

function adjust(direction, step) {
  const action = el.menuItems[state.selected]?.dataset.action;
  if (action === "format") cycleFormat(direction);
  else if (action === "quality") setQuality(state.quality + step * direction);
  else if (action === "screen") cycleScreen(direction);
}

function handleShortcut(event) {
  const key = event.key.toLowerCase();
  if (key === "f") {
    event.preventDefault();
    pickFiles();
  } else if (key === "d") {
    event.preventDefault();
    pickFolder();
  } else if (key === "c") {
    event.preventDefault();
    convert();
  } else if (key === "o") {
    event.preventDefault();
    pickOutput();
  } else if (key === "m") {
    event.preventDefault();
    cycleScreen(1);
  } else if (key === "1") {
    event.preventDefault();
    setFormat("jpeg");
  } else if (key === "2") {
    event.preventDefault();
    setFormat("webp");
  } else if (key === "3") {
    event.preventDefault();
    setFormat("png");
  } else if (event.key === "[") {
    event.preventDefault();
    setQuality(state.quality - 5);
  } else if (event.key === "]") {
    event.preventDefault();
    setQuality(state.quality + 5);
  }
}

window.addEventListener("keydown", (event) => {
  if (event.ctrlKey || event.metaKey || event.altKey) {
    if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "o") {
      event.preventDefault();
      pickFiles();
    }
    return;
  }

  // The range input keeps its native arrow handling; state follows its `input` event.
  if (event.target === el.qualityRange && event.key.startsWith("Arrow")) return;

  const onButton = event.target instanceof HTMLElement && event.target.closest("button");
  const isActivation = event.key === "Enter" || event.key === " ";
  if (onButton && isActivation) return; // let the focused button click normally

  switch (event.key) {
    case "ArrowUp":
      event.preventDefault();
      selectMenu(state.selected - 1);
      break;
    case "ArrowDown":
      event.preventDefault();
      selectMenu(state.selected + 1);
      break;
    case "Home":
      event.preventDefault();
      selectMenu(0);
      break;
    case "End":
      event.preventDefault();
      selectMenu(el.menuItems.length - 1);
      break;
    case "ArrowLeft":
      event.preventDefault();
      adjust(-1, event.shiftKey ? 5 : 1);
      break;
    case "ArrowRight":
      event.preventDefault();
      adjust(1, event.shiftKey ? 5 : 1);
      break;
    case "Enter":
    case " ":
      event.preventDefault();
      activateMenu(state.selected);
      break;
    case "Escape":
      event.preventDefault();
      clearAll();
      break;
    default:
      handleShortcut(event);
  }
});

/* ---------- inputs + log ---------- */

function resetResults() {
  state.lastReport = null;
  state.batchDir = "";
  el.summary.textContent = "No results";
  el.logFoot.classList.add("hidden");
  el.progressWrap.classList.add("hidden");
  el.progressFill.style.width = "0";
  el.progressLabel.textContent = "0/0";
  el.list.innerHTML = "";
}

function renderInputPreview() {
  if (state.lastReport) return;

  el.list.innerHTML = "";
  if (!state.inputs.length) {
    addLogLine("Drop HEIC files or press F.", "dim");
    return;
  }

  addLogLine(`${state.inputs.length} ${itemWord(state.inputs.length)} selected`);
  const names = state.inputs.map(baseName);
  const shown = names.slice(0, 4).join("  ·  ");
  const more = names.length > 4 ? `  +${names.length - 4} more` : "";
  addLogLine(shown + more, "dim wrap");
}

function updateInputUi() {
  const count = state.inputs.length;
  el.convertValue.textContent = `${count} ${itemWord(count)}`;
  if (!state.running) setStatus(count ? `${count} ${itemWord(count)} ready` : "Ready");
  renderInputPreview();
}

function addInputs(paths) {
  const clean = (paths || []).filter((path) => typeof path === "string" && path.trim().length > 0);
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

async function pickFiles() {
  if (state.running) {
    toast("Conversion in progress");
    return;
  }
  if (!isTauri) {
    toast("Run inside the desktop app", true);
    return;
  }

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
  if (state.running) {
    toast("Conversion in progress");
    return;
  }
  if (!isTauri) {
    toast("Run inside the desktop app", true);
    return;
  }

  const folder = await open({ directory: true, multiple: false, title: "Choose a folder of HEIC photos" });
  if (typeof folder === "string") addInputs([folder]);
}

async function pickOutput() {
  if (state.running) {
    toast("Conversion in progress");
    return;
  }
  if (!isTauri) {
    toast("Run inside the desktop app", true);
    return;
  }

  const folder = await open({ directory: true, multiple: false, title: "Choose output folder" });
  if (typeof folder === "string") {
    state.outputRoot = folder;
    renderOutput();
  }
}

function renderOutput() {
  el.outputPath.textContent = state.outputRoot
    ? displayPath(state.outputRoot)
    : "Desktop\\HEIC Converted";
  el.outputPath.title = state.outputRoot || "";
}

/**
 * Keep the last two segments so a long home path still fits the row.
 * "C:\\Users\\you\\Desktop\\HEIC Converted" -> "Desktop\\HEIC Converted".
 */
function displayPath(path) {
  const parts = String(path).split(/[\\/]/).filter(Boolean);
  if (parts.length <= 2) return path;
  const separator = String(path).includes("\\") ? "\\" : "/";
  return `…${separator}${parts.slice(-2).join(separator)}`;
}

/* ---------- screens ---------- */

function readSavedScreen() {
  try {
    const value = Number(localStorage.getItem(SCREEN_KEY));
    return Number.isInteger(value) && value >= 0 ? value : 0;
  } catch {
    return 0;
  }
}

function saveScreen() {
  try {
    localStorage.setItem(SCREEN_KEY, String(state.screen));
  } catch {
    // A blocked storage area only costs the remembered choice.
  }
}

function renderScreen() {
  el.screenValue.textContent = `Display ${state.screen + 1}`;
  el.screenValue.title =
    state.screens > 1 ? `${state.screens} displays connected` : "Primary display";
}

async function placeWindow() {
  try {
    const count = await invoke("place_window", {
      monitor: state.screen,
      corner: "bottom-right",
    });
    state.screens = Number(count) || 1;

    if (state.screen >= state.screens) {
      state.screen = 0;
      await invoke("place_window", { monitor: 0, corner: "bottom-right" });
    }
  } catch (error) {
    console.error("could not place the window:", error);
  }
  renderScreen();
}

async function cycleScreen(direction) {
  if (!isTauri) {
    toast("Run inside the desktop app", true);
    return;
  }
  if (state.screens <= 1) {
    toast("Only one display connected");
    return;
  }

  state.screen = (state.screen + direction + state.screens) % state.screens;
  saveScreen();
  await placeWindow();
  toast(`Display ${state.screen + 1}`);
}

/* ---------- conversion ---------- */

function renderProgress(done, total) {
  const percent = total ? Math.min(100, Math.round((done / total) * 100)) : 0;
  el.progressFill.style.width = `${percent}%`;
  el.progressLabel.textContent = `${done}/${total}`;
}

function addLiveRow(progress) {
  const status = progress.status === "ok" ? "ok" : progress.status === "skipped" ? "skipped" : "error";
  const row = document.createElement("div");
  row.className = `row ${status}`;

  const tag = document.createElement("span");
  tag.className = "tag";
  tag.textContent = status === "ok" ? "OK" : status === "skipped" ? "SKIP" : "ERR";

  const name = document.createElement("span");
  name.className = "name";
  name.textContent = progress.name || baseName(progress.source || "");

  if (status === "error") {
    const message = document.createElement("span");
    message.className = "msg";
    message.textContent = "failed";
    row.append(tag, name, message);
  } else {
    const size = document.createElement("span");
    size.className = "size";
    size.textContent = "—";
    row.append(tag, name, size);
  }

  el.list.append(row);
  el.list.scrollTop = el.list.scrollHeight;
}

function onProgress(event) {
  const progress = event.payload || {};
  renderProgress(Number(progress.done) || 0, Number(progress.total) || 0);
  addLiveRow(progress);
}

async function convert() {
  if (state.running) return;

  if (!state.inputs.length) {
    toast("Add files or a folder first", true);
    setStatus("No input");
    return;
  }

  if (!isTauri) {
    toast("Run inside the desktop app", true);
    return;
  }

  state.running = true;
  resetResults();
  el.summary.textContent = "0 ok · 0 skip · 0 fail";
  el.progressWrap.classList.remove("hidden");
  renderProgress(0, 0);
  setStatus("Converting");
  el.convertValue.textContent = "Working";

  try {
    const report = await invoke("convert", {
      request: {
        inputs: state.inputs,
        outRoot: state.outputRoot || null,
        format: state.format,
        quality: state.quality,
        overwrite: false,
      },
    });
    renderReport(report);
  } catch (error) {
    setStatus("Error");
    el.summary.textContent = "Failed";
    el.list.innerHTML = "";
    const line = document.createElement("div");
    line.className = "line error";
    line.textContent = String(error);
    el.list.append(line);
    toast(String(error), true);
  } finally {
    state.running = false;
    el.convertValue.textContent = `${state.inputs.length} ${itemWord(state.inputs.length)}`;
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
    el.progressWrap.classList.add("hidden");
    addLogLine("No HEIC or HEIF files found.", "dim");
    setStatus("No files");
    return;
  }

  for (const file of report.files) el.list.append(renderRow(file));
  el.list.scrollTop = 0;

  if (state.batchDir) {
    el.batchPath.textContent = state.batchDir;
    el.batchPath.title = state.batchDir;
    el.logFoot.classList.remove("hidden");
  }

  renderProgress(report.files.length, report.files.length);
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

function renderRow(file) {
  const row = document.createElement("div");
  row.className = `row ${file.status}`;
  row.tabIndex = 0;

  const tag = document.createElement("span");
  tag.className = "tag";
  tag.textContent = file.status === "ok" ? "OK" : file.status === "skipped" ? "SKIP" : "ERR";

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
  row.addEventListener("click", (event) => {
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

/* ---------- wiring ---------- */

el.menu.addEventListener("mouseover", (event) => {
  const row = event.target.closest(".item");
  if (row) selectMenu(el.menuItems.indexOf(row));
});

el.menu.addEventListener("click", (event) => {
  const row = event.target.closest(".item");
  if (!row) return;

  const index = el.menuItems.indexOf(row);
  selectMenu(index);

  if (state.running) {
    toast("Conversion in progress");
    return;
  }

  if (event.target.closest(".opt")) {
    setFormat(event.target.closest(".opt").dataset.format);
    return;
  }

  if (event.target.closest(".range")) return;

  activateMenu(index);
});

el.qualityRange.addEventListener("input", () => setQuality(Number(el.qualityRange.value)));

el.openBatch.addEventListener("click", openBatch);

if (isTauri) {
  const appWindow = getCurrentWindow();
  el.minBtn.addEventListener("click", () => appWindow.minimize().catch(() => {}));
  el.closeBtn.addEventListener("click", () => appWindow.close().catch(() => {}));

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
} else {
  document.addEventListener("dragover", (event) => event.preventDefault());
  document.addEventListener("drop", (event) => event.preventDefault());
}

async function boot() {
  selectMenu(0);
  setFormat("jpeg");
  setQuality(95);
  renderOutput();
  updateInputUi();

  state.screen = readSavedScreen();
  renderScreen();

  if (isTauri) {
    await placeWindow();
    try {
      await listen("convert-progress", onProgress);
    } catch (error) {
      console.error("progress listener failed:", error);
    }
    try {
      state.outputRoot = (await invoke("default_output_root")) || "";
    } catch (error) {
      console.error("could not resolve output folder:", error);
    }
    renderOutput();
  }
}

boot();
