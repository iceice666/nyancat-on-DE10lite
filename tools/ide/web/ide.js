// SLM32 IDE: the page. It edits files, calls the assembler and the emulator
// (compiled to WebAssembly from tools/ide, tools/asm and tools/emu) and
// draws what the machine holds. All the work is done in Rust; this file only
// sends requests (see tools/ide/src/lib.rs) and draws the answers.
"use strict";

// ===== WebAssembly =====

const wasm = {
  module: null,
  inst: null,
  async init() {
    let bytes;
    if (window.IDE_WASM_BASE64) {
      bytes = Uint8Array.from(atob(window.IDE_WASM_BASE64), (c) => c.charCodeAt(0));
    } else {
      const res = await fetch("ide.wasm");
      if (!res.ok) throw new Error(`cannot fetch ide.wasm (${res.status}); build it with tools/ide/build.sh`);
      bytes = await res.arrayBuffer();
    }
    this.module = await WebAssembly.compile(bytes);
    await this.instantiate();
  },
  async instantiate() {
    // The Rust side imports nothing it needs; give a stub for anything listed.
    const imports = {};
    for (const imp of WebAssembly.Module.imports(this.module)) {
      imports[imp.module] ??= {};
      imports[imp.module][imp.name] = () => { throw new Error(`wasm import ${imp.module}.${imp.name} called`); };
    }
    this.inst = await WebAssembly.instantiate(this.module, imports);
    this.inst.exports.ide_init();
  },
  get x() { return this.inst.exports; },
  // One JSON request -> one JSON answer. Throws WasmCrash after a Rust panic.
  call(req) {
    const bytes = new TextEncoder().encode(JSON.stringify(req));
    const x = this.x;
    try {
      const ptr = x.ide_alloc(bytes.length);
      new Uint8Array(x.memory.buffer, ptr, bytes.length).set(bytes);
      x.ide_call(ptr, bytes.length);
      x.ide_free(ptr, bytes.length);
      const out = new Uint8Array(x.memory.buffer, x.ide_result_ptr(), x.ide_result_len());
      return JSON.parse(new TextDecoder().decode(out));
    } catch (e) {
      throw new WasmCrash(this.panicMessage() || String(e));
    }
  },
  frame(task, back) {
    const x = this.x;
    try {
      const ptr = x.ide_frame(task, back ? 1 : 0);
      if (!ptr) return null;
      return new Uint8ClampedArray(x.memory.buffer, ptr, 160 * 120 * 4);
    } catch (e) {
      throw new WasmCrash(this.panicMessage() || String(e));
    }
  },
  panicMessage() {
    try {
      const x = this.x;
      const len = x.ide_panic_len();
      if (!len) return "";
      return new TextDecoder().decode(new Uint8Array(x.memory.buffer, x.ide_panic_ptr(), len));
    } catch { return ""; }
  },
};

class WasmCrash extends Error {}

// ===== small helpers =====

const $ = (id) => document.getElementById(id);
const hex = (v, w = 8) => (v === null || v === undefined) ? "-".repeat(w) : (v >>> 0).toString(16).padStart(w, "0");
const hex0x = (v, w = 8) => (v === null || v === undefined) ? "-" : "0x" + hex(v, w);
const esc = (s) => String(s).replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" }[c]));
const el = (tag, cls, text) => { const e = document.createElement(tag); if (cls) e.className = cls; if (text !== undefined) e.textContent = text; return e; };
const parseNum = (s) => { s = s.trim().replace(/_/g, ""); const v = /^0x/i.test(s) ? parseInt(s, 16) : parseInt(s, 10); return Number.isNaN(v) ? null : v >>> 0; };

// ===== files =====

const STORE_KEY = "slm32-ide-files-v1";
const files = { list: [], active: 0 };

function saveFiles() {
  try { localStorage.setItem(STORE_KEY, JSON.stringify({ list: files.list, active: files.active })); } catch { /* full or blocked */ }
}

