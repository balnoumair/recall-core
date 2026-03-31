// @ts-check
/// <reference path="./types.d.ts" />

// ============================================
// recall-core renderer
// ============================================

/** @type {typeof window.rcl} */
const rcl = window.rcl;

// ---- State ----
let selectedDocPath = null;
let currentLevel = "l0";
let currentSearchLevel = "l0";
let lastSearchQuery = "";

// ---- DOM refs ----
const $ = (sel) => document.querySelector(sel);
const $$ = (sel) => document.querySelectorAll(sel);

const docTree = $("#doc-tree");
const memoryList = $("#memory-list");
const searchInput = $("#search-input");
const contentArea = $("#content-area");
const emptyState = $("#empty-state");
const docView = $("#doc-view");
const docPath = $("#doc-path");
const docMeta = $("#doc-meta");
const docContent = $("#doc-content");
const searchResults = $("#search-results");
const searchResultsList = $("#search-results-list");
const searchResultsCount = $("#search-results-count");
const statusText = $("#status-text");

// ---- Status ----
function setStatus(text) {
  statusText.textContent = text;
}

// ---- Sidebar Tabs ----
$$(".sidebar__tab").forEach((tab) => {
  tab.addEventListener("click", () => {
    $$(".sidebar__tab").forEach((t) => t.classList.remove("sidebar__tab--active"));
    $$(".sidebar__panel").forEach((p) => p.classList.remove("sidebar__panel--active"));
    tab.classList.add("sidebar__tab--active");
    const panel = $(`#panel-${tab.dataset.tab}`);
    if (panel) panel.classList.add("sidebar__panel--active");

    if (tab.dataset.tab === "memories") loadMemories();
  });
});

// ---- Document Tree ----
async function loadDocuments() {
  setStatus("loading...");
  try {
    const docs = await rcl.ls();
    renderTree(docs);
    setStatus(`${docs.length} document${docs.length !== 1 ? "s" : ""}`);
  } catch (e) {
    renderTreeEmpty("Failed to load documents.");
    setStatus("error");
  }
}

function renderTree(docs) {
  if (!docs || docs.length === 0) {
    renderTreeEmpty("No documents yet.<br/>Ingest something to begin.");
    return;
  }

  // Group by first path segment
  const groups = {};
  for (const doc of docs) {
    const parts = doc.path.split("/");
    const group = parts.length > 1 ? parts[0] : "/";
    if (!groups[group]) groups[group] = [];
    groups[group].push(doc);
  }

  let html = "";
  for (const [group, items] of Object.entries(groups)) {
    html += `<div class="tree__group">`;
    html += `<div class="tree__group-header">
      <span class="tree__group-arrow">&#9662;</span>${escHtml(group)}/
    </div>`;
    html += `<div class="tree__group-items">`;
    for (const item of items) {
      const name = item.path.split("/").slice(1).join("/") || item.path;
      const selected = item.path === selectedDocPath ? " tree__item--selected" : "";
      html += `<div class="tree__item${selected}" data-path="${escAttr(item.path)}">
        <span class="tree__item-icon">&#9702;</span>
        <span class="tree__item-name" title="${escAttr(item.path)}">${escHtml(name)}</span>
      </div>`;
    }
    html += `</div></div>`;
  }

  docTree.innerHTML = html;

  // Collapse/expand groups
  docTree.querySelectorAll(".tree__group-header").forEach((header) => {
    header.addEventListener("click", () => {
      header.parentElement.classList.toggle("tree__group--collapsed");
    });
  });

  // Select document
  docTree.querySelectorAll(".tree__item").forEach((item) => {
    item.addEventListener("click", () => {
      selectDocument(item.dataset.path);
    });
  });
}

function renderTreeEmpty(msg) {
  docTree.innerHTML = `<div class="tree__empty">${msg}</div>`;
}

