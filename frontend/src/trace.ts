import type { Arm, Frame, View } from "./generated/contract";
import { get, label, node, reason } from "./dom";

type Select = (index: number, focus: boolean) => void;

function scoreCard(title: string, arm: Arm, className: string) {
  const card = node("div", `score ${className}`);
  const measure = node("strong", "", `${arm.cleared}/${arm.checks}`);
  const unit = node("span", "", "checks passed");
  card.append(node("div", "score-label", title), measure, unit);
  return card;
}

function eventSummary(frame: Frame, mode: string) {
  const panel = node("div", "inspection");
  panel.append(node("h4", "", mode));
  if (frame.check) {
    const check = frame.check;
    const passed = !check.misses.length;
    panel.append(node("p", passed ? "passed" : "missed",
      passed ? `All ${check.needed} required facts returned` : `${check.misses.length} of ${check.needed} required facts missing`));
    const items = node("ul", "fact-list");
    for (const key of check.returned) items.append(node("li", "fact", label(key)));
    for (const miss of check.misses) items.append(node("li", "fact missing", `${label(miss.key)} · ${reason[miss.cause]}`));
    if (items.childElementCount) panel.append(items);
  } else {
    panel.append(node("p", "", `${frame.resident.length} cards in memory`));
    const items = node("ul", "fact-list");
    for (const key of frame.resident) items.append(node("li", "fact", label(key)));
    for (const miss of frame.removed) items.append(node("li", "fact missing", `${label(miss.key)} · ${reason[miss.cause]}`));
    if (items.childElementCount) panel.append(items);
  }
  return panel;
}

export function draw(view: View, index: number, select: Select) {
  const {relevance, diverse} = view.comparison;
  get("scorecards").replaceChildren(
    scoreCard("Relevance only", relevance, "baseline"),
    scoreCard("Diverse recall", diverse, "candidate"),
  );
  const rail = get("rail");
  const scrollPosition = rail.scrollLeft;
  rail.replaceChildren();
  for (const frame of diverse.frames) {
    const active = frame.index === index;
    const tile = node("button", "tile");
    tile.type = "button";
    tile.dataset.event = String(frame.index);
    tile.setAttribute("aria-pressed", String(active));
    tile.setAttribute("aria-label", `Step ${frame.index + 1}, ${frame.event}, tick ${frame.at}`);
    tile.tabIndex = active ? 0 : -1;
    const marker = node("span", frame.check ? "marker check" : frame.event === "Restart" ? "marker restart" : "marker");
    marker.setAttribute("aria-hidden", "true");
    const compact = frame.event.startsWith("Write ") ? frame.event.split(" / ").at(-1) ?? frame.event : frame.event;
    tile.append(node("span", "tile-tick", `T${frame.at}`), marker, node("span", "tile-text", compact));
    tile.addEventListener("click", () => select(frame.index, true));
    tile.addEventListener("keydown", event => {
      const target = event.key === "ArrowRight" ? frame.index + 1
        : event.key === "ArrowLeft" ? frame.index - 1
        : event.key === "Home" ? 0
        : event.key === "End" ? diverse.frames.length - 1 : null;
      if (target !== null) { event.preventDefault(); select(target, true); }
    });
    rail.append(tile);
  }
  rail.scrollLeft = scrollPosition;

  const a = relevance.frames[index];
  const b = diverse.frames[index];
  if (!a || !b) return;
  const header = node("div", "event-heading");
  header.append(node("span", "tick", `Tick ${b.at}`), node("h3", "", b.event));
  const layout = node("div", "inspection-pair");
  layout.append(eventSummary(a,"Relevance only"),eventSummary(b,"Diverse recall"));
  get("detail").replaceChildren(header,layout);
  get<HTMLButtonElement>("previous").disabled = index === 0;
  get<HTMLButtonElement>("next").disabled = index === diverse.frames.length - 1;
}
