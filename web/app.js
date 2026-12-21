const badge = document.getElementById("wasm-badge");

let wasm;
try {
  wasm = await import("./pkg/kcd_wasm.js");
  await wasm.default();
  if (badge) {
    badge.textContent = "Rust + WASM Active";
    badge.classList.add("active");
  }
} catch (err) {
  console.error("Rust + WASM bundle failed to load:", err);
  if (badge) badge.textContent = "WASM Required";
  throw err;
}

const syncScreenTier = () => {
  document.documentElement.dataset.screen = wasm.viewport_tier(window.innerWidth);
};
syncScreenTier();
window.addEventListener("resize", syncScreenTier);

const CATEGORIES = JSON.parse(wasm.categories_json());
const STORAGE_KEY = "kcd_order_plan_v1";

let currentCategory = CATEGORIES[0] || "All";
let currentQuery = "";
let picks = [];

try {
  const saved = JSON.parse(localStorage.getItem(STORAGE_KEY) || "[]");
  if (Array.isArray(saved)) picks = saved.filter((n) => Number.isInteger(n));
} catch {
  picks = [];
}

const tabsEl = document.getElementById("tabs");
const gridEl = document.getElementById("menu-grid");
const searchEl = document.getElementById("search");
const countEl = document.getElementById("checklist-count");
const clearBtn = document.getElementById("clear-checklist");

function savePicks() {
  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(picks));
  } catch {
    // ignore storage errors
  }
}

function updateChecklistBar() {
  const { count } = JSON.parse(wasm.checklist_summary_json(picks.join(",")));
  if (countEl) countEl.textContent = String(count);
}

function renderTabs() {
  if (!tabsEl) return;
  tabsEl.replaceChildren(
    ...CATEGORIES.map((cat) => {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.textContent = cat;
      btn.setAttribute("role", "tab");
      btn.setAttribute("aria-selected", String(cat === currentCategory));
      btn.onclick = () => {
        currentCategory = cat;
        renderTabs();
        renderMenu();
      };
      return btn;
    })
  );
}

function renderMenu() {
  if (!gridEl) return;
  const items = JSON.parse(wasm.menu_json(currentCategory, currentQuery));
  if (items.length === 0) {
    const empty = document.createElement("p");
    empty.className = "section-sub";
    empty.textContent = "No matching items found. Try clearing your search!";
    gridEl.replaceChildren(empty);
    return;
  }

  gridEl.replaceChildren(
    ...items.map((item) => {
      const card = document.createElement("article");
      card.className = "menu-card";

      const cat = document.createElement("span");
      cat.className = "menu-cat";
      cat.textContent = item.category;

      const title = document.createElement("h3");
      title.className = "menu-title";
      title.textContent = item.name;

      const note = document.createElement("p");
      note.className = "menu-note";
      note.textContent = item.note;

      const pickBtn = document.createElement("button");
      pickBtn.type = "button";
      const inList = picks.includes(item.id);
      pickBtn.className = `pick-btn${inList ? " picked" : ""}`;
      pickBtn.textContent = inList ? "In Order Plan ✓" : "+ Add to Order Plan";
      pickBtn.onclick = () => {
        picks = picks.includes(item.id)
          ? picks.filter((id) => id !== item.id)
          : [...picks, item.id];
        savePicks();
        updateChecklistBar();
        renderMenu();
      };

      card.append(cat, title, note, pickBtn);
      return card;
    })
  );
}

if (searchEl) {
  searchEl.addEventListener("input", (e) => {
    currentQuery = e.target.value;
    renderMenu();
  });
}

if (clearBtn) {
  clearBtn.onclick = () => {
    picks = [];
    savePicks();
    updateChecklistBar();
    renderMenu();
  };
}

renderTabs();
renderMenu();
updateChecklistBar();