// ---- Select Document ----
async function selectDocument(path) {
  selectedDocPath = path;
  currentLevel = "l0";

  // Update tree selection
  docTree.querySelectorAll(".tree__item").forEach((el) => {
    el.classList.toggle("tree__item--selected", el.dataset.path === path);
  });

  // Show doc view
  emptyState.classList.add("hidden");
  searchResults.classList.add("hidden");
  docView.classList.remove("hidden");

  docPath.textContent = path;
  docContent.textContent = "Loading...";
  docMeta.textContent = "";

  // Reset level buttons
  docView.querySelectorAll(".level-btn").forEach((btn) => {
    btn.classList.toggle("level-btn--active", btn.dataset.level === "l0");
  });

  await loadDocContent(path, "l0");
}

async function loadDocContent(path, level) {
  try {
    const result = await rcl.get(path, level);
    if (result) {
      docContent.textContent = result.content || "(empty)";
      docMeta.textContent = `score: ${result.score?.toFixed(3) || "—"}`;
    } else {
      docContent.textContent = "(document not found)";
    }
  } catch (e) {
    docContent.textContent = `Error: ${e.message || e}`;
  }
}

// Level buttons (document view)
docView.querySelectorAll(".level-btn").forEach((btn) => {
  btn.addEventListener("click", () => {
    if (!selectedDocPath) return;
    currentLevel = btn.dataset.level;
    docView.querySelectorAll(".level-btn").forEach((b) =>
      b.classList.toggle("level-btn--active", b.dataset.level === currentLevel)
    );
    loadDocContent(selectedDocPath, currentLevel);
  });
});

// Remove document
$("#btn-remove-doc").addEventListener("click", async () => {
  if (!selectedDocPath) return;
  try {
    await rcl.rm(selectedDocPath);
    selectedDocPath = null;
    docView.classList.add("hidden");
    emptyState.classList.remove("hidden");
    await loadDocuments();
    setStatus("removed");
  } catch (e) {
    setStatus("remove failed");
  }
});

// ---- Search ----
searchInput.addEventListener("keydown", async (e) => {
  if (e.key !== "Enter") return;
  const query = searchInput.value.trim();
  if (!query) return;

  lastSearchQuery = query;
  currentSearchLevel = "l0";
  await performSearch(query, "l0");
});

async function performSearch(query, level) {
  setStatus("searching...");

  emptyState.classList.add("hidden");
  docView.classList.add("hidden");
  searchResults.classList.remove("hidden");
  searchResultsList.innerHTML = `<div class="tree__empty"><span class="spinner"></span>Searching...</div>`;

  try {
    const results = await rcl.search(query, level, 10);
    renderSearchResults(results, level);
    setStatus(`${results.length} result${results.length !== 1 ? "s" : ""}`);
  } catch (e) {
    searchResultsList.innerHTML = `<div class="tree__empty">Search failed: ${escHtml(e.message || String(e))}</div>`;
    setStatus("search error");
  }
}

function renderSearchResults(results, level) {
  // Update level buttons
  searchResults.querySelectorAll(".level-btn").forEach((btn) => {
    btn.classList.toggle("level-btn--active", btn.dataset.level === level);
  });

  searchResultsCount.textContent = `${results.length} result${results.length !== 1 ? "s" : ""} for "${escHtml(lastSearchQuery)}"`;

  if (results.length === 0) {
    searchResultsList.innerHTML = `<div class="tree__empty">No results found.</div>`;
    return;
  }

  let html = "";
  for (const r of results) {
    const scoreClass = r.score > 0.8 ? "high" : r.score > 0.5 ? "mid" : "low";
    html += `<div class="result-card" data-path="${escAttr(r.path)}">
      <div class="result-card__header">
        <span class="result-card__path">${escHtml(r.path)}</span>
        <span class="result-card__score result-card__score--${scoreClass}">${r.score.toFixed(3)}</span>
      </div>
      <div class="result-card__content">${escHtml(r.content)}</div>
    </div>`;
  }

  searchResultsList.innerHTML = html;

  // Click to select document
  searchResultsList.querySelectorAll(".result-card").forEach((card) => {
    card.addEventListener("click", () => {
      selectDocument(card.dataset.path);
    });
  });
}

