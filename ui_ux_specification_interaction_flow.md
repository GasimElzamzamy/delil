# UI/UX Specification & Interaction Flow — Delil

## 1. Executive Summary & Core Paradigm
Delil is a local-first B2B business development and relationship mapping desktop application designed to visualize supply chains and leverage professional networks across government, industry, and academia. The interface combines a structural relationship graph (Cytoscape.js canvas) with CRM interaction tracking (chronological touchpoint logging), operating on a responsive, theme-aware desktop workspace.

## 2. Global Layout Framework
- **Header Bar:**
  - Global Search (`Ctrl + K` / `Cmd + K`).
  - Quick Action Button (`+ Quick Log` / `+ Add Node`).
  - System Theme Switcher (Dark / Light / System Auto-detect) and Database Connection Status Indicator.
- **Collapsible Sidebar Navigation:**
  - **Expanded Mode (240px width):** Full icon + label navigation.
  - **Collapsed Mode (64px width):** Compact icon-only navigation.
  - State persisted in `localStorage`.
- **Main Workspace Area:**
  - Responsive flexbox container filling `100vh`/`100vw` with `overflow: hidden` to eliminate window scrollbars.
  - Inner panel scrolling for workspace views.

---

## 3. Navigation Tree & Sidebar Architecture

```
[◆ Delil Logo]  [❮ Collapse Button]
-----------------------------------------
 📊 Dashboard         (Strategic Radar & Overview Metrics)
 🕸️ Network Map       (Interactive Cytoscape Visual Graph)
 
 [DIRECTORY]
 🏢 Entities          (Organizations, Universities, Gov, Companies)
 👥 People            (Individuals, Roles, Affiliations)
 
 [CRM & OPERATIONS]
 📝 Interactions      (Touchpoints, Meeting Notes, Calls)
 📅 Reminders         (Follow-up Tasks & Timelines)
 
 [INTELLIGENCE]
 🎯 Pathfinding       (Shortest Path & Network Traversal)
 
-----------------------------------------
 ⚙️ Settings         (Local Backups, Schema Docs, Theme Options)
```

---

## 4. Page Layouts & Workspaces

### 4.1 Dashboard Workspace ("Strategic Radar")
- **Metrics Bar:**
  - Total Cataloged Entities (Categorized by type: Government Agency, University, Private Company, NGO, Research Center).
  - Total People Profiles.
  - Active Graph Edges (Count of directed relationships).
  - Pending CRM Reminders.
- **Quick Action Cards:**
  - *Explore Network Map:* Direct transition to the visual graph.
  - *Find Shortest Path:* Jump to intelligence network traversal matrix.
  - *Log Touchpoint:* Rapid-entry modal for interactions.
- **Recent Activity Stream:**
  - Chronological feed of added entities, established links, and touchpoints.
- **Sector Distribution View:**
  - Visual breakdown of network density across Industry, Academia, and Government sectors.

### 4.2 Network Map Workspace (Cytoscape Canvas)
- **Full Canvas Area:** Dynamic visual graph rendering nodes and directed edges (`SUPPLIES_TO`, `WORKS_AT`, `REGULATES`, `PARTNERS_WITH`, `FUNDED_BY`, `INTRODUCED_BY`).
- **Control Bar:** Filter toggles by relationship type, layout algorithm switchers (Grid, Concentric, Force-Directed), and zoom/pan controls.
- **Slide-out Inspector Drawer:** Clicking any node or edge slides open a right-hand panel displaying full metadata, connected 1st and 2nd degree links, and historical touchpoint logs without leaving the visual graph context.

### 4.3 Directory Workspaces (Entities & People)
- **Split Layout:**
  - *Left Pane (35% width):* Searchable table/list with filter chips and category badges.
  - *Right Pane (65% width):* Detailed record inspector containing editable attributes, connected graph edges, and linked interaction timeline.

### 4.4 CRM & Interaction Tracker
- **Timeline & Log View:** Dual view modes (Chronological Card Feed vs. Tabular Log).
- **Quick-Log Modal:** Universal popup modal accessible from anywhere in the app to record a meeting, phone call, email, or physical visit in under 10 seconds.

---

## 5. Primary User Interaction Flows

### Flow 1: Network Reconnaissance & Expansion
```
[ Open Delil ] ➔ [ Dashboard Overview ] ➔ [ Search "University" via Ctrl+K ]
       │
       ▼
[ Select University Node ] ➔ [ Open Inspector Panel ] ➔ [ Click "Add Linked Person" ]
       │
       ▼
[ Save Person & WORKS_AT Edge ] ➔ [ Auto-Refresh Cytoscape Graph Canvas ]
```

### Flow 2: Strategic Pathfinding Analysis
```
[ Go to Pathfinding Tab ] ➔ [ Select Source: "Government Official A" ]
       │
       ▼
[ Select Target: "Private Company B" ] ➔ [ Click "Calculate Shortest Path" ]
       │
       ▼
[ SurrealDB Traverses Graph ] ➔ [ Render Highlighted Path on Visual Canvas ]
(e.g., Official A -> University Director -> Consultant C -> Company B)
```

### Flow 3: Daily CRM Touchpoint Logging
```
[ Complete Meeting / Phone Call ] ➔ [ Click "+ Quick Log" in Header ]
       │
       ▼
[ Select Linked Person/Entity ] ➔ [ Enter Summary Notes & Set Follow-up Date ]
       │
       ▼
[ Save Interaction Node ] ➔ [ Updated in Interaction Feed & Node Timeline ]
```

---

## 6. Theme & Design System Standards
- **CSS Custom Properties:** Dynamic theme resolution using `:root` (light mode defaults) and `[data-theme="dark"]` overrides.
- **Auto System Mode:** Listens to `window.matchMedia('(prefers-color-scheme: dark)')` with manual override capability saved to `localStorage`.
- **Layout Reset:** Strict window bounds with internal scrolling panels to prevent native browser container scrollbars.