async function exampleText() {
  if (window.IDE_EXAMPLE) return window.IDE_EXAMPLE;
  try {
    const res = await fetch("examples/demo.asm");
    if (res.ok) return await res.text();
  } catch { /* offline */ }
  return "; examples/demo.asm was not found\n        pushi 1\n        out\n        halt\n";
}

async function loadFiles() {
  try {
    const saved = JSON.parse(localStorage.getItem(STORE_KEY) || "null");
    if (saved && saved.list && saved.list.length) {
      files.list = saved.list;
      files.active = Math.min(saved.active || 0, saved.list.length - 1);
      return;
    }
  } catch { /* ignore */ }
  files.list = [{ name: "demo.asm", text: await exampleText() }];
  files.active = 0;
}

function uniqueName(name) {
  let n = name, i = 2;
  while (files.list.some((f) => f.name === n)) n = name.replace(/(\.[^.]*)?$/, `_${i++}$1`);
  return n;
}

// A new tab is the one built: the others are left out (○), since two
// programs with their own .org 0 cannot be assembled together.
// Click ○ on a tab to assemble several files as one program.
function addFile(name, text) {
  for (const f of files.list) f.excluded = true;
  files.list.push({ name: uniqueName(name), text });
  files.active = files.list.length - 1;
  saveFiles();
  renderTabs();
  showActiveFile();
}

function renderTabs() {
  const tabs = $("file-tabs");
  tabs.replaceChildren();
  files.list.forEach((f, i) => {
    const t = el("div", "tab" + (i === files.active ? " active" : ""));
    t.title = "Files are assembled together, in this order (left first). Double-click to rename.";
    if (f.excluded) t.classList.add("excluded");
    const inc = el("span", "inc", f.excluded ? "○" : "●");
    inc.title = f.excluded ? "Not assembled. Click to include this file." : "Assembled. Click to leave this file out.";
    inc.onclick = (ev) => { ev.stopPropagation(); f.excluded = !f.excluded; saveFiles(); renderTabs(); };
    t.append(inc, el("span", "", f.name));
    const x = el("span", "x", "×");
    x.title = "Close";
    x.onclick = (ev) => {
      ev.stopPropagation();
      if (!confirm(`Close ${f.name}? Its text is not kept.`)) return;
      files.list.splice(i, 1);
      if (!files.list.length) files.list.push({ name: "untitled.asm", text: "" });
      files.active = Math.min(files.active, files.list.length - 1);
      saveFiles(); renderTabs(); showActiveFile();
    };
    t.append(x);
    t.onclick = () => { files.active = i; saveFiles(); renderTabs(); showActiveFile(); };
    t.ondblclick = () => {
      const name = prompt("File name", f.name);
      if (name && name.trim()) { f.name = uniqueName(name.trim()); saveFiles(); renderTabs(); renderProblems(); }
    };
    tabs.append(t);
  });
}

// ===== editor =====

const code = $("code");

function showActiveFile() {
  code.value = files.list[files.active].text;
  refreshEditor();
}

function highlightLine(line) {
  let comment = "";
  const semi = line.indexOf(";");
  if (semi >= 0) { comment = line.slice(semi); line = line.slice(0, semi); }
  let out = "";
  let rest = line;
  // labels at the start: "name:"
  let m;
  while ((m = /^(\s*)([A-Za-z_][\w.]*)(:)/.exec(rest))) {
    out += esc(m[1]) + `<span class="hl-label">${esc(m[2])}</span>${m[3]}`;
    rest = rest.slice(m[0].length);
  }
  // directive or mnemonic
  if ((m = /^(\s*)(\.[A-Za-z]+|[A-Za-z_][\w.]*)/.exec(rest))) {
    const cls = m[2].startsWith(".") ? "hl-dir" : "hl-op";
    out += esc(m[1]) + `<span class="${cls}">${esc(m[2])}</span>`;
    rest = rest.slice(m[0].length);
  }
  out += esc(rest).replace(/(^|[\s,])(-?(?:0[xX][0-9a-fA-F_]+|0[bB][01_]+|\d+))\b/g, '$1<span class="hl-num">$2</span>');
  if (comment) out += `<span class="hl-comment">${esc(comment)}</span>`;
  return out;
}

