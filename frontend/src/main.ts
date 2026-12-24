import "./style.css";
import init, { compile, load_sample, open_avro, open_field, open_pack, restore, save_avro, save_graph, save_pack } from "./wasm/keepset_wasm";
import type { Accepted } from "./generated/contract";
import { get, node } from "./dom";
import { draw } from "./trace";

const savedKey = "keepset.replay.v1";
const maxFile = 264 * 1024;
const source = get<HTMLTextAreaElement>("source");
const slots = get<HTMLInputElement>("slots");
const diversity = get<HTMLInputElement>("diversity");
const diversityValue = get("diversity-value");
const file = get<HTMLInputElement>("file");
const status = get("status");
const error = get("error");

let accepted: Accepted | undefined;
let selected = 0;
let change = 0;

function message(value: string) {
  status.textContent = value;
}
function fail(value: unknown) {
  error.textContent = value instanceof Error ? value.message : String(value);
  error.hidden = false;
}
function clearError() {
  error.hidden = true;
  error.textContent = "";
}
function recipe() {
  return { slots: slots.valueAsNumber, diversity: diversity.valueAsNumber };
}
function syncRecipe() {
  diversityValue.textContent = `${diversity.value}%`;
}
function select(index: number, focus: boolean) {
  if (!accepted) return;
  selected = Math.max(0, Math.min(index, accepted.view.comparison.diverse.frames.length - 1));
  draw(accepted.view, selected, select);
  get("graph").hidden = !accepted.view.comparison.diverse.frames[selected]?.check;
  const tile = get("rail").querySelector<HTMLButtonElement>(`[data-event="${selected}"]`);
  if (focus) tile?.focus({preventScroll: true});
  if (tile) {
    const rail = get("rail");
    const viewport = rail.getBoundingClientRect();
    const rect = tile.getBoundingClientRect();
    if (rect.left < viewport.left) rail.scrollLeft -= viewport.left - rect.left;
    if (rect.right > viewport.right) rail.scrollLeft += rect.right - viewport.right;
  }
}
function populate(raw: string, say: string, keepPosition: boolean) {
  const next = JSON.parse(raw) as Accepted;
  accepted = next;
  clearError();
  const view = next.view;
  const startsAt = view.comparison.diverse.frames.findIndex(frame => frame.check !== null);
  selected = keepPosition ? selected : Math.max(0,startsAt);

  slots.value = String(view.recipe.slots);
  diversity.value = String(view.recipe.diversity);
  syncRecipe();
  source.value = JSON.stringify(JSON.parse(next.source),null,2);
  get("trace-title").textContent = view.title;
  get("origin").textContent = view.origin === "observed" ? "Declared observed trace" : "Synthetic trace";
  get("digest").textContent = view.digest.slice(0,12);
  get("digest").setAttribute("aria-label", `Replay identifier ${view.digest}`);
  get("empty").hidden = true;
  for (const id of ["results","capacity","origin","digest"]) get(id).hidden = false;
  for (const id of ["apply","export","avro"]) get<HTMLButtonElement>(id).disabled = false;

  get("suggestion").textContent = view.suggested_slots === null
    ? "No nearby capacity passes every check."
    : `All checks pass at ${view.suggested_slots} slots.`;
  const points = view.sweep.map(point => {
    const knob = node("button", "point", String(point.slots));
    knob.type = "button";
    knob.setAttribute("aria-label", `${point.slots} slots, ${point.diverse} diverse checks passed`);
    knob.setAttribute("aria-pressed", String(point.slots === view.recipe.slots));
    knob.addEventListener("click", () => replay(point.slots, undefined, "capacity"));
    return knob;
  });
  get("points").replaceChildren(...points);
  select(selected,false);

  try {
    localStorage.setItem(savedKey,next.saved);
    message(say);
  } catch {
    message(`${say} Browser storage is unavailable. Export a pack to keep this replay.`);
  }
}
function replay(atSlots?: number, sourceDraft?: string, focus?: "capacity") {
  change++;
  const current = recipe();
  try {
    const raw = sourceDraft ?? accepted?.source;
    if (!raw) return;
    populate(compile(raw, atSlots ?? current.slots, current.diversity),"Replay accepted.",sourceDraft === undefined);
    if (focus) get("points").querySelector<HTMLButtonElement>('[aria-pressed="true"]')?.focus();
  } catch (cause) { fail(cause); }
}
function download(format: "avro" | "keepset" | "json") {
  if (!accepted) return;
  try {
    const raw = accepted.saved;
    const blob = format === "json"
      ? new Blob([save_graph(raw, selected)], {type:"application/json"})
      : new Blob([new Uint8Array(format === "avro" ? save_avro(raw) : save_pack(raw))],
        {type:"application/octet-stream"});
    const url = URL.createObjectURL(blob);
    const link = node("a");
    link.download = `keepset-${accepted.view.digest.slice(0,12)}.${format}`;
    link.href = url;
    link.click();
    window.setTimeout(() => URL.revokeObjectURL(url),1000);
    message(format === "avro" ? "Avro trace exported."
      : format === "json" ? "Check evidence exported." : "Replay pack exported.");
  } catch (cause) { fail(cause); }
}
async function importTrace(input: File) {
  const request = ++change;
  const current = recipe();
  try {
    if (input.size > maxFile) throw new Error("The selected file exceeds the replay file budget.");
    const binary = input.name.endsWith(".keepset") || input.name.endsWith(".avro");
    if (binary) {
      const bytes = new Uint8Array(await input.arrayBuffer());
      if (request !== change) return;
      if (input.name.endsWith(".keepset")) populate(open_pack(bytes),"Replay pack opened.",false);
      else populate(open_avro(bytes,current.slots,current.diversity),"Avro trace imported.",false);
    } else {
      const raw = await input.text();
      if (request !== change) return;
      if (input.name.endsWith(".rufield")) populate(open_field(raw,current.slots,current.diversity),"RuField trace imported.",false);
      else populate(compile(raw,current.slots,current.diversity),"Trace imported.",false);
    }
  } catch (cause) { if (request === change) fail(cause); }
}
function connect() {
  for (const id of ["sample","import","compile"]) get<HTMLButtonElement>(id).disabled = false;
  get("sample").addEventListener("click", () => {
    change++;
    try { populate(load_sample(),"Example loaded.",false); }
    catch (cause) { fail(cause); }
  });
  get("recipe").addEventListener("submit", event => {event.preventDefault(); replay();});
  get("compile").addEventListener("click", () => replay(undefined,source.value));
  get("import").addEventListener("click", () => file.click());
  file.addEventListener("change", () => {
    const input = file.files?.[0];
    file.value = "";
    if (!input) return;
    void importTrace(input);
  });
  get("export").addEventListener("click", () => download("keepset"));
  get("avro").addEventListener("click", () => download("avro"));
  get("graph").addEventListener("click", () => download("json"));
  get("previous").addEventListener("click", () => select(selected - 1,false));
  get("next").addEventListener("click", () => select(selected + 1,false));
  diversity.addEventListener("input",syncRecipe);
}
async function start() {
  try { await init(); }
  catch (cause) { fail(cause); message("The Rust replay engine could not load."); return; }
  connect();
  try {
    const saved = localStorage.getItem(savedKey);
    if (saved) { populate(restore(saved),"Saved replay restored.",false); return; }
    message("Ready to replay.");
  } catch (cause) {
    fail(cause);
    message("Saved replay could not be restored. Open a trace to continue.");
  }
}
void start();
