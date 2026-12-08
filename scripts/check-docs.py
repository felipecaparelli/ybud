#!/usr/bin/env python3
"""
Docs check for KEEL 2.3.0
1. AGENTS size and KEEL version
2. Handoff caps, dates, and carried bullets
3. Accepted AC IDs match release checklist rows
4. Local links, paths, and commands exist
5. Documentation files are in the standard locations
6. Current docs start with a project header
7. No suffixed names for standard top-level docs
8. PROPOSED blocks have valid recent dates
9. No assignment-shaped secrets
10. AC test and area coverage
11. Verified dates and work-board freshness
12. Retired names, plan size, and open-question IDs

Dependency-free KEEL documentation check. The standard reference script was
unavailable on the network, so this implementation was written from the
definitions in KEEL.md and has not been compared with the official fixtures.
"""

from __future__ import annotations

import argparse
import datetime as dt
import os
import re
import subprocess
import sys
from pathlib import Path
from urllib.parse import unquote

VERSION = "2.3.0"
HEADER = "Docs check for KEEL 2.3.0"
KNOWN_DOCS = {
    "SPEC.md",
    "ARCHITECTURE.md",
    "PLAN.md",
    "RELEASE-CHECKLIST.md",
    "DESIGN.md",
    "DESIGN-GUIDE.html",
    "HANDOFF.md",
    "USER-GUIDE.md",
    "RUNBOOK.md",
    "MOCKUP.md",
    "RESEARCH.md",
    "CHANGELOG.md",
}
KNOWN_ROOT_DOCS = {
    "README.md",
    "AGENTS.md",
    "CLAUDE.md",
    "KEEL.md",
    "AI-PROJECT-DOCS-STANDARD.md",
    "UPGRADING-1.x.md",
    "UPGRADING-2.x.md",
}
COMMON_ROOT_DOCS = {
    "LICENSE",
    "CONTRIBUTING",
    "SECURITY",
    "CODE_OF_CONDUCT",
}
ALLOWED_DOC_FOLDERS = {"decisions", "images", "plans", "handoff", "archive"}
DOC_SUFFIXES = {".md", ".txt", ".rst", ".adoc", ".docx", ".pdf"}
TITLES = {
    1: "AGENTS.md cap and version",
    2: "handoff files",
    3: "acceptance criteria and release checks",
    4: "links, paths, and commands",
    5: "documentation locations",
    6: "project headers",
    7: "standard top-level names",
    8: "PROPOSED blocks",
    9: "secret-shaped assignments",
    10: "tests and area coverage",
    11: "documentation freshness",
    12: "record order",
}


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(description="Check KEEL project documentation.")
    parser.add_argument("--root", type=Path, help="Project root. Defaults to the nearest AGENTS.md.")
    parser.add_argument("--today", help="Date for age checks, YYYY-MM-DD.")
    return parser.parse_args()


def find_root(start: Path) -> Path:
    current = start.resolve()
    while True:
        if (current / "AGENTS.md").is_file():
            return current
        if current.parent == current:
            raise SystemExit("No project root with AGENTS.md was found.")
        current = current.parent


def lines(path: Path) -> list[str]:
    try:
        return path.read_text(encoding="utf-8").splitlines()
    except UnicodeDecodeError:
        return path.read_text(encoding="utf-8-sig").splitlines()


def rel(path: Path, root: Path) -> str:
    return path.relative_to(root).as_posix()


def location(path: Path, root: Path, number: int | None = None) -> str:
    suffix = f":{number}" if number is not None else ":1"
    return f"{rel(path, root)}{suffix}"


def run_git(root: Path, *args: str) -> str | None:
    try:
        result = subprocess.run(
            ["git", *args],
            cwd=root,
            text=True,
            stdout=subprocess.PIPE,
            stderr=subprocess.DEVNULL,
            check=False,
        )
    except OSError:
        return None
    return result.stdout if result.returncode == 0 else None


