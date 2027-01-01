#!/usr/bin/env python3
"""Builds the Lidra documentation site from content/*.md into site/out.

    pip install markdown-it-py mdit-py-plugins
    python3 docs/reference/site/build.py

Reads nav.txt for the order of sections and pages. Writes index.html, site.css,
site.js, nav.json, search.json and one HTML fragment per page under pages/.
"""
import html
import json
import re
import shutil
from pathlib import Path

from markdown_it import MarkdownIt
from mdit_py_plugins.container import container_plugin

ROOT = Path(__file__).resolve().parent.parent
CONTENT = ROOT / "content"
OUT = ROOT / "site" / "out"
STATIC = ROOT / "site" / "static"

KEYWORDS = set("""access action after ai and app as asking break bug choice const continue device doing
else ends error exactly exits export fail fails fn for freed from goal guess if import in include is jobs keeps
keyed like match mock module needs not on or own packages project recursive return rule saved scripts shared
shows skipped speed state step swap test tests to together try type typing typings unsafe untested until var
view while with work real any by builds publishes version exports features""".split())
ATOMS = {"true", "false", "None", "Some"}


def route(slug):
    return slug.replace("/", "-")


def anchor(text):
    text = re.sub(r"`", "", text.strip().lower())
    text = re.sub(r"[^\w\- ]", "", text)
    return text.replace(" ", "-")


def read_nav():
    sections, current = [], None
    for line in (ROOT / "nav.txt").read_text().splitlines():
        if line.startswith("## "):
            current = {"title": line[3:].strip(), "pages": []}
            sections.append(current)
        elif "|" in line and not line.startswith("#"):
            slug = line.split("|")[0].strip()
            current["pages"].append(slug)
    return sections


def front_matter(text):
    match = re.match(r"---\n(.*?)\n---\n", text, flags=re.S)
    meta = {}
    for line in match.group(1).splitlines():
        key, _, value = line.partition(":")
        value = value.strip()
        if len(value) > 1 and value[0] == value[-1] and value[0] in "\"'":
            value = value[1:-1].replace('\\"', '"')
        meta[key.strip()] = value
    return meta, text[match.end():]


def span(kind, text):
    return f'<span class="t-{kind}">{html.escape(text)}</span>'


LIDRA_TOKEN = re.compile(r'''
    (?P<text>"(?:\\.|[^"\\])*")
  | (?P<number>\b\d[\d_]*(?:\.\d+)?\b)
  | (?P<word>[A-Za-z_][A-Za-z0-9_]*)
  | (?P<other>.)
''', re.X | re.S)


def lidra_text(literal):
    out, last = [], 0
    for match in re.finditer(r"\{[^{}\"]*\}", literal):
        out.append(span("text", literal[last:match.start()]))
        out.append(span("insert", match.group(0)))
        last = match.end()
    out.append(span("text", literal[last:]))
    return "".join(out)


def highlight_lidra(code):
    out = []
    for match in LIDRA_TOKEN.finditer(code):
        kind, value = match.lastgroup, match.group(0)
        if kind == "text":
            out.append(lidra_text(value))
        elif kind == "number":
            out.append(span("number", value))
        elif kind == "word":
            if value in KEYWORDS:
                out.append(span("key", value))
            elif value in ATOMS or value[0].isupper():
                out.append(span("type", value))
            else:
                out.append(html.escape(value))
        else:
            out.append(html.escape(value))
    return "".join(out)


def highlight_console(code):
    lines = []
    for line in code.split("\n"):
        if line.startswith("$ "):
            lines.append('<span class="t-prompt">$ </span>' + span("command", line[2:]))
        else:
            lines.append(html.escape(line))
    return "\n".join(lines)


def highlight_grammar(code):
    return "".join(
        span("text", part) if part.startswith('"') else
        re.sub(r"\b([A-Z][A-Za-z]+)\b", lambda m: span("type", m.group(1)), html.escape(part))
        for part in re.split(r'("(?:\\.|[^"\\])*")', code))


LABELS = {"lidra": "Lidra", "console": "Console", "text": "Output", "grammar": "Grammar", "js": "JavaScript",
          "python": "Python", "java": "Java", "kotlin": "Kotlin", "rust": "Rust", "go": "Go", "c": "C",
          "json": "JSON", "sh": "Shell", "html": "HTML", "css": "CSS"}


