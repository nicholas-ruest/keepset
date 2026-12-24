import { afterEach, describe, expect, it, vi } from "vitest";
import { get, label, node, reason } from "../src/dom";

afterEach(() => vi.unstubAllGlobals());

describe("trace presentation", () => {
  it("includes the namespace in labels for same-name memory keys", () => {
    expect(label({ namespace: "billing", name: "owner" })).toBe("billing / owner");
    expect(label({ namespace: "support", name: "owner" })).toBe("support / owner");
  });

  it("distinguishes storage loss from a ranking miss", () => {
    expect(reason.capacity).toBe("Evicted for capacity");
    expect(reason.ranked_out).toBe("Outside the shortlist");
    expect(reason.expired).toBe("Expired");
    expect(new Set(Object.values(reason)).size).toBe(Object.values(reason).length);
  });

  it("puts untrusted content in the text property", () => {
    const target = { className: "", textContent: "", set innerHTML(_value: string) {
      throw new Error("The presentation helper must assign textContent.");
    } };
    const createElement = vi.fn(() => target);
    vi.stubGlobal("document", { createElement });
    const text = "<img src=x onerror=alert(1)>";
    expect(node("span", "fact", text)).toBe(target);
    expect(createElement).toHaveBeenCalledExactlyOnceWith("span");
    expect(target.className).toBe("fact");
    expect(target.textContent).toBe(text);
  });

  it("reports missing interface targets by ID", () => {
    vi.stubGlobal("document", { getElementById: () => null });
    expect(() => get("rail")).toThrow("Missing interface element rail");
  });
});