function refreshEditor() {
  const text = code.value;
  const lines = text.split("\n");
  const errLines = new Set(problems.filter((p) => p.file === files.list[files.active].name && p.line).map((p) => p.line));
  $("highlight").innerHTML = lines.map((l, i) => {
    const h = highlightLine(l);
    return errLines.has(i + 1) ? `<span class="hl-err">${h || " "}</span>` : h;
  }).join("\n") + "\n";
  const g = $("gutter");
  if (g.childElementCount !== lines.length || errLines.size || g.dataset.errs) {
    g.replaceChildren(...lines.map((_, i) => el("div", errLines.has(i + 1) ? "err" : "", String(i + 1))));
    g.dataset.errs = errLines.size ? "1" : "";
  }
}

let saveTimer = 0;
code.addEventListener("input", () => {
  files.list[files.active].text = code.value;
  refreshEditor();
  clearTimeout(saveTimer);
  saveTimer = setTimeout(saveFiles, 400);
});
code.addEventListener("keydown", (ev) => {
  if (ev.key === "Tab" && !ev.ctrlKey && !ev.metaKey) {
    ev.preventDefault();
    document.execCommand("insertText", false, "        ");
  }
});

function gotoLine(fileName, line, col) {
  const i = files.list.findIndex((f) => f.name === fileName);
  if (i < 0) return;
  if (i !== files.active) { files.active = i; renderTabs(); showActiveFile(); }
  const lines = code.value.split("\n");
  let pos = 0;
  for (let k = 0; k < Math.min(line - 1, lines.length); k++) pos += lines[k].length + 1;
  pos += Math.max(0, (col || 1) - 1);
  code.focus();
  code.setSelectionRange(pos, pos);
  const lineH = 19;
  const ed = $("editor");
  const y = (line - 1) * lineH;
  if (y < ed.scrollTop || y > ed.scrollTop + ed.clientHeight - 3 * lineH) ed.scrollTop = Math.max(0, y - ed.clientHeight / 3);
}

// ===== problems, output, history =====

let problems = [];

function renderProblems() {
  const pane = $("pane-problems");
  pane.replaceChildren();
  $("problem-count").textContent = problems.length ? `(${problems.length})` : "";
  if (!problems.length) { pane.append(el("div", "muted", "No problems.")); return; }
  for (const p of problems) {
    const d = el("div", "problem");
    const where = p.file ? `${p.file}${p.line ? ":" + p.line : ""}` : "";
    if (p.multiline) {
      d.append(el("div", "", where || "error"));
      d.append(el("pre", "", p.text));
    } else {
      d.textContent = p.text;
    }
    if (p.file && p.line) d.onclick = () => gotoLine(p.file, p.line, p.col);
    pane.append(d);
  }
}

let outShown = 0;
function consoleLine(text, cls = "") {
  const pane = $("pane-console");
  pane.append(el("div", "console-line " + cls, text));
  while (pane.childElementCount > 3000) pane.firstChild.remove();
  pane.scrollTop = pane.scrollHeight;
}

function showPane(name) {
  for (const b of document.querySelectorAll(".btab")) b.classList.toggle("active", b.dataset.pane === name);
  for (const p of ["problems", "console", "history"]) $("pane-" + p).classList.toggle("hidden", p !== name);
}
for (const b of document.querySelectorAll(".btab")) b.onclick = () => showPane(b.dataset.pane);

// ===== program, listing, breakpoints =====

let program = null;          // { words, labels, name }
let listingRows = new Map(); // addr -> row element
let breakpoints = new Set();
let state = null;
let prevState = null;
let running = false;

function assembleAndLoad() {
  stopRunning();
  const included = files.list.filter((f) => !f.excluded).map(({ name, text }) => ({ name, text }));
  if (!included.length) { setStatus("No file to assemble: every tab is left out (○)", "stopped"); return; }
  const r = guarded(() => wasm.call({ cmd: "assemble", files: included }));
  if (!r) return;
  if (r.error) { problems = [{ text: r.error }]; renderProblems(); showPane("problems"); return; }
  if (!r.ok) {
    problems = r.diagnostics.map((d) => ({ text: d.text, file: d.file, line: d.line, col: d.col, multiline: d.text.includes("\n") }));
    renderProblems();
    refreshEditor();
    showPane("problems");
    setStatus(`Assembly failed: ${problems.length} problem(s)`, "stopped");
    return;
  }
  problems = [];
  renderProblems();
  refreshEditor();
  program = { words: r.words, labels: r.labels, name: included.map((f) => f.name).join(" + ") };
  loadProgram();
}

