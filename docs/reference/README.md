# Lidra documentation

This folder is the source of Lidra's documentation: 140 pages in 13 sections, written
against Lidra 0.2.0. It is the one reference that is kept up to date. A change to the
language, the library or the tool changes the page here in the same pull request.

Start reading at [What is Lidra](content/start/overview.md).

| Section | Folder | Holds |
| --- | --- | --- |
| Get started | [content/start](content/start) | Overview, install, first program, a tour, two worked projects |
| Language guide | [content/guide](content/guide) | Teaching chapters, from intent to memory |
| Language reference | [content/reference](content/reference) | The specification: grammar, static rules, run-time behavior |
| Standard library | [content/library](content/library) | Every type and function, with its signature and an example |
| Screens | [content/screens](content/screens) | Views, elements, layout, looks, motion, media, screen tests |
| Platforms | [content/platforms](content/platforms) | Terminal, browser, window, Android, WebAssembly, systems |
| Other languages | [content/interop](content/interop) | Using JavaScript, Python, Java, Rust, Go and C libraries, and being called from them |
| Packages | [content/packages](content/packages) | The project file, Lidra packages, publishing, security |
| Testing | [content/testing](content/testing) | Tests, stand-ins, mocks, recordings, coverage, race tests |
| The lidra tool | [content/tool](content/tool) | One page per command, messages, environment |
| For AI agents | [content/agents](content/agents) | The kit, the MCP server, tools in your own app |
| Project | [content/project](content/project) | What works today, releases, license, contributing |

## What is here

| Path | Is |
| --- | --- |
| `nav.txt` | The sections and pages in order. A page that is not listed is not built |
| `content/<section>/<page>.md` | One page: front matter with `title` and `summary`, then Markdown |
| `examples/<section>/<page>/` | The programs behind that page's code blocks and output, as they were run |
| `WRITING.md` | How pages are written: voice, page shapes, Markdown rules, grammar notation |
| `site/build.py`, `site/static/` | Turns the pages into a website of static files |

## Changing a page

1. Edit the Markdown file. Follow [WRITING.md](WRITING.md).
2. Run every example you add or change with the tool built from your branch, keep it under
   `examples/`, and paste the tool's real output. `lidra check` rewrites a file into Lidra's
   layout, so run it only on your own example files.
3. A new page also needs a line in `nav.txt`.
4. Build the site and look at the page.

## Building the site

```
pip install markdown-it-py mdit-py-plugins
python3 docs/reference/site/build.py
```

The site is written to `docs/reference/site/out` (not kept in Git): `index.html`, one HTML
fragment per page under `pages/`, `nav.json` and `search.json`. Any web host can serve the
folder. Links between pages are written as relative `.md` links in the sources, so they
also work when the files are read on GitHub.

## Marks

A `:::planned` box marks what is designed and approved but not in the released version, and
says what the released version does instead. Remove the box in the pull request that
builds the feature.
