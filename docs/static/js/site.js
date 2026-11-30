// Rust Style Guide: page behaviour. No dependencies, no requests.
//
// 1. Theme: follows the system until you choose, then remembers.
// 2. Sidebar: sections open and close and remember it; on a narrow screen
//    the sidebar is a drawer. (Which page is current, and the first paint
//    of the open sections, are done by a small script in base.html.)
// 3. Code: setup lines fold away, rustdoc's way. A line starting with "# "
//    (or a bare "#") is hidden until you expand it; rustdoc compiles those
//    lines in `cargo test --doc`, so every example is a complete, tested
//    program. "##" escapes a literal "#". Copy copies the whole program.
//    An excerpt that starts with "// path/to/file.rs" shows the path in
//    its header.
// 4. Tables scroll inside a frame; a note starting "Status." is marked.
// 5. "On this page" lists the headings and follows the scroll.
// 6. Previous and next page, from the sidebar's order.
(function () {
  const store = {
    get(key, fallback) {
      try { return JSON.parse(localStorage.getItem(key)) ?? fallback; } catch { return fallback; }
    },
    set(key, value) {
      try { localStorage.setItem(key, JSON.stringify(value)); } catch { /* private window: carry on without */ }
    },
  };
  const norm = (path) => path.replace(/\/?$/, "/");
  const here = norm(location.pathname);
  const root = document.documentElement;

  // ── 1: theme ──────────────────────────────────────────────────────────
  const systemDark = matchMedia("(prefers-color-scheme: dark)");
  const themeNow = () => root.dataset.theme || (systemDark.matches ? "dark" : "light");
  document.querySelector(".theme-button")?.addEventListener("click", () => {
    const next = themeNow() === "dark" ? "light" : "dark";
    root.dataset.theme = next;
    try { localStorage.setItem("theme", next); } catch { /* not remembered, still switched */ }
  });

  // ── 2: sidebar ────────────────────────────────────────────────────────
  const sidebar = document.getElementById("sidebar");
  for (const group of document.querySelectorAll(".nav-group")) {
    const toggle = group.querySelector(".nav-toggle");
    if (!toggle) continue;
    toggle.addEventListener("click", () => {
      const open = group.classList.toggle("closed") === false;
      toggle.setAttribute("aria-expanded", String(open));
      const saved = store.get("nav-open", {});
      saved[norm(group.dataset.section)] = open;
      store.set("nav-open", saved);
    });
  }
  // Where the sidebar was scrolled to, for the next page.
  addEventListener("pagehide", () => {
    try { sessionStorage.setItem("nav-scroll", String(sidebar.scrollTop)); } catch { /* fine */ }
  });

  // The drawer, on narrow screens.
  const menu = document.querySelector(".menu-button");
  const backdrop = document.querySelector(".backdrop");
  const narrow = matchMedia("(max-width: 920px)");
  const drawer = (open) => {
    root.classList.toggle("drawer-open", open);
    root.classList.toggle("locked", open);
    backdrop.hidden = !open;
    menu.setAttribute("aria-expanded", String(open));
    menu.setAttribute("aria-label", open ? "Close the contents" : "Open the contents");
    if (open) (sidebar.querySelector("a.current") || sidebar.querySelector("a"))?.focus({ preventScroll: true });
    else if (document.activeElement && sidebar.contains(document.activeElement)) menu.focus();
  };
  menu?.addEventListener("click", () => drawer(!root.classList.contains("drawer-open")));
  backdrop?.addEventListener("click", () => drawer(false));
  sidebar?.addEventListener("click", (e) => { if (e.target.closest("a") && narrow.matches) drawer(false); });
  addEventListener("keydown", (e) => { if (e.key === "Escape" && root.classList.contains("drawer-open")) drawer(false); });
  narrow.addEventListener("change", () => drawer(false));

  // ── 3: code ───────────────────────────────────────────────────────────
  const names = { rust: "Rust", sh: "Shell", bash: "Shell", toml: "TOML", text: "Text", txt: "Text", json: "JSON", nix: "Nix", html: "HTML", css: "CSS", js: "JavaScript", yaml: "YAML", styx: "Styx" };
  const hiddenLine = (text) => text === "#" || text.startsWith("# ");
  const pathLine = /^\/\/ ((?:[\w.@-]+\/)*[\w.@-]+\.\w+)(?::\s*(.*))?$/;

  for (const block of document.querySelectorAll(".code-block")) {
    const code = block.querySelector("pre > code");
    const header = block.querySelector(".code-header");
    if (!code) continue;
    const lang = block.dataset.lang || "";
    const pre = code.parentElement;
    const lines = code.innerHTML.split("\n");
    const textOf = (html) => { const probe = document.createElement("span"); probe.innerHTML = html; return probe.textContent; };

    // An excerpt names its file on the first line.
    let file = null;
    const first = pathLine.exec(textOf(lines[0] || "").trim());
    if (first && lines.length > 1) file = { path: first[1], note: first[2] || "" };

    const full = [];
    let hidden = 0;
    const html = lines.map((line, n) => {
      const text = textOf(line);
      // The path moves to the header, with any blank lines right under it.
      if (file && (n === 0 || (text.trim() === "" && lines.slice(1, n).every((l) => textOf(l).trim() === "")))) {
        full.push(text);
        return `<span class="path-line">${line}\n</span>`;
      }
      if (lang === "rust") {
        const body = text.trimStart();
        const lead = text.length - body.length;
        if (hiddenLine(body)) {
          hidden++;
          full.push(text.slice(0, lead) + body.replace(/^# ?/, ""));
          return `<span class="hidden-line">${line.replace(/^(\s*)# ?/, "$1")}\n</span>`;
        }
        if (body.startsWith("##")) {
          full.push(text.replace(/^(\s*)##/, "$1#"));
          return line.replace(/^(\s*)##/, "$1#") + "\n";
        }
      }
      full.push(text);
      return line + "\n";
    });
    code.dataset.full = full.join("\n").replace(/\s+$/, "") + "\n";
    if (hidden || file) code.innerHTML = html.join("").replace(/\n$/, "");

    if (header) {
      header.textContent = "";
      const label = document.createElement("span");
      label.className = "lang";
      label.textContent = names[lang] || lang || "Code";
      header.append(label);
      if (file) {
        const path = document.createElement("span");
        path.className = "file";
        path.title = file.path;
        const inner = document.createElement("bdi");
        inner.textContent = file.path;
        path.append(inner);
        header.append(path);
        if (file.note) {
          const note = document.createElement("span");
          note.className = "file-note";
          note.textContent = file.note;
          header.append(note);
        }
      }
    }

    if (hidden) {
      pre.classList.add("folded");
      const toggle = document.createElement("button");
      toggle.type = "button";
      toggle.className = "fold-toggle";
      const label = () => (pre.classList.contains("folded")
        ? `Show the full program (${hidden} more line${hidden === 1 ? "" : "s"})`
        : "Show only the relevant part");
      toggle.textContent = label();
      toggle.setAttribute("aria-expanded", "false");
      toggle.addEventListener("click", () => {
        pre.classList.toggle("folded");
        toggle.textContent = label();
        toggle.setAttribute("aria-expanded", String(!pre.classList.contains("folded")));
      });
      pre.insertAdjacentElement("afterend", toggle);
    }
  }

  // Copy: the whole program, without the "# " markers.
  document.addEventListener("click", (e) => {
    const button = e.target.closest(".copy-btn");
    if (!button) return;
    const code = button.closest(".code-block")?.querySelector("pre > code");
    if (!code || code.dataset.full === undefined) return;
    e.stopImmediatePropagation();
    e.preventDefault();
    const done = () => {
      button.textContent = "Copied";
      button.classList.add("done");
      setTimeout(() => { button.textContent = "Copy"; button.classList.remove("done"); }, 1400);
    };
    if (navigator.clipboard?.writeText) navigator.clipboard.writeText(code.dataset.full).then(done, () => {});
  }, true);

  // ── 4: tables and notes ───────────────────────────────────────────────
  for (const table of document.querySelectorAll(".doc table")) {
    if (table.parentElement.classList.contains("table-wrap")) continue;
    const wrap = document.createElement("div");
    wrap.className = "table-wrap";
    wrap.tabIndex = 0; // so a keyboard can scroll it
    wrap.setAttribute("role", "region");
    wrap.setAttribute("aria-label", "Table");
    table.before(wrap);
    wrap.append(table);
  }
  for (const note of document.querySelectorAll(".doc blockquote")) {
    const lead = note.querySelector(":scope > p:first-child > strong:first-child");
    if (lead && /^status\b/i.test(lead.textContent.trim())) note.classList.add("status");
  }

  // The home page's list of sections: one lane each, in the section's colour.
  for (const list of document.querySelectorAll(".home ul")) {
    const items = [...list.children];
    const links = items.map((li) => li.firstElementChild?.matches("a[href^='/']") ? li.firstElementChild : null);
    if (!items.length || links.some((a) => !a)) continue;
    list.classList.add("lanes");
    items.forEach((li, n) => { li.classList.add("lane"); li.dataset.to = links[n].getAttribute("href"); });
  }

  // ── 5: outline and heading anchors ────────────────────────────────────
  const headings = [...document.querySelectorAll(".doc h2[id], .doc h3[id]")];
  const outline = document.querySelector(".outline");
  const list = outline?.querySelector(".outline-list");
  const links = new Map();
  for (const h of headings) {
    const title = h.textContent;
    const anchor = document.createElement("a");
    anchor.className = "anchor";
    anchor.href = `#${h.id}`;
    anchor.setAttribute("aria-label", `Link to "${title}"`);
    anchor.textContent = "#";
    h.prepend(anchor);
    if (!list) continue;
    const li = document.createElement("li");
    const a = document.createElement("a");
    a.href = `#${h.id}`;
    a.textContent = title;
    if (h.tagName === "H3") a.className = "sub";
    li.append(a);
    list.append(li);
    links.set(h, a);
  }
  if (outline && headings.length > 1) {
    outline.hidden = false;
    let waiting = false;
    const spy = () => {
      waiting = false;
      let current = headings[0];
      for (const h of headings) if (h.getBoundingClientRect().top < 140) current = h;
      // At the very bottom, the last heading is the one in view.
      if (innerHeight + scrollY >= document.documentElement.scrollHeight - 4) current = headings[headings.length - 1];
      for (const [h, a] of links) {
        const active = h === current;
        if (a.classList.contains("active") === active) continue;
        a.classList.toggle("active", active);
        if (active && outline.scrollHeight > outline.clientHeight) a.scrollIntoView({ block: "nearest" });
      }
    };
    addEventListener("scroll", () => { if (!waiting) { waiting = true; requestAnimationFrame(spy); } }, { passive: true });
    spy();
  }

  // ── 6: breadcrumb, previous and next ──────────────────────────────────
  const order = [];
  for (const group of document.querySelectorAll(".nav-group")) {
    const section = group.querySelector(".nav-section");
    if (!section) continue;
    const name = section.textContent.trim();
    order.push({ href: section.getAttribute("href"), title: name, section: name, path: norm(new URL(section.href).pathname), group });
    for (const a of group.querySelectorAll(".nav-pages a")) {
      order.push({ href: a.getAttribute("href"), title: a.textContent.trim(), section: name, path: norm(new URL(a.href).pathname), group });
    }
  }
  const at = order.findIndex((entry) => entry.path === here);

  const crumb = document.querySelector(".crumb");
  if (crumb && at >= 0) {
    const entry = order[at];
    const sectionLink = entry.group.querySelector(".nav-section");
    const chip = document.createElement("span");
    chip.className = "chip";
    const a = document.createElement("a");
    a.href = sectionLink.getAttribute("href");
    a.textContent = entry.section;
    crumb.append(chip, a);
    crumb.hidden = false;
  }

  const pager = document.querySelector(".pager");
  if (pager && at >= 0) {
    const arrow = (d) => `<svg viewBox="0 0 16 16" width="13" height="13" aria-hidden="true"><path d="${d}" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/></svg>`;
    const card = (entry, kind) => {
      const a = document.createElement("a");
      a.className = kind;
      a.href = entry.href;
      const way = document.createElement("span");
      way.className = "way";
      way.innerHTML = kind === "prev" ? `${arrow("M9.5 3.5 5 8l4.5 4.5")}Previous` : `Next${arrow("M6.5 3.5 11 8l-4.5 4.5")}`;
      const title = document.createElement("span");
      title.className = "title";
      title.textContent = entry.title;
      a.append(way, title);
      if (entry.section !== entry.title && entry.section !== order[at].section) {
        const where = document.createElement("span");
        where.className = "where";
        where.textContent = entry.section;
        // The neighbouring section's own colour.
        a.classList.add("lane");
        a.dataset.to = entry.href;
        a.append(where);
      }
      return a;
    };
    if (at > 0) pager.append(card(order[at - 1], "prev"));
    if (at < order.length - 1) pager.append(card(order[at + 1], "next"));
    pager.hidden = pager.children.length === 0;
  }

  // Animations start only now, so nothing visibly settles into place on load.
  requestAnimationFrame(() => requestAnimationFrame(() => root.classList.add("ready")));
})();