function loadProgram() {
  if (!program) return;
  stopRunning();
  const r = guarded(() => wasm.call({ cmd: "load", words: program.words, labels: program.labels, min: $("opt-min").checked }));
  if (!r) return;
  if (r.error) { setStatus(r.error, "stopped"); consoleLine(r.error, "err"); return; }
  renderListing(r.listing);
  // Keep the breakpoints that still point into the program.
  breakpoints = new Set([...breakpoints].filter((a) => listingRows.has(a)));
  sendBreakpoints();
  outShown = 0;
  $("pane-console").replaceChildren();
  consoleLine(`loaded ${program.name}: ${program.words.length} words${$("opt-min").checked ? " (--min)" : ""}`, "sys");
  prevState = null;
  render(r.state, "loaded");
}

function renderListing(listing) {
  const box = $("listing");
  box.replaceChildren();
  listingRows = new Map();
  const frag = document.createDocumentFragment();
  for (const l of listing) {
    for (const name of l.labels) {
      const lr = el("div", "lrow label-row", name + ":");
      frag.append(lr);
    }
    const row = el("div", "lrow");
    const bp = el("span", "bp", "●");
    const addr = el("span", "addr", hex(l.addr, 4));
    bp.onclick = addr.onclick = () => toggleBreakpoint(l.addr);
    bp.title = addr.title = "Toggle breakpoint";
    row.append(bp, addr, el("span", "raw", hex(l.raw)), el("span", "text", l.text));
    if (breakpoints.has(l.addr)) row.classList.add("has-bp");
    listingRows.set(l.addr, row);
    frag.append(row);
  }
  box.append(frag);
}

function toggleBreakpoint(addr) {
  if (breakpoints.has(addr)) breakpoints.delete(addr); else breakpoints.add(addr);
  listingRows.get(addr)?.classList.toggle("has-bp", breakpoints.has(addr));
  sendBreakpoints();
}

function sendBreakpoints() {
  if (!state && !program) return;
  guarded(() => wasm.call({ cmd: "breakpoints", addrs: [...breakpoints] }));
}

function scrollListingTo(addr) {
  const row = listingRows.get(addr);
  if (row) row.scrollIntoView({ block: "nearest" });
}

// ===== running =====

function setStatus(text, cls = "") {
  const s = $("status");
  s.textContent = text;
  s.className = "status " + cls;
}

function updateButtons() {
  const loaded = !!state;
  const stopped = !!(state && state.stopped);
  $("btn-run").textContent = running ? "❚❚ Pause" : "▶ Run";
  $("btn-run").disabled = !loaded || (stopped && !running);
  for (const id of ["btn-step", "btn-over", "btn-out"]) $(id).disabled = !loaded || stopped || running;
  $("btn-reset").disabled = !program;
}

function stopRunning() { running = false; updateButtons(); }

// Runs until a pause other than "budget": a breakpoint, `until`, or a stop.
function runLoop(until, chunk) {
  if (!state || state.stopped) return;
  running = true;
  updateButtons();
  const tick = () => {
    if (!running) { render(state, "paused"); return; }
    const r = guarded(() => wasm.call({ cmd: "run", max: chunk ?? Number($("speed").value), until: until ?? null }));
    if (!r) return;
    if (r.error) { stopRunning(); setStatus(r.error, "stopped"); return; }
    if (r.pause === "budget") {
      render(r.state, "running");
      requestAnimationFrame(tick);
    } else {
      running = false;
      render(r.state, r.pause);
    }
  };
  tick();
}

