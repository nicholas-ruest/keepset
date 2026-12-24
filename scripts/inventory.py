"""Verify code, context and ADR coverage and count source by declared scope."""
from collections import Counter
import json
from pathlib import Path
import sys
import tomllib
import xml.etree.ElementTree as ET

def read(filename):
    return json.loads(Path(filename).read_text())

def count_languages():
    counts = Counter()
    allow = ("crates", "frontend", "docs", "scripts", "inventories", "evidence")
    for root in allow:
        for path in Path(root).rglob("*"):
            if not path.is_file() or any(
                part in {"node_modules", "runtime", "test-results", "playwright-report"} for part in path.parts
            ):
                continue
            suffix = path.suffix
            if suffix not in {".rs", ".ts", ".js", ".mjs", ".md", ".py", ".sh", ".css", ".html"}:
                continue
            text = path.read_text()
            lines = len(text.splitlines())
            if "vendor" in path.parts:
                counts["vendored_rust_lines" if suffix == ".rs" else "vendor_support_lines"] += lines
            elif path.parts[:3] in (("frontend", "src", "wasm"), ("frontend", "src", "generated")):
                counts["generated_lines_present_at_count"] += lines
            elif suffix == ".rs" and path.parts[1] == "bench":
                counts["rust_benchmark_lines"] += lines
            elif suffix == ".rs":
                production, separator, tests = text.partition("#[cfg(test)]")
                counts["rust_production_lines"] += len(production.splitlines())
                counts["rust_test_lines"] += len(tests.splitlines()) + int(bool(separator))
            elif suffix == ".ts":
                category = "typescript_test_lines" if "tests" in path.parts else "typescript_presentation_and_config_lines"
                counts[category] += lines
            elif suffix in {".js", ".mjs"}:
                category = "handwritten_runtime_javascript_lines" if path.parts[:2] == ("frontend", "src") else "javascript_tooling_lines"
                counts[category] += lines
            elif suffix == ".md":
                counts["documentation_lines"] += lines
            else:
                counts[f"{suffix[1:]}_lines"] += lines
    counts["documentation_lines"] += len(Path("README.md").read_text().splitlines())
    counts.setdefault("handwritten_runtime_javascript_lines", 0)
    counts.setdefault("generated_lines_present_at_count", 0)
    counts["handwritten_functional_rust_share"] = (
        counts["rust_production_lines"]
        / (counts["rust_production_lines"] + counts["handwritten_runtime_javascript_lines"])
    )
    return dict(sorted(counts.items()))

def verify():
    crates = read("inventories/crates.json")
    names = {row["name"] for row in crates}
    assert names == {tomllib.loads(p.read_text())["package"]["name"] for p in Path("crates").glob("*/Cargo.toml")}
    assert len(names) == len(crates)
    reachable = {"keepset-wasm"}
    for _ in crates:
        reachable.update(d for crate in crates if crate["name"] in reachable for d in crate["local_dependencies"])
    qualifying = [crate for crate in crates if crate["counted_production"]]
    assert len(qualifying) >= 20
    for crate in qualifying:
        source = Path(crate["source"]).read_text()
        assert crate["name"] in reachable and crate["responsibility"], crate
        assert "#[test]" in source and "pub " in source.partition("#[cfg(test)]")[0], crate
        assert "include!(" not in source and len(source.partition("#[cfg(test)]")[0].splitlines()) >= 10, crate
    adrs = read("inventories/adrs.json")
    contexts = read("inventories/contexts.json")
    assert len({row["id"] for row in adrs}) == len(adrs) >= 25
    assert len({row["name"] for row in contexts}) == len(contexts) >= 10
    for row in adrs:
        body = Path(row["file"]).read_text()
        assert len(body.split()) >= 85 and all(f"## {heading}" in body for heading in
            ("Context", "Alternatives", "Decision", "Tradeoffs and consequences", "Acceptance evidence", "Status")), row
        assert f'keepset-{row["crate"]}' in names
    for context in contexts:
        assert all(context.values()) and {f"keepset-{c}" for c in context["crates"]} <= names
        assert set(context["adrs"]) <= {row["id"] for row in adrs}
    paths = list(Path("docs/assets").glob("*.svg"))
    assert len(paths) >= 4
    for path in paths:
        model = ET.parse(path)
        tags = {tag.tag.split("}")[-1] for tag in model.iter()}
        assert {"title", "desc", "animate"} <= tags, path
    for filename in ("desktop.png", "mobile.png"):
        assert Path("docs/assets", filename).read_bytes().startswith(b"\x89PNG\r\n\x1a\n")
    assert count_languages()["handwritten_runtime_javascript_lines"] == 0
    assert count_languages()["handwritten_functional_rust_share"] >= 0.8
    print(f"{len(qualifying)} reachable production crates, {len(adrs)} ADRs, {len(contexts)} bounded contexts and {len(paths)} animated SVGs")

if sys.argv[1:] == ["language"]:
    print(json.dumps(count_languages(), indent=2))
else:
    verify()