def make_markdown(slug, headings):
    md = MarkdownIt("commonmark").enable("table")
    for kind in ("note", "warning", "planned", "why"):
        title = {"note": "Note", "warning": "Warning", "planned": "Not in Lidra 0.2.0", "why": "Why"}[kind]

        def render(self, tokens, idx, options, env, kind=kind, title=title):
            if tokens[idx].nesting == 1:
                return f'<aside class="box box-{kind}"><p class="box-title">{title}</p>\n'
            return "</aside>\n"
        md.use(container_plugin, kind, render=render)

    seen = {}

    def heading_open(self, tokens, idx, options, env):
        token, inline = tokens[idx], tokens[idx + 1]
        base = anchor(inline.content)
        count = seen.get(base, 0)
        seen[base] = count + 1
        ident = base if count == 0 else f"{base}-{count}"
        level = int(token.tag[1])
        headings.append({"level": level, "id": ident, "text": re.sub(r"`", "", inline.content)})
        return f'<{token.tag} id="{html.escape(ident)}">'

    def heading_close(self, tokens, idx, options, env):
        ident = headings[-1]["id"]
        return f'<a class="mark" href="#{route(slug)}--{html.escape(ident)}" aria-label="Link to this section">#</a></{tokens[idx].tag}>\n'

    def fence(self, tokens, idx, options, env):
        token = tokens[idx]
        lang = token.info.strip().split()[0] if token.info.strip() else "text"
        code = token.content.rstrip("\n")
        if lang == "lidra":
            body = highlight_lidra(code)
        elif lang == "console":
            body = highlight_console(code)
        elif lang == "grammar":
            body = highlight_grammar(code)
        else:
            body = html.escape(code)
        label = LABELS.get(lang, lang)
        return (f'<figure class="code code-{html.escape(lang)}"><figcaption>{label}'
                f'<button type="button" class="copy">Copy</button></figcaption>'
                f'<pre><code>{body}</code></pre></figure>\n')

    def link_open(self, tokens, idx, options, env):
        token = tokens[idx]
        href = token.attrGet("href") or ""
        if href.startswith("http"):
            return f'<a href="{html.escape(href)}" rel="noopener">'
        path, _, frag = href.partition("#")
        if path:
            target = (Path(slug).parent / path).as_posix()
            parts = []
            for part in target.split("/"):
                if part == "..":
                    parts.pop()
                elif part != ".":
                    parts.append(part)
            target = route("/".join(parts)[:-3])
        else:
            target = route(slug)
        return f'<a href="#{target}{"--" + frag if frag else ""}">'

    def table_open(self, tokens, idx, options, env):
        return '<div class="table"><table>\n'

    def table_close(self, tokens, idx, options, env):
        return "</table></div>\n"

    md.add_render_rule("heading_open", heading_open)
    md.add_render_rule("heading_close", heading_close)
    md.add_render_rule("fence", fence)
    md.add_render_rule("link_open", link_open)
    md.add_render_rule("table_open", table_open)
    md.add_render_rule("table_close", table_close)
    return md


def search_parts(slug, title, summary, body):
    """One record per section of a page: [route, anchor, page title, heading, text]."""
    plain = re.sub(r"^:::.*$", "", body, flags=re.M)
    plain = re.sub(r"```\w*\n", "", plain).replace("```", "")
    parts, heading, ident, lines = [], "", "", [summary]

    def flush():
        text = re.sub(r"\[([^\]]+)\]\([^)]+\)", r"\1", " ".join(lines))
        text = re.sub(r"[`*|]|^-+$", " ", text)
        text = re.sub(r"\s+", " ", text).strip()
        if text or heading:
            parts.append([route(slug), ident, title, heading, text[:1400]])

    for line in plain.splitlines():
        match = re.match(r"^(#{2,3}) (.+)$", line)
        if match:
            flush()
            heading, ident, lines = match.group(2).replace("`", ""), anchor(match.group(2)), []
        else:
            lines.append(line)
    flush()
    return parts


def main():
    if OUT.exists():
        shutil.rmtree(OUT)
    (OUT / "pages").mkdir(parents=True)
    sections = read_nav()
    nav, search, order = [], [], []
    for section in sections:
        entry = {"title": section["title"], "pages": []}
        for slug in section["pages"]:
            meta, body = front_matter((CONTENT / f"{slug}.md").read_text())
            headings = []
            rendered = make_markdown(slug, headings).render(body)
            words = len(body.split())
            page = {"route": route(slug), "slug": slug, "title": meta["title"], "summary": meta.get("summary", ""),
                    "minutes": max(1, round(words / 230)),
                    "toc": [h for h in headings if h["level"] == 2]}
            (OUT / "pages" / f"{route(slug)}.html").write_text(rendered)
            entry["pages"].append(page)
            order.append(page["route"])
            search.extend(search_parts(slug, meta["title"], meta.get("summary", ""), body))
        nav.append(entry)
    (OUT / "nav.json").write_text(json.dumps(nav, ensure_ascii=False))
    (OUT / "search.json").write_text("[\n" + ",\n".join(json.dumps(r, ensure_ascii=False) for r in search) + "\n]\n")
    for name in ("index.html", "site.css", "site.js"):
        shutil.copy(STATIC / name, OUT / name)
    total = sum(len(s["pages"]) for s in nav)
    print(f"{total} pages, {len(search)} search records, "
          f"{sum(f.stat().st_size for f in OUT.rglob('*') if f.is_file()) // 1024} KB")


if __name__ == "__main__":
    main()