function step() {
  if (!state || state.stopped || running) return;
  const r = guarded(() => wasm.call({ cmd: "run", max: 1, until: null }));
  if (r && !r.error) render(r.state, r.pause === "budget" ? "step" : r.pause);
}

function stepOver() {
  if (!state || state.stopped || running) return;
  if (!state.at_call) { step(); return; }
  const fp = regValue(state, "fp");
  runLoop({ pc: state.pc + 4, fp }, 1000000);
}

function stepOut() {
  if (!state || state.stopped || running) return;
  const f = state.frames[0];
  if (!f || f.return_pc === null || f.saved_fp === null) {
    consoleLine("step out: no frame (FP = 0), so there is nothing to return to", "sys");
    return;
  }
  runLoop({ pc: f.return_pc, fp: f.saved_fp }, 1000000);
}

// Calls `f`; after a Rust panic, shows it and starts a new instance.
function guarded(f) {
  try {
    return f();
  } catch (e) {
    if (!(e instanceof WasmCrash)) throw e;
    running = false;
    state = null;
    showCrash(e.message);
    wasm.instantiate().then(() => { setStatus("The emulator crashed; press Reset to load again.", "stopped"); updateButtons(); });
    return null;
  }
}

function showCrash(msg) {
  let box = $("crash");
  if (!box) { box = el("div"); box.id = "crash"; document.body.append(box); box.onclick = () => box.remove(); }
  box.textContent = "The emulator panicked (a bug in tools/emu or tools/ide; please report it with the program):\n\n" + msg + "\n\n(click to close)";
  consoleLine("panic: " + msg, "err");
}

// ===== drawing the state =====

const regValue = (st, name) => st.regs.find((r) => r.name === name)?.value ?? null;

function render(st, why) {
  prevState = state;
  state = st;
  updateButtons();

  const where = `PC ${hex0x(st.pc, 4)}${st.pc_label ? " (" + st.pc_label + ")" : ""}`;
  const counts = `steps ${st.steps.toLocaleString()} · frames ${st.frames_shown}`;
  if (st.stopped) {
    setStatus(`${st.stopped.kind === "halt" ? "halted" : "stopped"} at ${hex0x(st.stopped.pc, 4)}: ${st.stopped.message} · ${counts}`, "stopped");
  } else if (why === "running") {
    setStatus(`running… ${where} · ${counts}`, "running");
  } else {
    const label = { breakpoint: "breakpoint", reached: "returned", step: "stepped", loaded: "ready", paused: "paused", stopped: "stopped" }[why] || why;
    setStatus(`${label} · ${where} · next: ${st.next ?? "?"} · ${counts}`, "paused");
  }
  // `out` lines first: the program printed them before it stopped
  renderOut(st);
  if (st.stopped && (!prevState || !prevState.stopped)) {
    consoleLine(`${st.stopped.message} at ${hex0x(st.stopped.pc)}`, st.stopped.kind === "halt" ? "sys" : "err");
  }

  // listing
  if (prevState) listingRows.get(prevState.pc)?.classList.remove("pc");
  const row = listingRows.get(st.pc);
  if (row) { row.classList.add("pc"); if (why !== "running" || $("speed").value <= 2000) row.scrollIntoView({ block: "nearest" }); }

  renderRegs(st);
  renderFrames(st);
  renderStack(st);
  renderHistory(st);
  renderScreen(st);
  renderBoard(st);
  if ($("memory").closest("details").open) renderMemory();
}

function renderRegs(st) {
  const box = $("regs");
  box.replaceChildren();
  const add = (name, value, changed) => {
    const r = el("div", "reg");
    r.append(el("span", "name", name));
    r.append(el("span", "val" + (value === null ? " unset" : "") + (changed ? " changed" : ""), value === null ? "unset" : hex0x(value)));
    box.append(r);
  };
  add("pc", st.pc, prevState && prevState.pc !== st.pc && false);
  for (const r of st.regs) {
    const before = prevState ? regValue(prevState, r.name) : r.value;
    add(r.name, r.value, before !== r.value);
  }
  const flags = el("div", "reg-extra",
    `IE ${st.status.ie ? 1 : 0} · in_trap ${st.status.in_trap ? 1 : 0}` +
    (st.cause_name ? ` · cause ${st.cause_name}` : "") +
    ` · vblank in ${(84000 - st.vblank_counter).toLocaleString()} steps · interrupts ${st.interrupts}` +
    (st.min ? " · --min" : ""));
  box.append(flags);
}

