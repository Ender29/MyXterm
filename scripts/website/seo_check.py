#!/usr/bin/env python3
"""SEO lint for the built website (website/): the checks i18n.py check does not already do.

i18n.py check covers title/description length in translations, hreflang clusters and canonicals. This script adds,
for every page a search engine may index (no `noindex`):

- a non-empty <title>, a meta description and a canonical link; one <h1>;
- no two indexable pages of the same language share a title or a meta description;
- every JSON-LD block parses, and every "softwareVersion" equals release.RELEASE;
- every <img> has an alt attribute (alt="" is allowed for decoration);
- every root-relative link (href="/...") resolves to a file, a folder index or a website/_redirects rule;
- sitemap.xml lists only existing, indexable pages, and every indexable page is in it;
- robots.txt does not disallow the site and names the sitemap.

Exit status 1 lists every problem. Standard library only.

    python3 scripts/website/seo_check.py [website-dir]
"""
from __future__ import annotations

import collections
import html.parser
import json
import pathlib
import re
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import release  # noqa: E402

BASE = "https://myxterm.org"
# Pages that are served but are not meant for search results (no sitemap entry, may lack a canonical).
NOT_INDEXED = {"404.html", "releases.html"}  # by file name, in every language
VERIFICATION = re.compile(r"^(yandex_[0-9a-f]+|google[0-9a-f]+)\.html$")  # search-console ownership files
HISTORY = {"docs/changelog.html"}  # lists every release with its own softwareVersion
LANGS = ("ru", "uk", "de", "fr", "es", "pt-br")


class Page(html.parser.HTMLParser):
    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.title = None
        self._in_title = False
        self._in_jsonld = False
        self._jsonld_buf = []
        self.jsonld = []
        self.description = None
        self.canonical = None
        self.noindex = False
        self.h1 = 0
        self.imgs_without_alt = 0
        self.hrefs = []

    def handle_starttag(self, tag, attrs):
        a = dict(attrs)
        if tag == "title":
            self._in_title = True
            self.title = ""
        elif tag == "meta":
            if a.get("name") == "description":
                self.description = (a.get("content") or "").strip()
            elif a.get("name") == "robots" and "noindex" in (a.get("content") or ""):
                self.noindex = True
        elif tag == "link" and a.get("rel") == "canonical":
            self.canonical = a.get("href")
        elif tag == "h1":
            self.h1 += 1
        elif tag == "img" and "alt" not in a:
            self.imgs_without_alt += 1
        elif tag == "a" and a.get("href"):
            self.hrefs.append(a["href"])
        elif tag == "script" and a.get("type") == "application/ld+json":
            self._in_jsonld = True
            self._jsonld_buf = []

    def handle_endtag(self, tag):
        if tag == "title":
            self._in_title = False
        elif tag == "script" and self._in_jsonld:
            self._in_jsonld = False
            self.jsonld.append("".join(self._jsonld_buf))

    def handle_data(self, data):
        if self._in_title:
            self.title += data
        if self._in_jsonld:
            self._jsonld_buf.append(data)


def url_of(rel: str) -> str:
    """The canonical URL path a file is served at (Cloudflare Pages drops .html and index.html)."""
    rel = rel.replace("\\", "/")
    if rel.endswith("index.html"):
        return "/" + rel[: -len("index.html")]
    return "/" + rel[: -len(".html")]


def redirect_sources(site: pathlib.Path) -> list[str]:
    out = []
    path = site / "_redirects"
    if path.exists():
        for line in path.read_text(encoding="utf-8").splitlines():
            line = line.strip()
            if line and not line.startswith("#"):
                out.append(line.split()[0])
    return out


def resolves(site: pathlib.Path, path: str, redirects: list[str]) -> bool:
    path = path.split("#", 1)[0].split("?", 1)[0]
    if not path or path == "/":
        return True
    for src in redirects:
        if src == path or (src.endswith("/*") and path.startswith(src[:-1])):
            return True
    target = site / path.lstrip("/")
    if target.is_file():
        return True
    if path.endswith("/"):
        return (target / "index.html").is_file()
    return target.with_name(target.name + ".html").is_file() or (target / "index.html").is_file()


