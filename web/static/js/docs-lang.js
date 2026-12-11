// docs-lang.js swaps Redoc's static English labels for the catalog the server
// rendered into #redoc-i18n[data-catalog]: a JSON object of
// {English text: translated text}. Redoc renders asynchronously into light
// DOM, so the walk runs once now and again on every mutation. Classic script
// with defer: same-origin only, no nonce, no eval.
(function () {
  "use strict";
  var host = document.getElementById("redoc-i18n");
  if (!host) return;
  var catalog;
  try {
    catalog = JSON.parse(host.getAttribute("data-catalog") || "");
  } catch (e) {
    return;
  }
  if (!catalog || typeof catalog !== "object") return;
  var keys = Object.keys(catalog);
  if (keys.length === 0) return; // no translations: leave the bundle alone
  var has = Object.prototype.hasOwnProperty;

  // Exact match on the trimmed text, so surrounding whitespace in the DOM
  // survives a replacement.
  function translated(text) {
    if (typeof text !== "string") return null;
    var trimmed = text.trim();
    if (trimmed === "" || !has.call(catalog, trimmed)) return null;
    return catalog[trimmed];
  }

  function walkText(node) {
    var m = /^(\s*)([\s\S]*?)(\s*)$/.exec(node.nodeValue || "");
    if (!m) return;
    var replacement = translated(m[2]);
    if (replacement !== null && replacement !== m[2]) {
      node.nodeValue = m[1] + replacement + m[3];
    }
  }

  var ATTRS = ["placeholder", "title", "aria-label"];

  function walk(node) {
    if (node.nodeType === 3) {
      walkText(node);
      return;
    }
    if (node.nodeType !== 1) return;
    if (node.tagName === "SCRIPT" || node.tagName === "STYLE") return;
    for (var i = 0; i < ATTRS.length; i++) {
      var name = ATTRS[i];
      if (!node.hasAttribute(name)) continue;
      var replacement = translated(node.getAttribute(name));
      if (replacement !== null && replacement !== node.getAttribute(name)) {
        node.setAttribute(name, replacement);
      }
    }
    for (var child = node.firstChild; child; child = child.nextSibling) {
      walk(child);
    }
  }

  walk(document.body);

  var observer = new MutationObserver(function (records) {
    for (var i = 0; i < records.length; i++) {
      var r = records[i];
      if (r.type === "childList") {
        for (var j = 0; j < r.addedNodes.length; j++) walk(r.addedNodes[j]);
      } else if (r.type === "characterData") {
        walkText(r.target);
      } else if (r.type === "attributes") {
        var el = r.target;
        var replacement = translated(el.getAttribute(r.attributeName));
        if (replacement !== null && replacement !== el.getAttribute(r.attributeName)) {
          el.setAttribute(r.attributeName, replacement);
        }
      }
    }
  });
  observer.observe(document.body, {
    subtree: true,
    childList: true,
    characterData: true,
    attributes: true,
    attributeFilter: ATTRS
  });
})();