function renderFrames(st) {
  const box = $("frames");
  box.replaceChildren();
  if (!st.frames.length) { box.append(el("div", "empty", "no frame (FP = 0)")); return; }
  st.frames.forEach((f, i) => {
    const d = el("div", "frame");
    d.innerHTML = `#${i} <span class="fn">${esc(f.function ?? "?")}</span> fp=${hex0x(f.fp, 5)} argc=${f.argc ?? "?"}` +
      ` <span class="muted">→ returns to ${esc(f.return_label ?? hex0x(f.return_pc, 4))}</span>`;
    d.title = "Show in listing";
    d.onclick = () => scrollListingTo(i === 0 ? st.pc : st.frames[i - 1].return_pc);
    box.append(d);
  });
}

function valueCell(w, cls = "d") {
  const d = el("span", cls, w.desc ?? (w.value === null ? "(not written)" : ""));
  if (w.desc && /^(cons|object|closure) @/.test(w.desc)) {
    d.classList.add("ptr");
    d.title = "Inspect";
    d.onclick = () => inspect(w.value);
  }
  return d;
}

function renderStack(st) {
  const box = $("stack");
  box.replaceChildren();
  const sp = regValue(st, "sp");
  const top = el("div", "word sp-mark");
  top.append(el("span", "a", hex(sp, 5)), el("span", "n", "← SP"));
  box.append(top);
  if (!st.stack.length) { box.append(el("div", "empty", "(empty)")); return; }
  for (const w of st.stack) {
    const r = el("div", "word");
    r.append(el("span", "a", hex(w.addr, 5)), el("span", "", hex(w.value)), valueCell(w), el("span", "n", w.note ?? ""));
    box.append(r);
  }
  if (st.stack_cut) box.append(el("div", "empty", "… (more below)"));
}

function renderOut(st) {
  const fresh = st.out_total - outShown;
  if (fresh > 0) {
    const items = st.out.slice(Math.max(0, st.out.length - fresh));
    if (fresh > items.length) consoleLine(`(${fresh - items.length} older out lines skipped)`, "sys");
    for (const o of items) consoleLine(`out ${hex0x(o.value)}   ${o.desc}`);
    outShown = st.out_total;
  }
  $("out-count").textContent = st.out_total ? `(${st.out_total})` : "";
}

function renderHistory(st) {
  const pane = $("pane-history");
  if (pane.classList.contains("hidden")) return;
  pane.replaceChildren(...st.history.map((h) =>
    el("div", "hist-line" + (h.interrupt ? " int" : ""), `${hex(h.pc, 4)}  ${hex(h.raw)}  ${h.text}`)));
  pane.scrollTop = pane.scrollHeight;
}

const screenCtx = $("screen").getContext("2d");
const screenImage = screenCtx.createImageData(160, 120);
function renderScreen(st) {
  const sel = $("fb-select").value;
  const task = sel === "display" ? st.io.display_task : Number(sel[0]);
  const back = sel !== "display" && sel[1] === "b";
  const px = guarded(() => wasm.frame(task, back));
  if (!px) return;
  screenImage.data.set(px);
  screenCtx.putImageData(screenImage, 0, 0);
  $("screen-info").innerHTML = `display task ${st.io.display_task}<br>current task ${st.io.current_task}<br>showing task ${task} ${back ? "back" : "front"}<br>frames swapped ${st.frames_shown}`;
}

// ===== board =====

