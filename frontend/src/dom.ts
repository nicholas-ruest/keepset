import type { Key, Loss } from "./generated/contract";

export function get<T extends HTMLElement>(id: string): T {
  const item = document.getElementById(id);
  if (!item) throw new Error(`Missing interface element ${id}`);
  return item as T;
}
export function node<K extends keyof HTMLElementTagNameMap>(
  tag: K, style = "", content?: string
): HTMLElementTagNameMap[K] {
  const item = document.createElement(tag);
  item.className = style;
  if (content !== undefined) item.textContent = content;
  return item;
}
export const label = (key: Key) => `${key.namespace} / ${key.name}`;
export const reason: Record<Loss, string> = {
  expired: "Expired",
  purged: "Purged",
  capacity: "Evicted for capacity",
  never_written: "Never written",
  ranked_out: "Outside the shortlist",
};