def lang_of(rel: str) -> str:
    first = rel.split("/", 1)[0]
    return first if first in LANGS else "en"


def main(site: pathlib.Path) -> int:
    problems: list[str] = []
    redirects = redirect_sources(site)
    pages: dict[str, Page] = {}
    for f in sorted(site.rglob("*.html")):
        rel = f.relative_to(site).as_posix()
        if rel.startswith(("assets/", "i18n/")) or VERIFICATION.match(f.name):
            continue
        p = Page()
        p.feed(f.read_text(encoding="utf-8"))
        pages[rel] = p

    indexable = {rel for rel, p in pages.items() if not p.noindex and pathlib.PurePosixPath(rel).name not in NOT_INDEXED}
    titles = collections.defaultdict(list)
    descs = collections.defaultdict(list)
    want_version = release.RELEASE.removeprefix("v")

    for rel, p in pages.items():
        for i, block in enumerate(p.jsonld):
            try:
                data = json.loads(block)
            except ValueError as e:
                problems.append(f"{rel}: JSON-LD block {i + 1} does not parse: {e}")
                continue
            if rel.split("/", 1)[-1] in HISTORY or rel in HISTORY:
                continue
            for v in re.findall(r'"softwareVersion":\s*"([^"]*)"', json.dumps(data)):
                if v != want_version:
                    problems.append(f"{rel}: softwareVersion {v!r}, release.RELEASE is {want_version!r}")
        if p.imgs_without_alt:
            problems.append(f"{rel}: {p.imgs_without_alt} <img> without an alt attribute")
        for href in p.hrefs:
            if href.startswith("/") and not href.startswith("//") and not resolves(site, href, redirects):
                problems.append(f"{rel}: broken internal link {href}")
        if rel not in indexable:
            continue
        if not (p.title or "").strip():
            problems.append(f"{rel}: no <title>")
        if not p.description:
            problems.append(f"{rel}: no meta description")
        if not p.canonical:
            problems.append(f"{rel}: no canonical link")
        elif p.canonical != BASE + url_of(rel):
            problems.append(f"{rel}: canonical {p.canonical} is not {BASE + url_of(rel)}")
        if p.h1 != 1:
            problems.append(f"{rel}: {p.h1} <h1> elements (want exactly 1)")
        lang = lang_of(rel)
        if p.title:
            titles[(lang, p.title.strip())].append(rel)
        if p.description:
            descs[(lang, p.description)].append(rel)

    for (lang, t), rels in titles.items():
        if len(rels) > 1:
            problems.append(f"duplicate title ({lang}) {t!r}: {', '.join(rels)}")
    for (lang, d), rels in descs.items():
        if len(rels) > 1:
            problems.append(f"duplicate meta description ({lang}) {d[:60]!r}...: {', '.join(rels)}")

    sitemap = site / "sitemap.xml"
    listed = set(re.findall(r"<loc>([^<]+)</loc>", sitemap.read_text(encoding="utf-8"))) if sitemap.exists() else set()
    by_url = {BASE + url_of(rel): rel for rel in pages}
    for loc in sorted(listed):
        rel = by_url.get(loc)
        if rel is None:
            problems.append(f"sitemap.xml: {loc} has no page")
        elif rel not in indexable:
            problems.append(f"sitemap.xml: {loc} is not indexable (noindex or excluded)")
    for rel in sorted(indexable):
        if BASE + url_of(rel) not in listed:
            problems.append(f"{rel}: indexable but missing from sitemap.xml")

    robots = (site / "robots.txt").read_text(encoding="utf-8") if (site / "robots.txt").exists() else ""
    if re.search(r"^Disallow:\s*/\s*$", robots, re.M):
        problems.append("robots.txt: a rule disallows the whole site")
    if f"Sitemap: {BASE}/sitemap.xml" not in robots:
        problems.append("robots.txt: no Sitemap line")

    for line in problems:
        print(line)
    print(f"seo_check: {len(pages)} pages, {len(indexable)} indexable, {len(problems)} problem(s)")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else HERE.parent.parent / "website"))