const SEGMENTS = { // bit: polygon (in a 30 × 50 box)
  0: "6,2 24,2 21,6 9,6", 1: "25,3 28,6 27,23 23,21 24,7", 2: "27,27 28,44 25,47 23,43 23,29",
  3: "6,48 24,48 21,44 9,44", 4: "3,27 7,29 7,43 5,47 2,44", 5: "2,6 5,3 7,7 7,21 3,23", 6: "6,25 9,22 21,22 24,25 21,28 9,28",
};
function renderBoard(st) {
  const hexes = $("hexes");
  if (!hexes.childElementCount) {
    for (let i = 0; i < 6; i++) {
      const c = el("div", "cell");
      c.innerHTML = `<svg class="seg7" viewBox="0 0 32 50">${Object.entries(SEGMENTS).map(([b, p]) => `<polygon data-b="${b}" points="${p}"/>`).join("")}<circle data-b="7" cx="30" cy="47" r="2"/></svg>`;
      c.append(el("div", "idx", "HEX" + i));
      hexes.append(c);
    }
    const leds = $("leds"), sws = $("switches");
    for (let i = 0; i < 10; i++) {
      const lc = el("div", "cell"); lc.append(el("div", "led"), el("div", "idx", String(i))); leds.append(lc);
      const sc = el("div", "cell"); const sw = el("div", "sw"); sw.title = `SW${i}`;
      sw.onclick = () => setSwitch(i);
      sc.append(sw, el("div", "idx", "SW" + i)); sws.append(sc);
    }
  }
  [...hexes.children].forEach((c, i) => {
    const v = st.io.hex[i];
    for (const s of c.querySelectorAll("[data-b]")) {
      const lit = ((v >> Number(s.dataset.b)) & 1) === 0; // 0 is lit (docs/interfaces.md)
      s.setAttribute("fill", lit ? "#ff3b30" : "#3a2020");
    }
  });
  [...$("leds").children].forEach((c, i) => c.firstChild.classList.toggle("on", ((st.io.led >> i) & 1) === 1));
  [...$("switches").children].forEach((c, i) => c.firstChild.classList.toggle("on", ((st.io.switch >> i) & 1) === 1));
}

function setSwitch(i) {
  if (!state) return;
  const v = state.io.switch ^ (1 << i);
  const r = guarded(() => wasm.call({ cmd: "switch", value: v }));
  if (r && !r.error) { state.io.switch = r.switch; renderBoard(state); }
}

// ===== memory and inspector =====

let memAddr = 0;
const MEM_ROWS = 16;
function renderMemory() {
  if (!state) return;
  const r = guarded(() => wasm.call({ cmd: "mem", addr: memAddr, count: MEM_ROWS * 4 }));
  if (!r || r.error) return;
  const box = $("memory");
  box.replaceChildren();
  const sp = regValue(state, "sp");
  for (let row = 0; row < MEM_ROWS; row++) {
    const d = el("div", "mrow");
    const ws = r.words.slice(row * 4, row * 4 + 4);
    d.append(el("span", "a", hex(ws[0].addr, 5)));
    for (const w of ws) {
      const text = w.value !== null ? hex(w.value) : (w.region === "main" ? "········" : w.region);
      const v = el("span", "v" + (w.value === null ? " unset" : ""), text);
      v.title = `${hex0x(w.addr)}  ${w.desc ?? (w.region === "main" ? "not written" : w.region + " (not readable here)")}`;
      if (w.addr === state.pc) v.classList.add("pc");
      if (w.addr === sp) v.classList.add("sp");
      if (w.desc && /^(cons|object|closure) @/.test(w.desc)) { v.classList.add("ptr"); v.onclick = () => inspect(w.value); }
      d.append(v);
    }
    box.append(d);
  }
}

function memGoto(addr) {
  if (addr === null) return;
  memAddr = addr & ~3;
  $("mem-addr").value = hex0x(memAddr, 4);
  $("memory").closest("details").open = true;
  renderMemory();
}
$("mem-go").onclick = () => memGoto(parseNum($("mem-addr").value));
$("mem-addr").onkeydown = (ev) => { if (ev.key === "Enter") memGoto(parseNum($("mem-addr").value)); };
$("mem-sp").onclick = () => state && memGoto(Math.max(0, regValue(state, "sp") - 4 * 4 * (MEM_ROWS - 2)));
$("mem-prev").onclick = () => memGoto(Math.max(0, memAddr - MEM_ROWS * 16));
$("mem-next").onclick = () => memGoto(memAddr + MEM_ROWS * 16);
$("memory").closest("details").addEventListener("toggle", (ev) => { if (ev.target.open) renderMemory(); });

