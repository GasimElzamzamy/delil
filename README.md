<div align="center">

# Delil

**Local-First, Graph-Based Entity & Relationship Management System**

Model, store, analyze, and visualize complex networks between companies, universities, institutions, and key people — entirely offline on your machine.

<p>
  <img src="https://img.shields.io/badge/Tauri-v2-24C8DB?style=for-the-badge&logo=tauri&logoColor=white" alt="Tauri v2" />
  <img src="https://img.shields.io/badge/Rust-Backend-000000?style=for-the-badge&logo=rust&logoColor=white" alt="Rust" />
  <img src="https://img.shields.io/badge/Vue.js-3-4FC08D?style=for-the-badge&logo=vuedotjs&logoColor=white" alt="Vue 3" />
  <img src="https://img.shields.io/badge/TypeScript-5-3178C6?style=for-the-badge&logo=typescript&logoColor=white" alt="TypeScript" />
  <img src="https://img.shields.io/badge/SurrealDB-SurrealKV-FF00A0?style=for-the-badge&logo=surrealdb&logoColor=white" alt="SurrealDB" />
  <img src="https://img.shields.io/badge/Cytoscape.js-Graph-EA580C?style=for-the-badge" alt="Cytoscape.js" />
</p>

<p>
  <a href="#-demo">Demo</a> •
  <a href="#-why-delil">Why Delil?</a> •
  <a href="#-features">Features</a> •
  <a href="#-architecture">Architecture</a> •
  <a href="#-screenshots">Screenshots</a> •
  <a href="#-getting-started">Getting Started</a> •
  <a href="#-roadmap">Roadmap</a>
</p>

![Delil Map Workspace](docs/assets/map-workspace-connected.png)

</div>

---

## 🎥 Demo