// Search level buttons
searchResults.querySelectorAll(".level-btn[data-context='search']").forEach((btn) => {
  btn.addEventListener("click", () => {
    if (!lastSearchQuery) return;
    currentSearchLevel = btn.dataset.level;
    performSearch(lastSearchQuery, currentSearchLevel);
  });
});

// ---- Memories ----
async function loadMemories() {
  try {
    const memories = await rcl.memories();
    renderMemories(memories);
  } catch (e) {
    memoryList.innerHTML = `<div class="tree__empty">Failed to load memories.</div>`;
  }
}

function renderMemories(memories) {
  if (!memories || memories.length === 0) {
    memoryList.innerHTML = `<div class="tree__empty">No memories stored.</div>`;
    return;
  }

  let html = "";
  for (const m of memories) {
    const date = m.updated_at ? new Date(m.updated_at).toLocaleDateString() : "";
    html += `<div class="memory-item">
      <div class="memory-item__key">${escHtml(m.key)}</div>
      <div class="memory-item__value">${escHtml(m.value)}</div>
      <div class="memory-item__date">${escHtml(date)}</div>
      <div class="memory-item__actions">
        <button class="btn btn--sm btn--danger" data-forget-key="${escAttr(m.key)}">Forget</button>
      </div>
    </div>`;
  }

  memoryList.innerHTML = html;

  memoryList.querySelectorAll("[data-forget-key]").forEach((btn) => {
    btn.addEventListener("click", async (e) => {
      e.stopPropagation();
      try {
        await rcl.forget(btn.dataset.forgetKey);
        await loadMemories();
      } catch (err) {
        setStatus("forget failed");
      }
    });
  });
}

// ---- Modals ----
function showModal(id) {
  $(id).classList.remove("hidden");
}

function hideModal(id) {
  $(id).classList.add("hidden");
}

// Add Resource modal
$("#btn-add-resource").addEventListener("click", () => {
  $("#ingest-source").value = "";
  $("#ingest-prefix").value = "";
  showModal("#modal-add-resource");
  setTimeout(() => $("#ingest-source").focus(), 50);
});

$("#btn-cancel-ingest").addEventListener("click", () => hideModal("#modal-add-resource"));

$("#btn-browse").addEventListener("click", async () => {
  const path = await rcl.openPathDialog();
  if (path) $("#ingest-source").value = path;
});

$("#btn-confirm-ingest").addEventListener("click", async () => {
  const source = $("#ingest-source").value.trim();
  if (!source) return;
  const prefix = $("#ingest-prefix").value.trim() || undefined;

  hideModal("#modal-add-resource");
  setStatus("ingesting...");

  try {
    await rcl.ingest(source, prefix);
    await loadDocuments();
    setStatus("ingested");
  } catch (e) {
    setStatus(`ingest failed: ${e.message || e}`);
  }
});

// Add Memory modal
$("#btn-add-memory").addEventListener("click", () => {
  $("#memory-key").value = "";
  $("#memory-value").value = "";
  showModal("#modal-add-memory");
  setTimeout(() => $("#memory-key").focus(), 50);
});

$("#btn-cancel-memory").addEventListener("click", () => hideModal("#modal-add-memory"));

$("#btn-confirm-memory").addEventListener("click", async () => {
  const key = $("#memory-key").value.trim();
  const value = $("#memory-value").value.trim();
  if (!key || !value) return;

  hideModal("#modal-add-memory");

  try {
    await rcl.remember(key, value);
    await loadMemories();
    setStatus("remembered");
  } catch (e) {
    setStatus(`remember failed: ${e.message || e}`);
  }
});

// Close modals on overlay click
$$(".modal-overlay").forEach((overlay) => {
  overlay.addEventListener("click", (e) => {
    if (e.target === overlay) overlay.classList.add("hidden");
  });
});

// Close modals on Escape
document.addEventListener("keydown", (e) => {
  if (e.key === "Escape") {
    $$(".modal-overlay").forEach((m) => m.classList.add("hidden"));
  }
});

// ---- Helpers ----
function escHtml(str) {
  if (!str) return "";
  return String(str)
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

function escAttr(str) {
  return escHtml(str);
}

// ---- Init ----
loadDocuments();
