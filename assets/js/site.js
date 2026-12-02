/* Справочник по языку Rust: меню, кнопки «Копировать», поиск по search-index.json, подсветка пункта оглавления. Без внешних зависимостей. */
(function () {
  "use strict";
  var root = document.body.getAttribute("data-root") || "";

  // --- мобильное меню ---
  var btn = document.querySelector(".menu-btn");
  if (btn) {
    btn.addEventListener("click", function () {
      var open = document.body.classList.toggle("nav-open");
      btn.setAttribute("aria-expanded", open ? "true" : "false");
    });
    document.addEventListener("keydown", function (e) {
      if (e.key === "Escape") { document.body.classList.remove("nav-open"); btn.setAttribute("aria-expanded", "false"); }
    });
  }

  // --- кнопки «Копировать» ---
  document.querySelectorAll("figure.code button.copy").forEach(function (b) {
    b.addEventListener("click", function () {
      var code = b.closest("figure.code").querySelector("code");
      var text = code ? code.textContent : "";
      var done = function () { var old = b.textContent; b.textContent = "Готово"; setTimeout(function () { b.textContent = old; }, 1200); };
      if (navigator.clipboard && navigator.clipboard.writeText) {
        navigator.clipboard.writeText(text).then(done, function () {});
      } else {
        var ta = document.createElement("textarea"); ta.value = text; document.body.appendChild(ta); ta.select();
        try { document.execCommand("copy"); done(); } catch (err) {} document.body.removeChild(ta);
      }
    });
  });

  // --- активный пункт правого оглавления ---
  var links = document.querySelectorAll(".toc a");
  if (links.length && "IntersectionObserver" in window) {
    var map = {};
    links.forEach(function (a) { map[a.getAttribute("href").slice(1)] = a; });
    var obs = new IntersectionObserver(function (entries) {
      entries.forEach(function (en) {
        if (en.isIntersecting) {
          links.forEach(function (a) { a.classList.remove("on"); });
          var a = map[en.target.id]; if (a) a.classList.add("on");
        }
      });
    }, { rootMargin: "-80px 0px -70% 0px" });
    document.querySelectorAll("article h2[id]").forEach(function (h) { obs.observe(h); });
  }

  // --- поиск ---
  var input = document.getElementById("q"), box = document.getElementById("results"), index = null, loading = false;
  if (!input || !box) return;
  function load(cb) {
    if (index) return cb();
    if (loading) return;
    loading = true;
    fetch(root + "search-index.json").then(function (r) { if (!r.ok) throw new Error(r.status); return r.json(); })
      .then(function (j) { index = j; loading = false; run(); })
      .catch(function () { loading = false; show("<p>Поиск работает только при открытии сайта по http(s), не через file://.</p>"); });
  }
  function show(html) { box.innerHTML = html; box.hidden = false; }
  function esc(s) { return s.replace(/[&<>"]/g, function (c) { return { "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" }[c]; }); }
  function run() {
    var q = input.value.trim().toLowerCase();
    if (q.length < 2) { box.hidden = true; return; }
    var words = q.split(/\s+/), res = [];
    index.forEach(function (p) {
      var t = p.t.toLowerCase(), x = p.x.toLowerCase(), score = 0;
      for (var i = 0; i < words.length; i++) {
        var w = words[i], inT = t.indexOf(w) >= 0, inX = x.indexOf(w) >= 0;
        if (!inT && !inX) return;
        score += (inT ? 5 : 0) + (inX ? 1 : 0);
      }
      res.push({ p: p, s: score });
    });
    res.sort(function (a, b) { return b.s - a.s; });
    if (!res.length) return show("<p>Ничего не найдено.</p>");
    show(res.slice(0, 8).map(function (r) {
      var pos = r.p.x.toLowerCase().indexOf(words[0]), snip = pos >= 0 ? r.p.x.slice(Math.max(0, pos - 40), pos + 90) : r.p.x.slice(0, 110);
      return '<a href="' + root + r.p.u + '"><b>' + esc(r.p.t) + "</b><small>" + esc(r.p.c) + " · …" + esc(snip) + "…</small></a>";
    }).join(""));
  }
  input.addEventListener("input", function () { load(run); });
  input.addEventListener("focus", function () { if (input.value.trim().length >= 2) load(run); });
  document.addEventListener("click", function (e) { if (!e.target.closest(".search")) box.hidden = true; });
  input.addEventListener("keydown", function (e) { if (e.key === "Escape") { box.hidden = true; input.blur(); } });
  var form = input.closest("form");
  if (form) form.addEventListener("submit", function (e) {
    e.preventDefault();
    var first = box.querySelector("a");
    if (first) window.location.href = first.getAttribute("href");
  });
  document.addEventListener("keydown", function (e) {
    if (e.key === "/" && !/INPUT|TEXTAREA/.test(document.activeElement.tagName)) { e.preventDefault(); input.focus(); }
  });
})();
