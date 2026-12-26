"""Check repository-local skill names and upstream references without executing them."""
import re
from pathlib import Path

root = Path(__file__).resolve().parents[1]
skills = root / ".agents/skills"
catalog = (root / "SKILLS.md").read_text()
entries = re.findall(r"^- \[([^\]]+)\]\(https://github.com/([^/]+)/[^/]+/blob/[0-9a-f]{40}/(.+)/SKILL.md\)$", catalog, re.M)
assert len(entries) == len(set(name for name, _, _ in entries)) == 66
for name, owner, folder in entries:
    src = root / "tooling/upstream" / owner / folder / "SKILL.md"
    if not src.is_file():
        raise SystemExit(f"Missing {src}. Initialize the pinned submodules.")
    local = skills / name / "SKILL.md"
    if local.resolve() != src.resolve():
        assert src.relative_to(root).as_posix() in local.read_text(), name
for path in skills.iterdir():
    spec = (path / "SKILL.md").read_text()
    assert re.search(r"^name: " + re.escape(path.name) + "$", spec, re.M), path
print(f"Verified {len(entries)} upstream skills and the local provider review.")
