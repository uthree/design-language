// The parts taken from Auris Studio in December 2026, as the gpui example `studio_parts` shows
// them: one card each, added to the showcase's component gallery.
import { contextMenu, hydrate } from "./atelier/atelier.js";

const gallery = document.querySelector('[data-view="components"] .gallery');

function card(title, build) {
  const section = document.createElement("div");
  section.className = "at-card at-card--padded";
  section.innerHTML = `<div class="at-section-header"><h3 class="at-heading"></h3></div>`;
  section.querySelector("h3").textContent = title;
  build(section);
  gallery.append(section);
  hydrate(section);
  return section;
}

// ContextMenu: right-click the clip, or press the button.
card("Context menu", (section) => {
  const state = { loop: true, mute: false };
  const said = document.createElement("p");
  said.className = "at-muted";
  said.textContent = "Right-click the clip, or press the button.";
  const open = (x, y) =>
    contextMenu({
      x,
      y,
      title: "Verse 2",
      items: [
        { label: "Rename", shortcut: "F2", onSelect: () => (said.textContent = "Renamed") },
        { label: "Duplicate", shortcut: "Ctrl+D", onSelect: () => (said.textContent = "Duplicated") },
        "separator",
        { heading: "Playback" },
        { label: "Loop", checked: state.loop, onSelect: () => (state.loop = !state.loop) },
        { label: "Mute", checked: state.mute, onSelect: () => (state.mute = !state.mute) },
        { label: "Freeze", disabled: true },
        "separator",
        { label: "Delete", icon: "trash", danger: true, onSelect: () => (said.textContent = "Deleted") },
      ],
    });
  const row = document.createElement("div");
  row.className = "row";
  const clip = document.createElement("div");
  clip.className = "studio-clip";
  clip.textContent = "Verse 2 · right-click";
  clip.addEventListener("contextmenu", (event) => {
    event.preventDefault();
    open(event.clientX, event.clientY);
  });
  const add = document.createElement("button");
  add.className = "at-button";
  add.innerHTML = `<span data-icon="plus"></span>Add a technique`;
  add.addEventListener("click", () => {
    const box = add.getBoundingClientRect();
    open(box.left, box.bottom + 4);
  });
  row.append(clip, add);
  section.append(row, said);
  if (new URLSearchParams(location.search).has("menu")) {
    requestAnimationFrame(() => {
      const box = clip.getBoundingClientRect();
      open(box.left + 40, box.top + 30);
    });
  }
});

// Scrollbar: a panel taller than its box.
card("Scrollbar", (section) => {
  const list = document.createElement("div");
  list.className = "at-scroll studio-scroll";
  for (let index = 1; index <= 40; index++) {
    const row = document.createElement("div");
    row.className = "at-list-item";
    row.textContent = `Take ${index}`;
    list.append(row);
  }
  section.append(list);
});