class Checker:
    def __init__(self, root: Path, today: dt.date):
        self.root = root
        self.today = today
        self.results: list[tuple[int, list[tuple[str, str]]]] = []
        self.not_used, self.kept_as_is = self.agent_lists()

    def record(
        self,
        number: int,
        findings: list[tuple[str, str]],
        failures: bool | None = None,
    ) -> None:
        if failures is None:
            failures = any(kind == "failure" for kind, _ in findings)
        self.results.append((number, findings))

    def agent_lists(self) -> tuple[set[str], set[str]]:
        path = self.root / "AGENTS.md"
        if not path.exists():
            return set(), set()
        values: tuple[set[str], set[str]] = (set(), set())
        for line in lines(path):
            for index, prefix in enumerate(("Not used:", "Kept as is:")):
                marker = line.find(prefix)
                if marker >= 0:
                    text = line[marker + len(prefix) :]
                    for item in text.split(","):
                        item = re.sub(r"\s*\([^)]*\)\s*", "", item).strip(" `")
                        if item and item != "(none)":
                            values[index].add(item)
        return values

    def finding(self, kind: str, path: Path, number: int, text: str) -> tuple[str, str]:
        return kind, f"{location(path, self.root, number)}: {text}"

    def check_one(self) -> None:
        path = self.root / "AGENTS.md"
        if not path.is_file():
            self.record(1, [("failure", "AGENTS.md:1: missing AGENTS.md")])
            return
        content = "\n".join(lines(path))
        count_lines = len(lines(path))
        words = len(re.findall(r"\b\w+\b", content))
        found: list[tuple[str, str]] = []
        if count_lines > 140:
            found.append(self.finding("failure", path, 1, f"AGENTS.md has {count_lines} lines (failure above 140)"))
        elif count_lines > 120:
            found.append(self.finding("warning", path, 1, f"AGENTS.md has {count_lines} lines (warning above 120)"))
        if words > 1500:
            found.append(self.finding("failure", path, 1, f"AGENTS.md has {words} words (failure above 1500)"))
        elif words > 1200:
            found.append(self.finding("warning", path, 1, f"AGENTS.md has {words} words (warning above 1200)"))
        match = re.search(r"Aligned to KEEL (\d+\.\d+\.\d+)", content)
        if not match:
            found.append(self.finding("failure", path, 1, "KEEL version stamp is missing"))
        elif match.group(1) != VERSION:
            found.append(self.finding("failure", path, 1, f"The docs check is from KEEL {VERSION}; update it to the version in AGENTS.md"))
        self.record(1, found)

    def check_two(self) -> None:
        paths = list((self.root / "docs").glob("handoff/*.md"))
        main = self.root / "docs" / "HANDOFF.md"
        if main.exists():
            paths.append(main)
        found: list[tuple[str, str]] = []
        for path in paths:
            current = lines(path)
            count = len(current)
            if count > 50:
                found.append(self.finding("failure", path, 1, f"handoff has {count} lines (failure above 50)"))
            elif count > 40:
                found.append(self.finding("warning", path, 1, f"handoff has {count} lines (warning above 40)"))
            in_section = False
            for number, line in enumerate(current, 1):
                if line.startswith("## "):
                    in_section = True
                elif in_section and line.startswith("- ") and not re.match(r"^- \(\d{4}-\d{2}-\d{2}\)", line):
                    found.append(self.finding("failure", path, number, "handoff bullet is missing a (YYYY-MM-DD) date"))
        self.record(2, found)

    def proposed_ranges(self, content: list[str]) -> set[int]:
        proposed: set[int] = set()
        active = False
        for index, line in enumerate(content, 1):
            if line.startswith("> PROPOSED"):
                active = True
            if active:
                proposed.add(index)
            if active and not line.startswith(">") and line.strip():
                proposed.remove(index)
                active = False
        return proposed

    def all_spec_acs(self) -> tuple[set[str], set[str]]:
        path = self.root / "docs" / "SPEC.md"
        if not path.exists():
            return set(), set()
        content = lines(path)
        proposed = self.proposed_ranges(content)
        all_ids = set(re.findall(r"\bAC-\d+\b", "\n".join(content)))
        accepted = set()
        open_questions = False
        for number, line in enumerate(content, 1):
            if line == "## Open questions / assumptions":
                open_questions = True
            if open_questions:
                continue
            if number not in proposed:
                accepted.update(re.findall(r"\bAC-\d+\b", line))
        return all_ids, accepted

    def check_three(self) -> None:
        spec = self.root / "docs" / "SPEC.md"
        release = self.root / "docs" / "RELEASE-CHECKLIST.md"
        found: list[tuple[str, str]] = []
        if not spec.exists() or not release.exists():
            found.append(("failure", "docs/RELEASE-CHECKLIST.md:1: SPEC.md and RELEASE-CHECKLIST.md are required"))
            self.record(3, found)
            return
        all_ids, accepted = self.all_spec_acs()
        release_rows = {
            match.group(1)
            for line in lines(release)
            if (match := re.match(r"\|\s*(AC-\d+)\s*\|", line))
        }
        for identifier in sorted(accepted - release_rows):
            found.append(self.finding("failure", spec, 1, f"{identifier} has no release-checklist row"))
        for identifier in sorted(release_rows - all_ids):
            found.append(self.finding("failure", release, 1, f"{identifier} is not in SPEC.md"))
        self.record(3, found)

    def command_program(self, command: str) -> str | None:
        tokens = command.strip().split()
        while tokens and ("=" in tokens[0] and not tokens[0].startswith(("http:", "https:"))):
            tokens.pop(0)
        if not tokens or tokens[0] == "#":
            return None
        return tokens[0]

    def path_exists(self, value: str, source: Path) -> bool:
        if not value or value.startswith(("/", "~")) or re.match(r"^[A-Za-z]:", value):
            return True
        candidate = self.root / value
        return candidate.exists() or (source.parent / value).exists()

    def check_four(self) -> None:
        found: list[tuple[str, str]] = []
        docs = [self.root / "README.md"] + list((self.root / "docs").rglob("*.md"))
        docs = [p for p in docs if "docs/archive/" not in rel(p, self.root)]
        for path in docs:
            for number, line in enumerate(lines(path), 1):
                for target in re.findall(r"!?\[[^\]]*\]\(([^)]+)\)", line):
                    target = unquote(target.split("#", 1)[0].strip("<>"))
                    if not target or "://" in target or target.startswith("#"):
                        continue
                    if not self.path_exists(target, path):
                        found.append(self.finding("failure", path, number, f"link target does not exist: {target}"))
        architecture = self.root / "docs" / "ARCHITECTURE.md"
        if architecture.exists():
            for number, line in enumerate(lines(architecture), 1):
                if line.startswith("|") and "|" in line:
                    for match in re.findall(r"`([^`]+)`", line):
                        for word in match.split():
                            if not ("/" in word or "." in Path(word).name):
                                continue
                            if any(ch in word for ch in "<>*{") or "..." in word:
                                continue
                            if not self.path_exists(word, architecture):
                                found.append(self.finding("failure", architecture, number, f"area-map path does not exist: {word}"))
                if (program := re.findall(r"`([^`]+)`", line)):
                    if "| Docs |" in line:
                        command = program[-1]
                        executable = self.command_program(command)
                        if executable and "/" not in executable and "\\" not in executable and not shutil_which(executable):
                            found.append(self.finding("failure", architecture, number, f"command program was not found: {executable}"))
        self.record(4, found)

    def check_five(self) -> None:
        found: list[tuple[str, str]] = []
        docs_dir = self.root / "docs"
        if docs_dir.exists():
            for path in docs_dir.rglob("*"):
                if not path.is_file() or "archive" in path.parts[path.parts.index("docs") + 1 :]:
                    continue
                relative = rel(path, self.root)
                if relative in self.kept_as_is:
                    continue
                if path.suffix.lower() not in DOC_SUFFIXES:
                    continue
                parent = path.relative_to(docs_dir).parts[0] if path.relative_to(docs_dir).parts[:-1] else ""
                valid = path.parent == docs_dir and path.name in KNOWN_DOCS
                valid = valid or parent in ALLOWED_DOC_FOLDERS
                if not valid:
                    found.append(self.finding("failure", path, 1, "file is not in the KEEL documentation layout"))
        for path in self.root.iterdir():
            if not path.is_file() or path.name.startswith(".") or path.suffix.lower() not in DOC_SUFFIXES:
                continue
            stem = path.stem
            valid = path.name in KNOWN_ROOT_DOCS or any(stem == item or stem.startswith(item + ".") for item in COMMON_ROOT_DOCS)
            valid = valid or rel(path, self.root) in self.kept_as_is
            valid = valid or path.name.startswith("requirements") or path.name.startswith("constraints")
            if not valid:
                found.append(self.finding("failure", path, 1, "root documentation file is not recognized or kept as is"))
        self.record(5, found)

    def check_six(self) -> None:
        paths = [self.root / "README.md"]
        if (self.root / "docs").exists():
            paths += [p for p in (self.root / "docs").rglob("*.md") if "archive" not in p.parts and "decisions" not in p.parts]
        found: list[tuple[str, str]] = []
        for path in paths:
            if not path.exists() or rel(path, self.root) in self.kept_as_is:
                continue
            content = lines(path)
            first = next((line for line in content if line.strip()), "")
            if path.name == "README.md" and (re.match(r"<[A-Za-z!]", first) or first.startswith(("![", "[!["))):
                continue
            if not re.match(r"> .+: .+", first):
                found.append(self.finding("failure", path, 1, "first line must be a > Project: or > Tracker: header"))
        self.record(6, found)

    def check_seven(self) -> None:
        found: list[tuple[str, str]] = []
        docs = self.root / "docs"
        if docs.exists():
            for path in docs.iterdir():
                if not path.is_file():
                    continue
                for name in KNOWN_DOCS:
                    stem, extension = os.path.splitext(name)
                    pattern = re.compile(rf"^{re.escape(stem)}(?:-|_| |\().+{re.escape(extension)}$", re.I)
                    if pattern.match(path.name):
                        found.append(self.finding("failure", path, 1, f"standard document has a suffixed name: {name}"))
        self.record(7, found)

    def check_eight(self) -> None:
        found: list[tuple[str, str]] = []
        for path in (self.root / "docs" / "SPEC.md", self.root / "docs" / "DESIGN.md"):
            if not path.exists():
                continue
            for number, line in enumerate(lines(path), 1):
                if not line.startswith("> PROPOSED"):
                    continue
                match = re.search(r"\b(\d{4}-\d{2}-\d{2})\b", line)
                if not match:
                    found.append(self.finding("warning", path, number, "PROPOSED block has no date"))
                    continue
                try:
                    date = dt.date.fromisoformat(match.group(1))
                except ValueError:
                    found.append(self.finding("warning", path, number, "PROPOSED block has an invalid date"))
                    continue
                if (self.today - date).days > 14:
                    found.append(self.finding("warning", path, number, "PROPOSED block is older than 14 days"))
        self.record(8, found)

    def check_nine(self) -> None:
        found: list[tuple[str, str]] = []
        paths = [self.root / "AGENTS.md", self.root / "CLAUDE.md", self.root / ".github" / "copilot-instructions.md"]
        paths += list((self.root / "docs").rglob("*.md")) if (self.root / "docs").exists() else []
        secret = re.compile(r"(?:password|secret|api_?key|token)\s*[:=]\s*['\"`* ]*([^\s'\"`*]{8,})", re.I)
        for path in paths:
            if not path.exists():
                continue
            for number, line in enumerate(lines(path), 1):
                match = secret.search(line)
                placeholder = match and match.group(1).upper().startswith(("<", "(", "{", "${", "REPLACE_WITH_", "CHANGE_ME", "YOUR_"))
                if (match and not placeholder) or re.search(r"-----BEGIN .+ PRIVATE KEY-----", line):
                    found.append(self.finding("failure", path, number, "possible secret-shaped assignment"))
        self.record(9, found)

    def check_ten(self) -> None:
        all_ids, accepted = self.all_spec_acs()
        architecture = self.root / "docs" / "ARCHITECTURE.md"
        found: list[tuple[str, str]] = []
        if not architecture.exists():
            return self.record(10, found)
        area_content = "\n".join(lines(architecture))
        tested_ids: set[str] = set()
        for path in self.root.rglob("*"):
            relative = rel(path, self.root)
            if not path.is_file() or not (relative.startswith("tests/") or "/tests/" in f"/{relative}") or path.stat().st_size > 1_000_000:
                continue
            try:
                tested_ids.update(re.findall(r"\bAC-\d+\b", path.read_text(encoding="utf-8")))
                tested_ids.update(re.findall(r"\bAC-\d+\b", path.name))
            except (UnicodeDecodeError, OSError):
                pass
        for identifier in sorted(accepted - tested_ids):
            found.append(self.finding("warning", architecture, 1, f"{identifier} has no named test"))
        for identifier in sorted(tested_ids - all_ids):
            found.append(self.finding("warning", architecture, 1, f"test names unknown {identifier}"))
        if not re.search(r"\|\s*Docs\s*\|", area_content):
            found.append(self.finding("warning", architecture, 1, "area map has no Docs row"))
        self.record(10, found)

    def check_eleven(self) -> None:
        found: list[tuple[str, str]] = []
        for path in (self.root / "docs" / "SPEC.md", self.root / "docs" / "ARCHITECTURE.md"):
            if path.exists() and not any(re.match(r"^Verified: \d{4}-\d{2}-\d{2}$", line) for line in lines(path)):
                found.append(self.finding("warning", path, 3, "no developer-reviewed Verified date"))
        handoff = self.root / "docs" / "HANDOFF.md"
        if handoff.exists():
            for number, line in enumerate(lines(handoff), 1):
                match = re.match(r"Last updated: (\d{4}-\d{2}-\d{2})", line)
                if match:
                    try:
                        if (self.today - dt.date.fromisoformat(match.group(1))).days > 14:
                            found.append(self.finding("warning", handoff, number, "Last updated is older than 14 days"))
                    except ValueError:
                        found.append(self.finding("warning", handoff, number, "Last updated has an invalid date"))
        plan = self.root / "docs" / "PLAN.md"
        if plan.exists():
            for number, line in enumerate(lines(plan), 1):
                if "| In progress |" in line or "| in progress |" in line:
                    dates = re.findall(r"\b\d{4}-\d{2}-\d{2}\b", line)
                    if dates and (self.today - dt.date.fromisoformat(dates[-1])).days > 14:
                        found.append(self.finding("warning", plan, number, "In progress work board row is older than 14 days"))
        self.record(11, found)

    def check_twelve(self) -> None:
        found: list[tuple[str, str]] = []
        spec = self.root / "docs" / "SPEC.md"
        if spec.exists():
            content = lines(spec)
            open_index = next((i for i, line in enumerate(content) if line == "## Open questions / assumptions"), None)
            if open_index is not None:
                for number, line in enumerate(content[open_index + 1 :], open_index + 2):
                    if line.startswith("- ") and not re.match(r"- \*\*Q-\d+:\*\*", line):
                        found.append(self.finding("warning", spec, number, "open-question bullet has no Q-n ID"))
        plan = self.root / "docs" / "PLAN.md"
        if plan.exists() and len(lines(plan)) > 150:
            found.append(self.finding("warning", plan, 1, "PLAN.md is longer than 150 lines; roll Done rows into a milestone file"))
        self.record(12, found)

    def run(self) -> bool:
        checks = [
            self.check_one,
            self.check_two,
            self.check_three,
            self.check_four,
            self.check_five,
            self.check_six,
            self.check_seven,
            self.check_eight,
            self.check_nine,
            self.check_ten,
            self.check_eleven,
            self.check_twelve,
        ]
        for check in checks:
            check()
        failures = [item for _, findings in self.results for item in findings if item[0] == "failure"]
        warnings = [item for _, findings in self.results for item in findings if item[0] == "warning"]
        passed = sum(1 for _, findings in self.results if not any(item[0] == "failure" for item in findings))
        output = [
            HEADER,
            f"Date: {self.today.isoformat()}",
            f"Result: {'FAIL' if failures else 'PASS'}",
            f"Checks: {len(self.results)} run, {passed} passed, {len(failures)} failed; {len(warnings)} warnings, {len(failures)} failures",
        ]
        for number, findings in self.results:
            if any(kind == "failure" for kind, _ in findings):
                state = "fail"
            elif findings:
                state = "pass with warnings"
            else:
                state = "pass"
            output.append(f"- Check {number} ({TITLES[number]}): {state}")
        for number, findings in self.results:
            for kind, text in findings:
                output.append(f"- {kind} (check {number}): {text}")
        reports = self.root / "test-results"
        reports.mkdir(exist_ok=True)
        (reports / "docs.md").write_text("\n".join(output) + "\n", encoding="utf-8")
        status = self.status_report(bool(failures), warnings, output[-1] if failures else output[3])
        (reports / "status.md").write_text(status, encoding="utf-8")
        print("\n".join(output))
        return not failures

    def status_report(self, failed: bool, warnings: list[tuple[str, str]], summary: str) -> str:
        if failed and any(find.startswith("AGENTS.md") for _, find in warnings):
            return "No report: AGENTS.md stopped the docs check.\n"
        handoff = self.root / "docs" / "HANDOFF.md"
        next_items: list[str] = []
        waiting: list[str] = []
        if handoff.exists():
            current: list[str] | None = None
            for line in lines(handoff):
                if line == "## Next":
                    current = next_items
                elif line == "## Waiting":
                    current = waiting
                elif line.startswith("## "):
                    current = None
                elif current is not None and line.startswith("- "):
                    current.append(line)
        _, accepted = self.all_spec_acs()
        release = self.root / "docs" / "RELEASE-CHECKLIST.md"
        release_text = release.read_text(encoding="utf-8") if release.exists() else ""
        pass_count = len(re.findall(r"\|\s*Pass(?:\s|\|)", release_text, re.I))
        fail_count = len(re.findall(r"\|\s*Fail(?:\s|\|)", release_text, re.I))
        not_run = release_text.count("Not run:")
        parts = [
            "# Project status",
            "## Next",
            *(next_items or ["- (none)"]),
            "",
            "## Waiting for the developer",
            *(waiting or ["- (none)"]),
            f"- Accepted ACs: {len(accepted)}",
            "",
            "## Stale",
            *(f"- {text}" for _, text in warnings),
            *([] if warnings else ["- (none)"]),
            "",
            "## Release readiness",
            f"- Requirement checks: {pass_count} passed, {fail_count} failed, {not_run} not run.",
            f"- Docs check: {'FAIL' if failed else 'PASS'} ({summary})",
            "",
        ]
        return "\n".join(parts)


def shutil_which(program: str) -> str | None:
    path = os.environ.get("PATH", "")
    candidates = path.split(os.pathsep) if path else []
    extensions = [""] if os.name != "nt" else ["", ".exe", ".cmd", ".bat"]
    for directory in candidates:
        for extension in extensions:
            candidate = Path(directory) / f"{program}{extension}"
            if candidate.is_file():
                return str(candidate)
    return None


def main() -> int:
    args = parse_args()
    root = find_root(args.root if args.root else Path(__file__).parent)
    today = dt.date.fromisoformat(args.today) if args.today else dt.date.today()
    checker = Checker(root, today)
    return 0 if checker.run() else 1


if __name__ == "__main__":
    raise SystemExit(main())
