"use strict";
const byId = (id) => document.getElementById(id);
const dialog = document.querySelector("dialog");
const query = byId("query");
const matches = byId("matches");
const menu = byId("menu");

function toggleMenu(open) {
  menu.setAttribute("aria-expanded", String(open));
  byId("nav").classList.toggle("open", open);
}
menu.onclick = () => toggleMenu(menu.getAttribute("aria-expanded") !== "true");
document.querySelector("main").onclick = () => toggleMenu(false);
const active = byId("nav").querySelector("[aria-current]");
if (active) byId("nav").scrollTop = Math.max(0, active.offsetTop - 125);

function results() {
  const phrase = query.value.trim().toLowerCase().replaceAll(".", "::");
  const terms = phrase.split(/\s+/);
  const ranked = [];
  for (const [key, url, kind, guide = ""] of colibriIndex) {
    const name = key.toLowerCase();
    const full = name + " " + kind.toLowerCase() + " " + guide;
    if (terms.some(word => !full.includes(word))) continue;
    const tail = name.split("::").pop();
    const score = tail === phrase ? 0 : name.endsWith("::" + phrase) ? 1 :
      tail.startsWith(phrase) ? 2 : name.includes(phrase) ? 3 : 4;
    ranked.push({key, url, kind, score});
  }
  if (phrase) ranked.sort((a, b) => a.score - b.score || a.key.length - b.key.length);
  matches.replaceChildren();
  for (const {key, url, kind} of ranked.slice(0, 60)) {
    const result = document.createElement("a");
    const type = document.createElement("small");
    type.textContent = kind;
    result.textContent = key;
    result.append(type);
    result.href = document.body.dataset.base + url;
    result.onclick = () => dialog.close();
    matches.append(result);
  }
  matches.scrollTop = 0;
  byId("feedback").textContent = !ranked.length ? "No matches. Try a method or a module." :
    (ranked.length > 60 ? "First 60 of " : "") + ranked.length + (ranked.length === 1 ? " result" : " results");
}
query.oninput = results;
byId("search").onclick = () => {
  toggleMenu(false);
  dialog.showModal();
  query.select();
  results();
};
document.addEventListener("keydown", event => {
  if (event.key === "Escape") toggleMenu(false);
  if (!dialog.open) {
    if (event.key === "/" && !event.metaKey && !event.ctrlKey && !event.altKey) {
      event.preventDefault();
      byId("search").click();
    }
    return;
  }
  const focused = document.activeElement;
  if (event.key === "Enter" && focused === query) {
    event.preventDefault();
    matches.firstElementChild?.click();
  }
  if (event.key === "ArrowDown" || event.key === "ArrowUp") {
    event.preventDefault();
    const next = focused.closest("#matches a");
    if (event.key === "ArrowDown") (next?.nextElementSibling || matches.firstElementChild)?.focus();
    else (next?.previousElementSibling || query).focus();
  }
});

// Keep the current owner visible when a search opens a member directly.
function revealTopic() {
  const target = document.querySelector(":target");
  if (!target) return;
  const titles = Array.from(document.querySelectorAll("main h2"));
  const topic = titles.reverse().find(t => t === target ||
    t.compareDocumentPosition(target) & Node.DOCUMENT_POSITION_FOLLOWING);
  const links = document.querySelectorAll("aside a");
  for (const link of links) {
    if (topic && link.hash.slice(1) === topic.id) {
      link.setAttribute("aria-current", "location");
      link.parentElement.scrollTop = Math.max(0, link.offsetTop - 120);
    } else link.removeAttribute("aria-current");
  }
}
window.addEventListener("hashchange", revealTopic);
revealTopic();

for (const block of document.querySelectorAll(".example-wrap")) {
  const button = document.createElement("button");
  const code = block.querySelector("code");
  button.textContent = "Copy";
  button.setAttribute("aria-label", "Copy code");
  button.onclick = async () => {
    try {
      await navigator.clipboard.writeText(code.textContent);
      button.textContent = "Copied";
    } catch {
      const selection = window.getSelection();
      selection.selectAllChildren(code);
      button.textContent = "Selected · copy manually";
    }
    setTimeout(() => { button.textContent = "Copy"; }, 1800);
  };
  block.prepend(button);
}
