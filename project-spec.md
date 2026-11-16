# Project Specification: Delil - Business Development & Relationship Mapping Tool

## 1. Project Overview
Delil is a local-first business development and relationship mapping tool designed to aggregate, visualize, and analyze connections between diverse organizational entities and individuals. By combining a structural relationship graph with a CRM-like interaction tracker, the platform acts as a strategic radar for discovering opportunities, identifying operational bottlenecks, and leveraging personal/professional networks.

## 2. System Architecture & Approach
-   **Paradigm:** Local-first, offline-capable desktop application. Data is stored and processed locally on the user's machine to ensure privacy and low latency, with an architecture designed to support future cloud-sync capabilities.
-   **Frontend/Client:** Tauri framework utilizing **Vue 3 (Composition API) + TypeScript**. This leverages standard web technologies for a reactive UI, while utilizing a Rust backend for high-speed local system and database operations.
-   **Database:** **SurrealDB (Embedded via Rust)**. Utilizes an embedded, multi-model graph database running entirely inside the Tauri Rust backend. It natively supports node-edge data modeling, enabling rapid graph traversals and Cypher-like SQL queries without the overhead of a standalone database server.
-   **Data Visualization:** **Cytoscape.js** integrated into the Vue frontend to render interactive node-link network maps (chosen over D3 for its out-of-the-box graph physics and node manipulation features).

## 3. Core Modules & Features

### 3.1. Entity Management Module
A robust database structure to catalog organizations and institutions.
-   **Supported Entity Types:** Government Agencies, Universities, Research Centers, Private Companies, NGOs, and Institutes.
-   **Data Points:** Name, sector, scale, operational location, core activities, and categorical tags.

### 3.2. People & Network Module
Managing the individuals connected to the entities and the user.
-   **Data Points:** Name, current/past roles, contact information, and affiliation history.
-   **Role Linking:** Associating individuals with multiple entities over time (e.g., an academic researcher who also consults for a private company and sits on an NGO board).

### 3.3. Relationship & Graph Engine
The core logic mapping how different nodes (Entities and People) interact, natively supported by the SurrealDB graph engine.
-   **Edge/Relationship Types:** `SUPPLIES_TO`, `REGULATES`, `PARTNERS_WITH`, `FUNDED_BY`, `WORKS_AT`, `INTRODUCED_BY`.
-   **Pathfinding Analytics:** Rapidly querying indirect links (e.g., calculating the shortest path between a specific government official and a private company through mutual university contacts).

### 3.4. CRM & Interaction Tracker
A chronological logging system to monitor business development efforts.
-   **Interaction Types:** Calls, Emails, Physical Visits, Messages, and Meetings.
-   **Logging Details:** Date, linked entities/people, summary notes, follow-up reminders, and outcome status.
-   **Timeline View:** A unified history of all recorded touchpoints linked to specific nodes in the graph.

### 3.5. Interactive Visualization Dashboard
-   **Network Graph:** A dynamic, interactive visual map of the database. Users can click on an entity node to dynamically expand and load its 1st and 2nd-degree connections.
-   **Filtering:** Visual UI toggles to isolate specific relationship types (e.g., "Show only Supply Chain links" or "Show only Government to Company regulations").

## 4. Development Roadmap
-   **Phase 1: Local Graph DB Setup & CRUD (Weeks 1-3):** Define the graph schema (Nodes: Entity, Person, Interaction; Edges: Relationships). Build the fundamental interface for data entry interacting with the embedded SurrealDB.
-   **Phase 2: CRM & Interaction Logging (Weeks 4-5):** Implement the interaction tracker. Ensure every interaction is instantiated as a node or edge connected to the relevant people/entities in the graph.
-   **Phase 3: Graph Visualization (Weeks 6-8):** Integrate Cytoscape.js to query the graph database and visualize the native graph data directly on the application canvas.
-   **Phase 4: Export & Future-Proofing (Weeks 9-10):** Implement local file export (JSON/CSV) workflows for backups and document the schema/data models to prepare for future cloud synchronization integrations.