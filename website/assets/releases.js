// MyXterm website: reads the public GitHub Releases API (no token) and fills
//  - the per-platform download buttons on /download and the per-system pages (#platforms): only PUBLISHED releases,
//    the newest stable one, or while none has the file, the newest release candidate (a v* pre-release);
//  - the "Preview builds" section on /download (#preview-list): the newest per-commit `preview-<sha>` build, the
//    only place those builds are offered;
//  - the release list on /releases (#release-list).
// Remote data is untrusted: it is only ever inserted with textContent, and links are accepted only
// when they point into this repository's GitHub releases.
// The selection logic (plan) is plain functions with no DOM, tested by scripts/website/releases.test.cjs.
// Every visible sentence comes from STRINGS below. A translated page overrides them with a JSON data block
// <script type="application/json" id="ui-strings"> written by scripts/website/i18n.py (keys missing there stay
// English). {name} placeholders are filled with text or with a link node. The table must stay valid JSON: i18n.py
// reads it between the i18n:strings markers.
(function () {
  "use strict";

  // i18n:strings:begin
  var STRINGS = {
    "download": "Download",
    "download_aria": "Download {name}",
    "preview_plate": "PREVIEW",
    "candidate_plate": "RC",
    "candidate_note": "Release candidate (pre-release): no stable release has this file yet",
    "sha256": "SHA-256 {hash}",
    "check_failed": "Couldn't check GitHub.",
    "open_releases": "Open GitHub Releases",
    "not_released": "Not released yet",
    "see_build": "see build from source",
    "card_error": "Couldn't check GitHub for files. {link}",
    "card_empty": "Not released yet. {link}",
    "card_empty_formats": "Not released yet. Formats when released: {formats}. {link}",
    "build_from_source": "Build from source",
    "card_missing": "Not published yet: {list}.",
    "nothing_published": "Nothing published on GitHub Releases yet.",
    "use_build": "Use {link}.",
    "build_from_source_lower": "build from source",
    "latest_release": "Latest release: {name}",
    "release_meta": "({tag}, {date})",
    "no_stable": "No stable release yet.",
    "newest_candidate": "Newest release candidate: {name}",
    "preview_newest": "Newest preview build (untested, not a release): {name}",
    "preview_none": "No preview build on GitHub Releases right now.",
    "release_notes": "release notes",
    "release_fallback": "release",
    "rate_limited": "GitHub's API limit for your network was reached; try again in a few minutes.",
    "api_error": "GitHub answered with an error ({status}).",
    "load_failed": "The release list could not be loaded (offline, or blocked by the network).",
    "no_fetch": "This browser can't read the release list. {link}",
    "list_build_meantime": "{link} in the meantime.",
    "entries_one": "{n} entry on GitHub Releases, newest first. Entries marked PREVIEW are test builds, not releases.",
    "entries_few": "{n} entries on GitHub Releases, newest first. Entries marked PREVIEW are test builds, not releases.",
    "entries_many": "{n} entries on GitHub Releases, newest first. Entries marked PREVIEW are test builds, not releases.",
    "entries_other": "{n} entries on GitHub Releases, newest first. Entries marked PREVIEW are test builds, not releases.",
    "release_title_fallback": "Release",
    "no_files": "No files attached.",
    "size_units": "B KB MB GB",
    "decimal_separator": ".",
    "date": "{y}-{m}-{d}"
  };
  // i18n:strings:end
  var UI = {};
  var LANG = "en";

  // The string for key with its {placeholders} filled: a list of strings, plus nodes where a value is a node.
  function parts(key, vars) {
    var s = Object.prototype.hasOwnProperty.call(UI, key) ? UI[key] : STRINGS[key];
    if (typeof s !== "string") s = key;
    var out = [];
    var re = /\{([a-z_]+)\}/g, pos = 0, m;
    while ((m = re.exec(s))) {
      if (m.index > pos) out.push(s.slice(pos, m.index));
      var v = vars && Object.prototype.hasOwnProperty.call(vars, m[1]) ? vars[m[1]] : m[0];
      out.push(typeof v === "string" || typeof v === "number" ? String(v) : v);
      pos = re.lastIndex;
    }
    if (pos < s.length) out.push(s.slice(pos));
    return out;
  }

  function t(key, vars) {
    return parts(key, vars).map(function (x) { return typeof x === "string" ? x : ""; }).join("");
  }

  // Page-provided strings: only known keys with string values are taken.
  function setStrings(obj, lang) {
    UI = {};
    if (obj && typeof obj === "object") {
      Object.keys(obj).forEach(function (k) {
        if (typeof obj[k] === "string" && Object.prototype.hasOwnProperty.call(STRINGS, k)) UI[k] = obj[k];
      });
    }
    LANG = typeof lang === "string" && lang ? lang : "en";
  }

  // entries_<plural category> for n in the page language (one, few, many, other), else entries_other.
  function plural(n) {
    var cat = n === 1 ? "one" : "other";
    try { cat = new Intl.PluralRules(LANG).select(n); } catch (e) { /* keep the English rule */ }
    var key = "entries_" + cat;
    return Object.prototype.hasOwnProperty.call(UI, key) || Object.prototype.hasOwnProperty.call(STRINGS, key) ? key : "entries_other";
  }

  var REPO = "adramelech/MyXterm";
  var API = "https://api.github.com/repos/" + REPO + "/releases?per_page=30";
  var RELEASES_PAGE = "https://github.com/" + REPO + "/releases";
  var DOWNLOAD_PREFIX = "https://github.com/" + REPO + "/releases/download/";
  var CACHE_KEY = "myxterm-releases-v2";
  var CACHE_MS = 10 * 60 * 1000; // unauthenticated API: 60 requests per hour per IP

  var ARM = /(arm64|aarch64)/i;
  var X64 = /(x86_64|x64|amd64)/i;
  // Symbol, debug and signature files are never offered as a download button.
  var EXCLUDE = /(dsym|\.pdb|[-_.]pdb[-_.]|symbols?|debug|dbgsym|debuginfo|\.sig$|\.asc$|\.sha256$)/i;

  // Slot -> architecture rule + ordered name patterns. The release workflow must produce matching names.
  var SLOTS = {
    "win-zip": { arch: "x64", patterns: [/windows.*\.zip$/i] },
    "win-msi": { arch: "x64", patterns: [/windows.*\.msi$/i, /\.msi$/i] },
    "mac-arm": { arch: "arm64", patterns: [/macos.*\.dmg$/i, /macos.*\.zip$/i] },
    "mac-intel": { arch: "x64", patterns: [/macos.*\.dmg$/i, /macos.*\.zip$/i] },
    "deb": { arch: "x64", patterns: [/\.deb$/i] },
    "rpm": { arch: "x64", patterns: [/\.rpm$/i] },
    "appimage": { arch: "x64", patterns: [/\.AppImage$/i] },
    "tar": { arch: "x64", patterns: [/linux.*\.tar\.gz$/i] },
    // 64-bit ARM Linux (#363): Debian's "arm64" in the .deb, "aarch64" in the others. The /download-linux card that
    // holds these slots is hidden until a release has at least one of them (data-hide-empty).
    "deb-arm": { arch: "arm64", patterns: [/\.deb$/i] },
    "rpm-arm": { arch: "arm64", patterns: [/\.rpm$/i] },
    "appimage-arm": { arch: "arm64", patterns: [/\.AppImage$/i] },
    "tar-arm": { arch: "arm64", patterns: [/linux.*\.tar\.gz$/i] }
  };
  var SUMS = /^SHA256SUMS(\.txt)?$/i;

  // ---------- pure logic ----------
  function safeDownload(url) {
    return typeof url === "string" && url.indexOf(DOWNLOAD_PREFIX) === 0 ? url : null;
  }

  function safeReleasePage(url) {
    return typeof url === "string" && url.indexOf(RELEASES_PAGE + "/") === 0 ? url : RELEASES_PAGE;
  }

  function archOk(name, arch) {
    if (arch === "arm64") return ARM.test(name) && !X64.test(name);
    return X64.test(name) && !ARM.test(name);
  }

  function pickAsset(release, slot) {
    var rule = SLOTS[slot];
    var assets = release && Array.isArray(release.assets) ? release.assets : [];
    if (!rule) return null;
    for (var i = 0; i < rule.patterns.length; i++) {
      for (var j = 0; j < assets.length; j++) {
        var a = assets[j];
        if (!a || typeof a.name !== "string" || !safeDownload(a.browser_download_url)) continue;
        if (EXCLUDE.test(a.name) || !archOk(a.name, rule.arch)) continue;
        if (rule.patterns[i].test(a.name)) return a;
      }
    }
    return null;
  }

  function sumsAsset(release) {
    var assets = release && Array.isArray(release.assets) ? release.assets : [];
    for (var j = 0; j < assets.length; j++) {
      var a = assets[j];
      if (a && typeof a.name === "string" && SUMS.test(a.name) && safeDownload(a.browser_download_url)) return a;
    }
    return null;
  }

  // Every file of a preview build for the "Preview builds" list: this repository's download links only, no symbol or
  // signature files, SHA256SUMS left out (the status line links it).
  function previewFiles(release) {
    var assets = release && Array.isArray(release.assets) ? release.assets : [];
    return assets.filter(function (a) {
      return a && typeof a.name === "string" && safeDownload(a.browser_download_url) && !EXCLUDE.test(a.name) && !SUMS.test(a.name);
    });
  }

  function time(rel) {
    var t = Date.parse((rel && (rel.published_at || rel.created_at)) || "");
    return isNaN(t) ? 0 : t;
  }

  // The automatic per-commit builds (release-build.yml, job publish-preview) are pre-releases tagged preview-<sha>.
  // They are never a download button; only the "Preview builds" section lists them.
  function isPreviewBuild(rel) {
    return !!rel && typeof rel.tag_name === "string" && /^preview-/i.test(rel.tag_name);
  }

  function sorted(list) {
    return (Array.isArray(list) ? list : [])
      .filter(function (r) { return r && typeof r === "object" && !r.draft; })
      .sort(function (a, b) { return time(b) - time(a); });
  }

  // plan(list) -> { stable, candidate, preview, slots: { slot: { kind: "stable"|"candidate"|"none", asset, release } },
  //                 previewSlots: { slot: { kind: "preview"|"none", asset, release } } }
  // Download buttons (slots): the newest stable release with the file, else the newest release candidate (a published
  // pre-release that is not a preview-<sha> build) with it, else none. Per-commit preview builds never fill a button;
  // previewSlots holds the files of the newest one for the separate "Preview builds" section.
  // plan(null, error) -> every slot and preview slot { kind: "error" }
  function plan(list, error) {
    var slots = {}, previewSlots = {};
    var names = Object.keys(SLOTS);
    if (error) {
      names.forEach(function (s) { slots[s] = { kind: "error" }; previewSlots[s] = { kind: "error" }; });
      return { error: error, slots: slots, previewSlots: previewSlots, stable: null, candidate: null, preview: null };
    }
    var rels = sorted(list);
    var published = rels.filter(function (r) { return !isPreviewBuild(r); });
    var stables = published.filter(function (r) { return !r.prerelease; });
    var candidates = published.filter(function (r) { return !!r.prerelease; });
    var builds = rels.filter(isPreviewBuild);
    var stable = stables[0] || null;
    var preview = builds[0] || null;
    names.forEach(function (s) {
      var a = stable ? pickAsset(stable, s) : null;
      if (a) {
        slots[s] = { kind: "stable", asset: a, release: stable };
      } else {
        slots[s] = { kind: "none" };
        for (var i = 0; i < candidates.length; i++) {
          var c = pickAsset(candidates[i], s);
          if (c) { slots[s] = { kind: "candidate", asset: c, release: candidates[i] }; break; }
        }
      }
      var b = preview ? pickAsset(preview, s) : null;
      previewSlots[s] = b ? { kind: "preview", asset: b, release: preview } : { kind: "none" };
    });
    return { slots: slots, previewSlots: previewSlots, stable: stable, candidate: candidates[0] || null, preview: preview,
      releases: rels };
  }

  function size(bytes) {
    if (typeof bytes !== "number" || !isFinite(bytes) || bytes < 0) return "";
    var units = t("size_units").split(" ");
    if (units.length !== 4) units = STRINGS.size_units.split(" ");
    var i = 0;
    while (bytes >= 1024 && i < units.length - 1) { bytes /= 1024; i++; }
    return (i === 0 ? String(bytes) : bytes.toFixed(1).replace(".", t("decimal_separator"))) + " " + units[i];
  }

  function day(iso) {
    var m = typeof iso === "string" ? /^(\d{4})-(\d{2})-(\d{2})/.exec(iso) : null;
    return m ? t("date", { y: m[1], m: m[2], d: m[3] }) : "";
  }

  function sha256(asset) {
    var d = asset && typeof asset.digest === "string" ? asset.digest : "";
    return /^sha256:[0-9a-f]{64}$/i.test(d) ? d.slice(7).toLowerCase() : "";
  }

  // One platform card: which of its slots have a file. kind "error" (couldn't check), "empty" (no file at all: the
  // card shows one quiet line instead of a "Not released yet" per row), "some" (only the files that exist are shown,
  // the rest listed in one muted line) or "all".
  function cardSummary(slotNames, p) {
    var available = [], missing = [], error = false;
    (slotNames || []).forEach(function (s) {
      var k = p && p.slots && p.slots[s] ? p.slots[s].kind : "none";
      if (k === "error") error = true;
      else if (k === "stable" || k === "candidate") available.push(s);
      else missing.push(s);
    });
    var kind = error ? "error" : !available.length ? "empty" : missing.length ? "some" : "all";
    return { kind: kind, available: available, missing: missing };
  }

  var api = { plan: plan, pickAsset: pickAsset, sorted: sorted, sha256: sha256, safeDownload: safeDownload, cardSummary: cardSummary,
    isPreviewBuild: isPreviewBuild, sumsAsset: sumsAsset, previewFiles: previewFiles, SLOTS: SLOTS,
    STRINGS: STRINGS, setStrings: setStrings, parts: parts, t: t, plural: plural, size: size, day: day };
  if (typeof module !== "undefined" && module.exports) { module.exports = api; }
  if (typeof document === "undefined") return;

  // ---------- network ----------
  function readCache() {
    try {
      var raw = window.sessionStorage.getItem(CACHE_KEY);
      if (!raw) return null;
      var c = JSON.parse(raw);
      if (c && Date.now() - c.t < CACHE_MS && Array.isArray(c.data)) return c.data;
    } catch (e) { /* storage blocked: fetch instead */ }
    return null;
  }

  function writeCache(data) {
    try { window.sessionStorage.setItem(CACHE_KEY, JSON.stringify({ t: Date.now(), data: data })); } catch (e) { /* ignore */ }
  }

  function load() {
    var cached = readCache();
    if (cached) return Promise.resolve(cached);
    return fetch(API, { headers: { "Accept": "application/vnd.github+json" }, credentials: "omit", referrerPolicy: "no-referrer" })
      .then(function (r) {
        if (!r.ok) {
          var err = new Error("HTTP " + r.status);
          err.status = r.status;
          err.rateLimited = (r.status === 403 || r.status === 429) && r.headers.get("x-ratelimit-remaining") === "0";
          throw err;
        }
        return r.json();
      })
      .then(function (data) {
        if (!Array.isArray(data)) throw new Error("Unexpected response");
        writeCache(data);
        return data;
      });
  }

  function errorText(err) {
    if (err && err.rateLimited) return t("rate_limited");
    if (err && err.status) return t("api_error", { status: String(err.status) });
    return t("load_failed");
  }

  // ---------- DOM helpers ----------
  function el(tag, cls, text) {
    var e = document.createElement(tag);
    if (cls) e.className = cls;
    if (text !== undefined && text !== null) e.textContent = String(text);
    return e;
  }

  function link(href, text, cls) {
    var a = el("a", cls, text);
    a.href = href;
    return a;
  }

  function put(node, parts) {
    node.textContent = "";
    for (var i = 0; i < parts.length; i++) node.appendChild(typeof parts[i] === "string" ? document.createTextNode(parts[i]) : parts[i]);
  }

  function visitorOs() {
    var p = "";
    try { p = (navigator.userAgentData && navigator.userAgentData.platform) || navigator.platform || navigator.userAgent || ""; } catch (e) { p = ""; }
    p = String(p).toLowerCase();
    if (p.indexOf("win") !== -1) return "windows";
    if (p.indexOf("mac") !== -1 && !/iphone|ipad/.test(p)) return "macos";
    if (p.indexOf("linux") !== -1 && p.indexOf("android") === -1) return "linux";
    return "";
  }

  // ---------- /download ----------
  function renderSlot(li, s) {
    var old = li.querySelectorAll(".dl-action, .dl-meta");
    for (var k = 0; k < old.length; k++) old[k].remove();
    var row = el("span", "dl-action");
    if (s.kind === "stable" || s.kind === "candidate") {
      var candidate = s.kind === "candidate";
      var a = link(s.asset.browser_download_url, t("download"), "btn btn-primary");
      a.setAttribute("aria-label", t("download_aria", { name: s.asset.name }));
      row.appendChild(a);
      if (candidate) row.appendChild(el("span", "plate plate-muted", t("candidate_plate")));
      li.appendChild(row);
      var meta = [s.asset.name, size(s.asset.size), s.release.tag_name || "", day(s.release.published_at)].filter(Boolean).join(" · ");
      li.appendChild(el("span", "dl-meta mono", meta));
      if (candidate) li.appendChild(el("span", "dl-meta", t("candidate_note")));
      var h = sha256(s.asset);
      if (h) li.appendChild(el("span", "dl-meta mono", t("sha256", { hash: h })));
    } else if (s.kind === "error") {
      row.appendChild(el("span", "dl-none", t("check_failed")));
      row.appendChild(link(RELEASES_PAGE, t("open_releases"), "small"));
      li.appendChild(row);
    } else {
      row.appendChild(el("span", "dl-none", t("not_released")));
      row.appendChild(link("#build", t("see_build"), "small"));
      li.appendChild(row);
    }
  }

  // Collapse a card's rows: hide the slots without a file and say what is missing in one line.
  // The format list comes from the page's own data-formats attribute (static markup, not remote data).
  // A card marked data-hide-empty (the Linux ARM64 one) is shown only when a release has one of its files: until then
  // the page says nothing about those packages (and nothing when GitHub can't be asked; the other cards say that).
  function summarizeCard(card, p) {
    var list = card.querySelector(".dl-list");
    var lis = card.querySelectorAll("[data-asset]");
    if (!list || !lis.length) return;
    var old = card.querySelectorAll(".dl-empty");
    for (var k = 0; k < old.length; k++) old[k].remove();
    var names = [], byName = {};
    for (var i = 0; i < lis.length; i++) { var n = lis[i].getAttribute("data-asset"); names.push(n); byName[n] = lis[i]; }
    var sum = cardSummary(names, p);
    if (card.hasAttribute("data-hide-empty")) {
      card.hidden = sum.kind === "empty" || sum.kind === "error";
      if (card.hidden) return;
    }
    var line = el("p", "dl-empty small");
    if (sum.kind === "error") {
      put(line, parts("card_error", { link: link(RELEASES_PAGE, t("open_releases")) }));
    } else if (sum.kind === "empty") {
      var formats = card.getAttribute("data-formats");
      var build = link("#build", t("build_from_source"));
      put(line, formats ? parts("card_empty_formats", { formats: formats, link: build }) : parts("card_empty", { link: build }));
    } else if (sum.kind === "some") {
      var labels = sum.missing.map(function (s) {
        var lab = byName[s].querySelector(".dl-label");
        return lab ? lab.textContent : s;
      });
      put(line, parts("card_missing", { list: labels.join(", ") }));
    }
    var hideAll = sum.kind === "error" || sum.kind === "empty";
    list.hidden = hideAll;
    for (var j = 0; j < names.length; j++) byName[names[j]].hidden = !hideAll && sum.available.indexOf(names[j]) === -1;
    if (sum.kind !== "all") list.parentNode.insertBefore(line, list.nextSibling);
  }

  // /download "Preview builds": the files of the newest preview-<sha> build, as plain links with size and SHA-256.
  function fillPreviews(list, status, p) {
    list.textContent = "";
    if (p.error) {
      put(status, [t("check_failed") + " " + errorText(p.error) + " ", link(RELEASES_PAGE, t("open_releases"))]);
      return;
    }
    var rel = p.preview;
    if (!rel) { put(status, [t("preview_none")]); return; }
    var out = [t("preview_newest", { name: rel.name || rel.tag_name || "" }) + " " +
      t("release_meta", { tag: rel.tag_name || "", date: day(rel.published_at) }), " · ",
      link(safeReleasePage(rel.html_url), t("release_notes"))];
    var sums = sumsAsset(rel);
    if (sums) { out.push(" · "); out.push(link(sums.browser_download_url, "SHA256SUMS")); }
    put(status, out);
    previewFiles(rel).forEach(function (a) {
      var li = el("li");
      li.appendChild(link(a.browser_download_url, a.name));
      var h = sha256(a);
      li.appendChild(el("span", "mono", size(a.size) + (h ? " · " + t("sha256", { hash: h }) : "")));
      list.appendChild(li);
    });
  }

  function fillPlatforms(root, status, previews) {
    var os = visitorOs();
    var mine = os ? root.querySelector('[data-os="' + os + '"]') : null;
    if (mine) {
      mine.classList.add("is-yours");
      var badge = mine.querySelector(".yours");
      if (badge) badge.hidden = false;
    }
    var slots = root.querySelectorAll("[data-asset]");
    function apply(p) {
      for (var i = 0; i < slots.length; i++) renderSlot(slots[i], p.slots[slots[i].getAttribute("data-asset")] || { kind: "none" });
      var cards = root.querySelectorAll(".platform");
      for (var c = 0; c < cards.length; c++) summarizeCard(cards[c], p);
    }
    load().then(function (list) {
      var p = plan(list);
      apply(p);
      if (previews) fillPreviews(previews.list, previews.status, p);
      var rel = p.stable || p.candidate;
      if (!rel) {
        put(status, [el("strong", null, t("nothing_published")), " "].concat(parts("use_build", { link: link("#build", t("build_from_source_lower")) })));
        return;
      }
      var meta = " " + t("release_meta", { tag: rel.tag_name || "", date: day(rel.published_at) });
      var out = p.stable
        ? [el("strong", null, t("latest_release", { name: p.stable.name || p.stable.tag_name || t("release_fallback") })), meta]
        : [el("strong", null, t("no_stable")), " " + t("newest_candidate", { name: rel.name || rel.tag_name || "" }) + meta];
      out.push(" · ");
      out.push(link(safeReleasePage(rel.html_url), t("release_notes")));
      var sums = sumsAsset(rel);
      if (sums) { out.push(" · "); out.push(link(sums.browser_download_url, "SHA256SUMS")); }
      put(status, out);
    }).catch(function (err) {
      var p = plan(null, err);
      apply(p);
      if (previews) fillPreviews(previews.list, previews.status, p);
      put(status, [el("strong", null, t("check_failed")), " " + errorText(err) + " ", link(RELEASES_PAGE, t("open_releases"))]);
    });
  }

  // ---------- /releases ----------
  function renderList(root, status) {
    load().then(function (list) {
      var rels = sorted(list);
      root.textContent = "";
      if (!rels.length) {
        put(status, [el("strong", null, t("nothing_published")), " "].concat(parts("list_build_meantime", { link: link("/download#build", t("build_from_source")) })));
        return;
      }
      put(status, [t(plural(rels.length), { n: String(rels.length) })]);
      rels.forEach(function (rel) {
        var card = el("article", "card release");
        var h = el("h2");
        h.appendChild(link(safeReleasePage(rel.html_url), rel.name || rel.tag_name || t("release_title_fallback")));
        if (isPreviewBuild(rel)) h.appendChild(el("span", "plate plate-warn", t("preview_plate")));
        else if (rel.prerelease) h.appendChild(el("span", "plate plate-muted", t("candidate_plate")));
        card.appendChild(h);
        card.appendChild(el("p", "muted small mono", (rel.tag_name || "") + " · " + day(rel.published_at)));
        if (typeof rel.body === "string" && rel.body.trim()) card.appendChild(el("div", "release-body", rel.body.slice(0, 20000)));
        var assets = (Array.isArray(rel.assets) ? rel.assets : []).filter(function (a) { return a && typeof a.name === "string" && safeDownload(a.browser_download_url); });
        if (assets.length) {
          var ul = el("ul", "asset-list");
          assets.forEach(function (a) {
            var li = el("li");
            li.appendChild(link(a.browser_download_url, a.name));
            var hsum = sha256(a);
            li.appendChild(el("span", "mono", size(a.size) + (hsum ? " · " + t("sha256", { hash: hsum }) : "")));
            ul.appendChild(li);
          });
          card.appendChild(ul);
        } else {
          card.appendChild(el("p", "muted small", t("no_files")));
        }
        root.appendChild(card);
      });
    }).catch(function (err) {
      put(status, [el("strong", null, "Couldn't check GitHub."), " " + errorText(err) + " ", link(RELEASES_PAGE, "Open GitHub Releases")]);
    });
  }

  function pageStrings() {
    var node = document.getElementById("ui-strings");
    if (!node) return;
    try { setStrings(JSON.parse(node.textContent), document.documentElement.lang); } catch (e) { /* keep English */ }
  }

  // ---------- GitHub stars (home page) ----------
  // The HTML carries a static number; this refreshes it from the repository API, cached in sessionStorage for an hour.
  // Fails silently: the static number stays. Only a plain non-negative integer is ever shown (textContent).
  var STARS_API = "https://api.github.com/repos/" + REPO;
  var STARS_KEY = "myxterm-stars-v1";
  var STARS_MS = 60 * 60 * 1000;

  function formatCount(n) {
    try { return new Intl.NumberFormat(LANG).format(n); } catch (e) { return String(n); }
  }

  function showStars(node, n) {
    if (typeof n !== "number" || !isFinite(n) || n < 0 || Math.floor(n) !== n) return;
    node.textContent = formatCount(n);
    node.setAttribute("value", String(n));
  }

  function starsStart() {
    var node = document.querySelector("data.gh-stars-n");
    if (!node || typeof fetch !== "function") return;
    pageStrings();
    var seed = parseInt(node.getAttribute("value"), 10);
    if (isFinite(seed)) node.textContent = formatCount(seed);
    var cached = null;
    try { cached = JSON.parse(sessionStorage.getItem(STARS_KEY)); } catch (e) { /* no storage */ }
    if (cached && typeof cached.n === "number" && typeof cached.at === "number" && Date.now() - cached.at < STARS_MS) {
      showStars(node, cached.n);
      return;
    }
    fetch(STARS_API, { headers: { Accept: "application/vnd.github+json" } })
      .then(function (r) { return r.ok ? r.json() : null; })
      .then(function (j) {
        var n = j && j.stargazers_count;
        if (typeof n !== "number") return;
        showStars(node, n);
        try { sessionStorage.setItem(STARS_KEY, JSON.stringify({ n: n, at: Date.now() })); } catch (e) { /* no storage */ }
      })
      .catch(function () { /* keep the static number */ });
  }

  function start() {
    starsStart();
    var status = document.getElementById("release-status");
    if (!status) return;
    pageStrings();
    var platforms = document.getElementById("platforms");
    var list = document.getElementById("release-list");
    if (typeof fetch !== "function" || typeof Promise !== "function") {
      put(status, parts("no_fetch", { link: link(RELEASES_PAGE, t("open_releases")) }));
      return;
    }
    var previewList = document.getElementById("preview-list");
    var previewStatus = document.getElementById("preview-status");
    if (platforms) fillPlatforms(platforms, status, previewList && previewStatus ? { list: previewList, status: previewStatus } : null);
    if (list) renderList(list, status);
  }

  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", start);
  else start();
})();