function inspect(word) {
  const r = guarded(() => wasm.call({ cmd: "inspect", word }));
  if (!r || r.error) return;
  const box = $("inspector");
  box.classList.remove("muted");
  box.replaceChildren();
  $("inspect-box").open = true;
  const head = el("div", "", `${r.kind} at ${hex0x(r.addr, 5)}`);
  head.style.color = "var(--accent)";
  box.append(head);
  if (r.error) { box.append(el("div", "empty", r.error)); return; }
  for (const f of r.fields ?? []) {
    const d = el("div", "ifield");
    d.append(el("span", "a", f.name), el("span", "", hex(f.value)), valueCell(f));
    box.append(d);
  }
  const mem = el("button", "", "Show in memory");
  mem.onclick = () => memGoto(r.addr);
  box.append(mem);
}

// ===== toolbar, files, keys =====

$("btn-assemble").onclick = assembleAndLoad;
$("btn-reset").onclick = loadProgram;
$("btn-run").onclick = () => { if (running) stopRunning(); else runLoop(null); };
$("btn-step").onclick = step;
$("btn-over").onclick = stepOver;
$("btn-out").onclick = stepOut;
$("opt-min").onchange = () => { if (program) loadProgram(); };
$("fb-select").onchange = () => state && renderScreen(state);

$("btn-new").onclick = () => addFile("untitled.asm", "");
$("btn-open").onclick = () => $("file-open").click();
$("file-open").onchange = async (ev) => {
  for (const f of ev.target.files) addFile(f.name, await f.text());
  ev.target.value = "";
};
$("btn-save").onclick = () => {
  const f = files.list[files.active];
  const a = el("a");
  a.href = URL.createObjectURL(new Blob([f.text], { type: "text/plain" }));
  a.download = f.name;
  a.click();
  setTimeout(() => URL.revokeObjectURL(a.href), 1000);
};
$("btn-example").onclick = async () => addFile("demo.asm", await exampleText());
$("btn-load-hex").onclick = () => $("file-hex").click();
$("file-hex").onchange = async (ev) => {
  const f = ev.target.files[0];
  ev.target.value = "";
  if (!f) return;
  const words = [];
  for (const raw of (await f.text()).split("\n")) {
    const line = raw.split("//")[0].trim();
    if (!line) continue;
    if (!/^[0-9a-fA-F]{1,8}$/.test(line)) { consoleLine(`${f.name}: not a hex word: ${line}`, "err"); showPane("console"); return; }
    words.push(parseInt(line, 16) >>> 0);
  }
  program = { words, labels: {}, name: f.name };
  loadProgram();
};

document.addEventListener("keydown", (ev) => {
  const mod = ev.ctrlKey || ev.metaKey;
  if (mod && ev.key === "Enter") { ev.preventDefault(); assembleAndLoad(); }
  else if (mod && ev.key.toLowerCase() === "s") { ev.preventDefault(); saveFiles(); $("btn-save").click(); }
  else if (ev.key === "F5") { ev.preventDefault(); $("btn-run").click(); }
  else if (ev.key === "F10") { ev.preventDefault(); stepOver(); }
  else if (ev.key === "F11" && ev.shiftKey) { ev.preventDefault(); stepOut(); }
  else if (ev.key === "F11") { ev.preventDefault(); step(); }
});

// Keep the history pane fresh when it is opened.
document.querySelector('[data-pane="history"]').addEventListener("click", () => state && renderHistory(state));

// ===== start =====

(async function start() {
  await loadFiles();
  renderTabs();
  showActiveFile();
  renderProblems();
  updateButtons();
  try {
    await wasm.init();
    setStatus("Ready. Ctrl+Enter assembles and loads.", "");
  } catch (e) {
    setStatus(String(e.message || e), "stopped");
    consoleLine(String(e.message || e) + "\nServe this folder over http (see tools/ide/README.md); browsers do not load .wasm from file://.", "err");
    showPane("console");
  }
})();
