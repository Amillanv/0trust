"""Make the pull request comment from the answer of the review model.

The model must give a quote for each finding. This program keeps a finding only if its quote
is in the text that the model got. Thus a finding about text that does not exist is deleted.
The exit status is 1 if a HIGH finding stays, or if the answer does not have the JSON form.

Use: review.py <response.json> <context.txt> <mark id>
"""

import json
import re
import sys
from pathlib import Path

CHECKS = ("purpose", "verdict", "guardrail", "tests", "code", "claim")
LEVELS = ("HIGH", "MEDIUM", "LOW")
MIN_QUOTE = 20
CURVED = str.maketrans({"“": '"', "”": '"', "‘": "'", "’": "'"})


def plain(text: str) -> str:
    """Return text with single spaces and straight quote marks."""
    return re.sub(r"\s+", " ", text.translate(CURVED)).strip()


def safe(text: object, limit: int = 500) -> str:
    """Return text of the model as one line that cannot make a mention, a link, or HTML.

    Text in a pull request can change what the model writes. This comment must not let that
    text send a notification or show a link to a reader.
    """
    line = plain(str(text))[:limit]
    for old, new in (("@", "(at)"), ("](", "] ("), ("://", ": //"), ("<", "&lt;")):
        line = line.replace(old, new)
    return line


def quote_forms(text: object) -> list[str]:
    """Return the forms of a quote that can be in a known line.

    A model frequently copies the "+" or the "-" at the start of a diff line. That does not
    make a quote wrong. Thus we look for the quote with and without that sign.
    """
    quote = plain(str(text))
    forms = (quote, plain(re.sub(r"^[+-]", "", quote)))
    return [form for form in forms if len(form) >= MIN_QUOTE]


def known_lines(context: str, mark_id: str) -> list[str]:
    """Return each line that a quote can come from.

    In the DIFF part, that is a line that the pull request adds, deletes, or keeps: a deleted
    check is a change to review. In the other parts, that is each line.
    """
    lines, in_diff = [], False
    for line in context.splitlines():
        if line.startswith("<<<") and line.endswith(f" {mark_id}>>>"):
            in_diff = line.startswith("<<<DIFF ")
        elif not in_diff:
            lines.append(plain(line))
        elif not line.startswith(("+++", "---", "@@", "diff ", "index ")):
            lines.append(plain(line[1:]))
    return lines


def keep(findings: list, context: str, mark_id: str) -> tuple[list[dict], int]:
    """Return the findings whose quote is in one known line, and the number of deleted findings."""
    lines = known_lines(context, mark_id)
    kept = []
    for finding in findings:
        forms = quote_forms(finding.get("quote", "")) if isinstance(finding, dict) else []
        found = [form for form in forms if any(form in line for line in lines)]
        if found:
            finding["quote"] = found[0]  # The comment shows the form that is in the text.
            kept.append(finding)
        else:
            # The log of the workflow shows what was deleted. The comment does not.
            print(f"deleted: {str(finding)[:300]}", file=sys.stderr)
    return kept, len(findings) - len(kept)


def render(answer: dict, context: str, mark_id: str) -> tuple[str, bool]:
    """Return the comment as Markdown, and True if a HIGH finding stays."""
    findings, deleted = keep(answer.get("findings", []), context, mark_id)
    for finding in findings:
        if finding.get("check") not in CHECKS:
            finding["check"] = "other"
        if finding.get("level") not in LEVELS:
            finding["level"] = "HIGH"  # A level that is not known gets the most strict level.
    lines = [
        f"**Findings: {len(findings)}.** Deleted because the quote is not in the text: {deleted}.",
        "",
    ]
    for check in (*CHECKS, "other"):
        of_check = [finding for finding in findings if finding["check"] == check]
        of_check.sort(key=lambda finding: LEVELS.index(finding["level"]))
        if of_check:
            lines += [f"#### {check}", ""]
        for finding in of_check:
            # The quote is in a code block: it shows as text, and it cannot make a mention.
            quote = finding["quote"][:300].replace("```", "'''")
            lines += [
                f"- **{finding['level']}** `{safe(finding.get('file', ''), 200).replace('`', '')}`",
                "  ```",
                f"  {quote}",
                "  ```",
                f"  {safe(finding.get('problem', ''))} **Action:** {safe(finding.get('action', ''))}",
                "",
            ]
    for title, key in (("Examined", "examined"), ("Weakest part", "weakest"), ("Test", "test")):
        lines += ["", f"**{title}.** {safe(answer.get(key, ''))}"]
    return "\n".join(lines) + "\n", any(finding["level"] == "HIGH" for finding in findings)


def main(response_path: str, context_path: str, mark_id: str) -> int:
    """Print the comment. Return the exit status."""
    context = Path(context_path).read_text(encoding="utf-8", errors="replace")
    try:
        response = json.loads(Path(response_path).read_text(encoding="utf-8"))
        comment, high = render(json.loads(response["choices"][0]["message"]["content"]), context, mark_id)
    except (json.JSONDecodeError, AttributeError, KeyError, IndexError, TypeError):
        # We do not show an answer that the quote check did not read.
        print("**Result: FAIL.** The model did not give the JSON form. There is no review. Run the workflow again.")
        return 1
    print(comment)
    if high:
        print("**Result: FAIL.** A HIGH finding stays. Repair it, or the owner decides that it is wrong.")
    return int(high)


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:4]))