[![Watch the Delil Demo](docs/assets/map-workspace-connected.png)](https://youtu.be/PhuL5PP_PTk)
---

## 💡 Why Delil?

Traditional relational CRMs store records in flat tables, meaning every indirect connection (supplier → partner → investor → decision maker) requires increasingly expensive `JOIN` queries—and most of them force your private network onto third-party cloud servers.

**Delil** combines a native **embedded graph database (SurrealDB / SurrealKV)** with a lightweight **Tauri v2 + Rust** desktop shell so your data never leaves your computer.

| Feature                          | Delil (Local-First Graph)               | Traditional Relational CRM     |
| :------------------------------- | :-------------------------------------- | :----------------------------- |
| **Data Model**                   | Document + Graph (Nodes & Edges)        | Flat Tables (Rows & Columns)   |
| **Multi-Hop / Indirect Queries** | Native & fast graph traversal           | Slow multi-`JOIN` queries      |
| **Data Privacy**                 | 100% local embedded database            | Usually cloud-hosted           |
| **Dynamic Entity Schemas**       | Runtime custom fields, colors & shapes  | Rigid / partially customizable |
| **Interactive Network Map**      | Built-in Cytoscape.js layouts & filters | Rarely included                |
| **Internet / Server Required**   | No                                      | Usually yes                    |

---

## ✨ Features

* **Dynamic Entity Type & Schema Builder:** Define your own entity categories (e.g., *Company*, *Person*, *University*, *Project*) at runtime with custom metadata fields (text, number, dropdown), display name templates (`{field_key}`), and graph node styling (shape & color).
* **Auto-Generated CRUD & Directed Relationships:** Dynamic forms are automatically generated from your active schemas. Model directed relationships (`SELLS_TO`, `WORKS_AT`, `STUDY_AT`, etc.) with dual-layer duplicate prevention via **Rust validation** and **SurrealDB `UNIQUE` indexes**.
* **Interactive Network Map (Cytoscape.js):**
  * **Hover-to-Highlight (Fade-Out):** Hovering over any node or edge highlights its direct connections while fading out unrelated elements.
  * **Connected-Only Toggle (`Showing Connected` / `Hide Unconnected`):** Instantly hide isolated nodes to focus on active relationship clusters.
  * **Layout & Label Controls:** Switch between **Grid**, **Concentric**, and **Force-Directed (COSE)** layouts; re-run or persist layouts; toggle compact node labels and hover-only edge labels.
  * **Fast Exploration:** Instant node search (`Ctrl+F`), entity/relationship type filters, zoom/fit controls, and floating info cards.
* **Data Management & Safety:** Local JSON/CSV **import & export** alongside one-click **database backup & restore**.
* **Dashboard:** Built-in overview displaying core entity and network summaries.

---

## 🏗 Architecture

### Tech Stack

```mermaid
graph TD;
  A["Frontend Layer (Vue 3 + TypeScript)"]-->B["Dynamic Forms & Modular UI"];
  A-->C["Graph Visualization (Cytoscape.js)"];
  B<-->D["Tauri v2 IPC Bridge (invoke)"];
  C<-->D;
  D<-->E["Backend Layer (Rust)"];
  E<-->F["Business Logic & Validation"];
  F<-->G[("Embedded SurrealDB (SurrealKV)")];
```

### System Data Flow

```mermaid
graph TD;
  U["User Action"]-->S["Schema Creation (Entity Type / Fields)"];
  U-->C["Entity & Relationship CRUD"];
  U-->Q["Graph & Network Query"];
  S-->IPC["Tauri v2 IPC (invoke Commands)"];
  C-->IPC;
  Q-->IPC;
  IPC-->R["Rust Command Handlers (Validation & Logic)"];
  R<-->DB[("Embedded SurrealDB (SurrealKV)")];
  R-->J["JSON Response"];
  J-->UI["Vue 3 UI & Floating Info Cards"];
  J-->CY["Cytoscape.js Map (Concentric / Grid / COSE)"];
```

---

## 📸 Screenshots

|                Schema Builder (Entity Types)                |                Auto-Generated Entity Form                 |
| :---------------------------------------------------------: | :-------------------------------------------------------: |
| ![Entity Types Schema](docs/assets/entity-types-schema.png) | ![Create Entity Node](docs/assets/create-entity-form.png) |

|                 Controls, Layouts & Filters                  |                      Connected Network View                       |
| :----------------------------------------------------------: | :---------------------------------------------------------------: |
| ![Map Controls & Filters](docs/assets/map-controls-grid.png) | ![Connected Network Map](docs/assets/map-workspace-connected.png) |

---

## 🚀 Getting Started

### Prerequisites

* [Node.js](https://nodejs.org/) (LTS) & npm/pnpm
* [Rust](https://www.rust-lang.org/tools/install) (stable toolchain)
* [Tauri v2 system prerequisites](https://v2.tauri.app/start/prerequisites/) for your OS (Windows WebView2 / Linux `webkit2gtk`)

### Installation & Development

```bash
# 1. Clone the repository
git clone [https://github.com/GasimElzamzamy/delil.git](https://github.com/GasimElzamzamy/delil.git)
cd delil

# 2. Install frontend dependencies
npm install

# 3. Run in development mode (launches native desktop window)
npm run tauri dev
```

### Production Build

```bash
npm run tauri build
```

---

## 📁 Project Structure

```text
delil/
├── src/                  # Vue 3 + TypeScript frontend
│   ├── components/       # Modular UI, dynamic forms & floating cards
│   ├── views/            # Dashboard, Map Workspace, Entities, Relations, Settings
│   └── main.ts
├── src-tauri/            # Rust backend & Tauri v2 configuration
│   ├── src/              # IPC command handlers, validation & SurrealKV integration
│   ├── Cargo.toml
│   └── tauri.conf.json
└── docs/
    └── assets/           # README screenshots & demo media
```

---

## 🗺 Roadmap

- [x] Tauri v2 + Rust + Vue 3 (TypeScript) IPC architecture
- [x] Embedded SurrealDB (SurrealKV) local-first persistence
- [x] Dynamic entity type & custom metadata schema builder
- [x] Auto-generated CRUD forms & directed relationship management
- [x] Duplicate prevention (Rust checks + DB `UNIQUE` indexes)
- [x] Interactive Cytoscape.js map (layouts, hover-fade, filters, search)
- [x] Data import/export & local database backup/restore
- [x] Core Dashboard overview
- [ ] **CRM Module:** Meeting notes, follow-up tasks, reminders, and interaction history directly on graph nodes
- [ ] **Enhanced Dashboard:** Customizable widgets, richer network metrics, and interactive summaries

---

## 👤 Author

**Gasim Elzamzamy Hassan Ahmed**  
Information Systems Engineering — Kocaeli University  
🌐 [gasimelzamzamy.com](https://gasimelzamzamy.com)

---

## 📄 License

**Source-Available — All Rights Reserved.**  
Copyright © 2026 **Gasim Elzamzamy Hassan Ahmed**.

This repository is publicly visible for portfolio, academic, and presentation purposes only. Commercial use, redistribution, or resale of this software or its source code is strictly prohibited without prior written permission. See [LICENSE](LICENSE) for details.