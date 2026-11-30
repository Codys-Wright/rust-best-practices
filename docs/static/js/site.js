// Rust Style Guide: page behaviour.
//
// 1. Fold boilerplate in Rust examples, rustdoc's way: a line starting with
//    "# " (or a bare "#") is hidden until you expand it. rustdoc compiles
//    those lines in `cargo test --doc`, so every example is a complete,
//    tested program. "##" escapes a literal "#".
// 2. Copy copies the whole program, without the "# " markers.
// 3. An Effect example (```ts) followed by a Rust example becomes one
//    figure: the pair.
// 4. The sidebar opens the current section and marks the current page.
// 5. "On this page" lists the h2/h3 headings and follows the scroll.
(function () {
  const hiddenLine = (text) => text === "#" || text.startsWith("# ");

  // ── 1 and 2: folding and copying ──────────────────────────────────────
  for (const code of document.querySelectorAll("pre > code.language-rust")) {
    const full = [];
    let hidden = 0;
    const html = code.innerHTML.split("\n").map((line) => {
      const probe = document.createElement("span");
      probe.innerHTML = line;
      const text = probe.textContent;
      const lead = text.length - text.trimStart().length;
      const body = text.trimStart();
      if (hiddenLine(body)) {
        hidden++;
        full.push(text.slice(0, lead) + body.replace(/^# ?/, ""));
        return `<span class="hidden-line">${line.replace(/^(\s*)# ?/, "$1")}\n</span>`;
      }
      if (body.startsWith("##")) {
        full.push(text.replace(/^(\s*)##/, "$1#"));
        return line.replace(/^(\s*)##/, "$1#") + "\n";
      }
      full.push(text);
      return line + "\n";
    });
    code.dataset.full = full.join("\n").replace(/\s+$/, "") + "\n";
    if (!hidden) continue;
    code.innerHTML = html.join("").replace(/\n$/, "");
    const pre = code.parentElement;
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

  document.addEventListener("click", (e) => {
    const btn = e.target.closest(".copy-btn");
    if (!btn) return;
    const code = btn.closest(".code-block")?.querySelector("pre > code");
    if (!code || code.dataset.full === undefined) return;
    e.stopImmediatePropagation();
    e.preventDefault();
    navigator.clipboard.writeText(code.dataset.full).then(() => {
      const was = btn.textContent;
      btn.textContent = "Copied";
      setTimeout(() => (btn.textContent = was), 1200);
    });
  }, true);

  // ── 3: pairs ───────────────────────────────────────────────────────────
  const side = (block, kind, text) => {
    const wrap = document.createElement("div");
    wrap.className = `pair-side ${kind}`;
    const label = document.createElement("div");
    label.className = "pair-label";
    label.textContent = text;
    wrap.append(label, block);
    return wrap;
  };
  for (const effect of document.querySelectorAll('.code-block[data-lang="ts"]')) {
    const rust = effect.nextElementSibling;
    if (!rust || !rust.matches('.code-block[data-lang="rust"]')) continue;
    const figure = document.createElement("figure");
    figure.className = "pair";
    effect.before(figure);
    figure.append(side(effect, "effect", "Effect"), side(rust, "rust", "Rust"));
  }

  // ── 4: sidebar ─────────────────────────────────────────────────────────
  const norm = (p) => p.replace(/\/?$/, "/");
  const here = norm(location.pathname);
  for (const a of document.querySelectorAll(".nav a")) {
    if (norm(new URL(a.href, location.href).pathname) === here) a.classList.add("current");
  }
  for (const group of document.querySelectorAll(".nav-group")) {
    if (here.startsWith(norm(group.dataset.section))) group.open = true;
  }
  const sidebar = document.querySelector(".sidebar");
  if (sidebar && matchMedia("(max-width: 820px)").matches) sidebar.open = false;

  // ── 5: outline and heading anchors ────────────────────────────────────
  const headings = [...document.querySelectorAll(".doc h2[id], .doc h3[id]")];
  const list = document.querySelector(".outline-list");
  const links = new Map();
  for (const h of headings) {
    const anchor = document.createElement("a");
    anchor.className = "anchor";
    anchor.href = `#${h.id}`;
    anchor.setAttribute("aria-label", `Link to ${h.textContent}`);
    anchor.textContent = "#";
    h.prepend(anchor);
    if (!list) continue;
    const li = document.createElement("li");
    const a = document.createElement("a");
    a.href = `#${h.id}`;
    a.textContent = h.textContent.replace(/^#/, "");
    if (h.tagName === "H3") a.className = "sub";
    li.append(a);
    list.append(li);
    links.set(h, a);
  }
  if (list && headings.length > 1) {
    list.closest(".outline").classList.add("has-items");
    const spy = () => {
      let current = headings[0];
      for (const h of headings) if (h.getBoundingClientRect().top < 120) current = h;
      for (const a of links.values()) a.classList.remove("active");
      links.get(current)?.classList.add("active");
    };
    addEventListener("scroll", spy, { passive: true });
    spy();
  }
})();
