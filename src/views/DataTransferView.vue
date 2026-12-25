<script setup lang="ts">

import { ref, computed, watch, onMounted } from 'vue';
import { open, save } from '@tauri-apps/plugin-dialog';
import {
    useDb,
    type CsvPreviewResult,
    type ImportSummary,
    type BackupSummary,
    type RestoreSummary
} from '../composables/useDb';

const {
    entityTypes,
    relationTypes,
    loadEntityTypes,
    loadRelationTypes,
    formatFromTemplate,
    inspectCsvFile,
    importEntitiesCsv,
    importRelationshipsCsv,
    exportBackup,
    importBackup
} = useDb();

const activeSubTab = ref<'import' | 'backup' | 'reports'>('import');

// CSV File & Preview State
const selectedFilePath = ref('');
const csvPreview = ref<CsvPreviewResult | null>(null);
const importing = ref(false);
const importSummary = ref<ImportSummary | null>(null);

// Import Target Config
const importTarget = ref<'entities' | 'relationships'>('entities');
const selectedEntityType = ref('');
const columnMapping = ref<Record<string, string>>({});
const dedupField = ref('__name__');
const dedupMode = ref<'skip' | 'update' | 'allow'>('skip');

// Relationship Import Config
const selectedRelationType = ref('');
const fromColumn = ref('');
const toColumn = ref('');

const activeEntitySchema = computed(() =>
    entityTypes.value.find((t) => t.name === selectedEntityType.value)
);

// Auto-map CSV headers to schema keys/labels whenever entity type or CSV changes
watch([selectedEntityType, csvPreview], () => {
    columnMapping.value = {};
    if (!activeEntitySchema.value || !csvPreview.value) return;

    const normalize = (s: string) => s.trim().toLowerCase().replace(/[\s-]+/g, '_');
    const headers = csvPreview.value.headers;

    for (const field of activeEntitySchema.value.fields) {
        const match = headers.find(
            (h) => normalize(h) === normalize(field.key) || normalize(h) === normalize(field.label)
        );
        if (match) {
            columnMapping.value[field.key] = match;
        }
    }
});

// Live preview of how the first 5 CSV rows will resolve using label_template
const mappedPreviewRows = computed(() => {
    if (!activeEntitySchema.value || !csvPreview.value) return [];
    const headerIdx = new Map(csvPreview.value.headers.map((h, i) => [h, i]));

    return csvPreview.value.sample_rows.map((row) => {
        const attrs: Record<string, any> = {};
        for (const field of activeEntitySchema.value!.fields) {
            const col = columnMapping.value[field.key];
            if (col !== undefined && headerIdx.has(col)) {
                attrs[field.key] = row[headerIdx.get(col)!] || '';
            }
        }
        return {
            resolvedName: formatFromTemplate(
                activeEntitySchema.value,
                attrs,
                activeEntitySchema.value!.label
            ),
            attrs,
        };
    });
});

const delimiterChoice = ref<'auto' | ',' | ';' | '\t' | '|'>('auto');
const unknownOptionMode = ref<'auto_add' | 'clear' | 'skip'>('auto_add');

const backingUp = ref(false);
const restoring = ref(false);
const lastBackup = ref<BackupSummary | null>(null);
const lastRestore = ref<RestoreSummary | null>(null);


function formatBytes(bytes: number): string {
    if (bytes < 1024) return `${bytes} B`;
    if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
    return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
}

async function handleExportBackup() {
    const today = new Date().toISOString().slice(0, 10);
    const filePath = await save({
        defaultPath: `delil_backup_${today}.surql`,
        filters: [{ name: 'SurrealQL Backup', extensions: ['surql'] }],
    });
    if (!filePath) return;

    backingUp.value = true;
    lastBackup.value = null;
    try {
        lastBackup.value = await exportBackup(filePath);
    } catch (err) {
        alert(`Backup failed: ${err}`);
    } finally {
        backingUp.value = false;
    }
}

async function handleRestoreBackup() {
    const filePath = await open({
        multiple: false,
        filters: [{ name: 'SurrealQL Backup', extensions: ['surql'] }],
    });
    if (!filePath || typeof filePath !== 'string') return;

    const confirmed = confirm(
        'Restore database from this backup?\n\nA safety snapshot of your current database will be saved automatically before importing.'
    );
    if (!confirmed) return;

    restoring.value = true;
    lastRestore.value = null;
    try {
        lastRestore.value = await importBackup(filePath);
    } catch (err) {
        alert(`Restore failed: ${err}`);
    } finally {
        restoring.value = false;
    }
}

async function reloadCsvInspection() {
    if (!selectedFilePath.value) return;
    try {
        csvPreview.value = await inspectCsvFile(selectedFilePath.value, delimiterChoice.value);
    } catch (err) {
        alert(`Failed to inspect CSV: ${err}`);
    }
}

async function pickCsvFile() {
    const file = await open({
        multiple: false,
        filters: [{ name: 'CSV Files', extensions: ['csv', 'tsv', 'txt'] }],
    });
    if (!file || typeof file !== 'string') return;

    selectedFilePath.value = file;
    importSummary.value = null;

    await reloadCsvInspection();
    if (!csvPreview.value) return;

    // Auto-guess source/target columns for relationships
    const lowerHeaders = csvPreview.value.headers.map((h) => h.toLowerCase());
    const fromGuess = lowerHeaders.findIndex((h) => ['from', 'source', 'in', 'origin'].includes(h));
    const toGuess = lowerHeaders.findIndex((h) => ['to', 'target', 'out', 'destination'].includes(h));
    if (fromGuess !== -1) fromColumn.value = csvPreview.value.headers[fromGuess];
    if (toGuess !== -1) toColumn.value = csvPreview.value.headers[toGuess];
}

async function runImport() {
    if (!selectedFilePath.value) return;
    importing.value = true;
    importSummary.value = null;

    try {
        if (importTarget.value === 'entities') {
            if (!selectedEntityType.value) return;
            importSummary.value = await importEntitiesCsv(
                selectedFilePath.value,
                selectedEntityType.value,
                columnMapping.value,
                dedupField.value,
                dedupMode.value,
                unknownOptionMode.value,
                delimiterChoice.value
            );
        } else {
            if (!selectedRelationType.value || !fromColumn.value || !toColumn.value) return;
            importSummary.value = await importRelationshipsCsv(
                selectedFilePath.value,
                selectedRelationType.value,
                fromColumn.value,
                toColumn.value,
                delimiterChoice.value
            );
        }
    } catch (err) {
        alert(`Import failed: ${err}`);
    } finally {
        importing.value = false;
    }
}

onMounted(() => {
    loadEntityTypes();
    loadRelationTypes();
});
</script>

<template>
    <div class="data-workspace">
        <nav class="sub-nav">
            <button :class="{ active: activeSubTab === 'import' }" @click="activeSubTab = 'import'">
                CSV Import
            </button>
            <button :class="{ active: activeSubTab === 'backup' }" @click="activeSubTab = 'backup'">
                Backup & Restore
            </button>
            <button :class="{ active: activeSubTab === 'reports' }" @click="activeSubTab = 'reports'">
                Filtered Reports
            </button>
        </nav>

        <!-- TAB 1: CSV IMPORTER -->
        <div v-if="activeSubTab === 'import'" class="section-card">
            <div class="section-header">
                <div>
                    <h3>Smart CSV Importer</h3>
                    <p>Map scraped CSV columns to schema fields with automatic validation and deduplication.</p>
                </div>
                <button class="btn-primary" @click="pickCsvFile">Select CSV File</button>
            </div>

            <div v-if="selectedFilePath && csvPreview" class="import-body">
                <div class="file-banner">
                    <div>
                        <strong>Selected File:</strong> <code>{{ selectedFilePath }}</code>
                    </div>
                    <div style="display: flex; align-items: center; gap: 0.5rem;">
                        <span class="badge">{{ csvPreview.total_rows }} rows</span>
                        <select v-model="delimiterChoice" @change="reloadCsvInspection"
                            style="width: auto; padding: 0.3rem 0.6rem; font-size: 0.8rem;">
                            <option value="auto">Delimiter: Auto ({{ csvPreview.delimiter }})</option>
                            <option value=",">Comma (,)</option>
                            <option value=";">Semicolon (;)</option>
                            <option value="&#9;">Tab (\t)</option>
                            <option value="|">Pipe (|)</option>
                        </select>
                    </div>
                </div>

                <!-- Target Selection -->
                <div class="form-row">
                    <div class="field-group">
                        <label>Import Into *</label>
                        <select v-model="importTarget">
                            <option value="entities">Entities (Nodes)</option>
                            <option value="relationships">Relationships (Edges)</option>
                        </select>
                    </div>

                    <div v-if="importTarget === 'entities'" class="field-group">
                        <label>Target Entity Type *</label>
                        <select v-model="selectedEntityType">
                            <option value="" disabled>-- Choose Entity Type --</option>
                            <option v-for="t in entityTypes" :key="t.id" :value="t.name">
                                {{ t.label }} ({{ t.name }})
                            </option>
                        </select>
                    </div>

                    <div v-else class="field-group">
                        <label>Target Relation Type *</label>
                        <select v-model="selectedRelationType">
                            <option value="" disabled>-- Choose Relation Type --</option>
                            <option v-for="r in relationTypes" :key="r.id" :value="r.name">
                                {{ r.label }} ({{ r.name }})
                            </option>
                        </select>
                    </div>
                </div>

                <!-- ENTITY COLUMN MAPPING -->
                <template v-if="importTarget === 'entities' && activeEntitySchema">
                    <div class="mapping-box">
                        <h4>Column Mapping</h4>
                        <div v-for="field in activeEntitySchema.fields" :key="field.key" class="map-row">
                            <div class="schema-col-label">
                                <strong>{{ field.label }}</strong>
                                <span v-if="field.required" class="req-star">*</span>
                                <code>{{ field.key }}</code>
                            </div>
                            <span class="arrow">←</span>
                            <select v-model="columnMapping[field.key]">
                                <option value="">-- Ignore / Leave Empty --</option>
                                <option v-for="h in csvPreview.headers" :key="h" :value="h">{{ h }}</option>
                            </select>
                        </div>
                    </div>

                    <!-- Deduplication Controls -->
                    <div class="form-row">
                        <div class="field-group">
                            <label>Duplicate Match Key</label>
                            <select v-model="dedupField">
                                <option value="__name__">Resolved Display Name</option>
                                <option v-for="f in activeEntitySchema.fields" :key="f.key" :value="f.key">
                                    {{ f.label }} ({{ f.key }})
                                </option>
                            </select>
                        </div>

                        <div class="field-group">
                            <label>When Duplicate Exists</label>
                            <select v-model="dedupMode">
                                <option value="skip">Skip Row</option>
                                <option value="update">Update Existing Entity</option>
                                <option value="allow">Allow Duplicate</option>
                            </select>
                        </div>
                    </div>

                    <div class="field-group">
                        <label>New Dropdown (Select) Values in CSV</label>
                        <select v-model="unknownOptionMode">
                            <option value="auto_add">Auto-add new options to schema (Recommended for scraped data)
                            </option>
                            <option value="clear">Leave field blank if not in dropdown</option>
                            <option value="skip">Strict: Skip row if value is not in dropdown</option>
                        </select>
                    </div>

                    <!-- Live Resolved Preview Table -->
                    <div v-if="mappedPreviewRows.length > 0" class="preview-box">
                        <h4>Live Resolution Preview (First {{ mappedPreviewRows.length }} Rows)</h4>
                        <table class="preview-table">
                            <thead>
                                <tr>
                                    <th>Resolved Display Name</th>
                                    <th v-for="f in activeEntitySchema.fields" :key="f.key">{{ f.label }}</th>
                                </tr>
                            </thead>
                            <tbody>
                                <tr v-for="(row, idx) in mappedPreviewRows" :key="idx">
                                    <td><strong>{{ row.resolvedName }}</strong></td>
                                    <td v-for="f in activeEntitySchema.fields" :key="f.key">{{ row.attrs[f.key] || '—'
                                        }}</td>
                                </tr>
                            </tbody>
                        </table>
                    </div>

                    <button class="btn-primary" :disabled="importing" @click="runImport">
                        {{ importing ? 'Importing...' : `Import ${csvPreview.total_rows} Rows` }}
                    </button>
                </template>

                <!-- RELATIONSHIP COLUMN MAPPING -->
                <template v-if="importTarget === 'relationships' && selectedRelationType">
                    <div class="mapping-box">
                        <h4>Endpoint Column Mapping (Match Entity Name or ID)</h4>
                        <div class="form-row">
                            <div class="field-group">
                                <label>Source Node Column (From) *</label>
                                <select v-model="fromColumn">
                                    <option value="" disabled>-- Select CSV Column --</option>
                                    <option v-for="h in csvPreview.headers" :key="h" :value="h">{{ h }}</option>
                                </select>
                            </div>
                            <div class="field-group">
                                <label>Target Node Column (To) *</label>
                                <select v-model="toColumn">
                                    <option value="" disabled>-- Select CSV Column --</option>
                                    <option v-for="h in csvPreview.headers" :key="h" :value="h">{{ h }}</option>
                                </select>
                            </div>
                        </div>
                    </div>

                    <button class="btn-primary" :disabled="importing || !fromColumn || !toColumn" @click="runImport">
                        {{ importing ? 'Linking...' : `Import ${csvPreview.total_rows} Relationships` }}
                    </button>
                </template>

                <!-- IMPORT SUMMARY REPORT -->
                <div v-if="importSummary" class="summary-card">
                    <h4>Import Complete</h4>
                    <div class="summary-stats">
                        <span class="stat-ok">Imported: {{ importSummary.imported }}</span>
                        <span class="stat-upd">Updated: {{ importSummary.updated }}</span>
                        <span class="stat-skip">Skipped: {{ importSummary.skipped }}</span>
                    </div>
                    <ul v-if="importSummary.errors.length > 0" class="error-list">
                        <li v-for="(err, i) in importSummary.errors.slice(0, 25)" :key="i">{{ err }}</li>
                    </ul>
                </div>
            </div>
        </div>

        <!-- TAB 2: BACKUP & RESTORE -->
        <div v-else-if="activeSubTab === 'backup'" class="section-card">
            <div class="section-header">
                <div>
                    <h3>Full Database Backup & Restore</h3>
                    <p>Export or restore all entity schemas, relation types, nodes, and edges as a single
                        <code>.surql</code>
                        snapshot.
                    </p>
                </div>
            </div>

            <div class="form-row">
                <div class="mapping-box">
                    <h4>Export Snapshot</h4>
                    <p class="muted">Saves a complete human-readable copy of your database to disk.</p>
                    <button class="btn-primary" :disabled="backingUp" @click="handleExportBackup">
                        {{ backingUp ? 'Exporting...' : 'Export Backup (.surql)' }}
                    </button>
                    <div v-if="lastBackup" class="summary-card">
                        <span class="stat-ok">Backup Saved ({{ formatBytes(lastBackup.bytes) }})</span>
                        <code>{{ lastBackup.path }}</code>
                    </div>
                </div>

                <div class="mapping-box">
                    <h4>Restore Snapshot</h4>
                    <p class="muted">Imports a <code>.surql</code> backup. A timestamped safety snapshot is written
                        automatically first.</p>
                    <button class="btn-danger-outline" :disabled="restoring" @click="handleRestoreBackup">
                        {{ restoring ? 'Restoring...' : 'Restore from Backup' }}
                    </button>
                    <div v-if="lastRestore" class="summary-card">
                        <span class="stat-ok">Restore Complete</span>
                        <span class="muted">Safety snapshot saved at:</span>
                        <code>{{ lastRestore.safety_backup_path }}</code>
                    </div>
                </div>
            </div>
        </div>

        <!-- PLACEHOLDERS FOR MILESTONE 3 -->
        <div v-else class="section-card">
            <h3>Filtered Research Reports</h3>
            <p class="muted">Milestone 3: Multi-filter entity & graph query builder with CSV and Excel (.xlsx) export.
            </p>
        </div>
    </div>
</template>

<style scoped>
.data-workspace {
    width: 100%;
    max-width: 950px;
    height: 100%;
    overflow-y: auto;
    padding-right: 0.4rem;
    box-sizing: border-box;
    display: flex;
    flex-direction: column;
    gap: 1.25rem;
}

.sub-nav {
    display: flex;
    gap: 0.5rem;
    border-bottom: 1px solid var(--border-color);
    padding-bottom: 0.5rem;
}

.sub-nav button {
    padding: 0.5rem 1rem;
    background: transparent;
    border: none;
    border-radius: 6px;
    color: var(--text-secondary);
    cursor: pointer;
    font-size: 0.9rem;
}

.sub-nav button.active {
    background: var(--bg-panel);
    color: var(--accent-color);
    font-weight: 600;
}

.section-card {
    background: var(--bg-panel);
    border: 1px solid var(--border-color);
    border-radius: 8px;
    padding: 1.5rem;
    display: flex;
    flex-direction: column;
    gap: 1.25rem;
}

.section-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding-bottom: 1rem;
    border-bottom: 1px solid var(--border-color);
}

.section-header h3 {
    margin: 0;
    font-size: 1.1rem;
}

.section-header p,
.muted {
    margin: 0.2rem 0 0;
    font-size: 0.85rem;
    color: var(--text-secondary);
}

.import-body {
    display: flex;
    flex-direction: column;
    gap: 1.15rem;
}

.file-banner {
    display: flex;
    align-items: center;
    justify-content: space-between;
    background: var(--bg-main);
    border: 1px solid var(--border-color);
    padding: 0.65rem 0.9rem;
    border-radius: 6px;
    font-size: 0.85rem;
    gap: 0.75rem;
    flex-wrap: wrap;
}

.form-row {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 1rem;
}

.field-group {
    display: flex;
    flex-direction: column;
    gap: 0.35rem;
}

.field-group label {
    font-size: 0.85rem;
    color: var(--text-secondary);
}

select {
    width: 100%;
    background-color: var(--bg-input);
    color: var(--text-primary);
    border: 1px solid var(--border-color);
    border-radius: 6px;
    padding: 0.6rem 0.8rem;
    font-size: 0.9rem;
}

.mapping-box,
.preview-box {
    background: var(--bg-main);
    border: 1px solid var(--border-color);
    border-radius: 6px;
    padding: 1rem;
    display: flex;
    flex-direction: column;
    gap: 0.75rem;
    overflow-x: auto;
}

.mapping-box h4,
.preview-box h4 {
    margin: 0;
    font-size: 0.85rem;
    text-transform: uppercase;
    color: var(--text-secondary);
}

.map-row {
    display: grid;
    grid-template-columns: 1.2fr auto 1.5fr;
    align-items: center;
    gap: 0.75rem;
}

.schema-col-label {
    display: flex;
    align-items: center;
    gap: 0.4rem;
    font-size: 0.85rem;
}

.req-star {
    color: #e53e3e;
    font-weight: bold;
}

.preview-table {
    width: 100%;
    border-collapse: collapse;
    font-size: 0.82rem;
}

.preview-table th,
.preview-table td {
    text-align: left;
    padding: 0.5rem 0.65rem;
    border-bottom: 1px solid var(--border-color);
}

.preview-table th {
    color: var(--text-secondary);
    font-weight: 600;
}

.summary-card {
    background: var(--bg-main);
    border: 1px solid var(--accent-color);
    border-radius: 6px;
    padding: 1rem;
    display: flex;
    flex-direction: column;
    gap: 0.65rem;
}

.summary-card h4 {
    margin: 0;
    font-size: 0.95rem;
}

.summary-stats {
    display: flex;
    gap: 1rem;
    font-size: 0.85rem;
    font-weight: 600;
}

.stat-ok {
    color: #38a169;
}

.stat-upd {
    color: #3182ce;
}

.stat-skip {
    color: #dd6b20;
}

.error-list {
    margin: 0;
    padding-left: 1.2rem;
    font-size: 0.8rem;
    color: #e53e3e;
    max-height: 140px;
    overflow-y: auto;
}

code {
    background: var(--code-bg);
    color: var(--code-text);
    padding: 0.15rem 0.4rem;
    border-radius: 4px;
    font-size: 0.75rem;
}

.badge {
    background: var(--code-bg);
    color: var(--accent-color);
    padding: 0.2rem 0.5rem;
    border-radius: 4px;
    font-size: 0.78rem;
    font-weight: 600;
}

.btn-primary {
    background: var(--accent-color);
    color: #fff;
    border: none;
    padding: 0.65rem 1.2rem;
    border-radius: 6px;
    cursor: pointer;
    font-weight: 600;
    width: fit-content;
}

.btn-primary:disabled {
    opacity: 0.6;
    cursor: not-allowed;
}

.btn-danger-outline {
    background: transparent;
    color: #e53e3e;
    border: 1px solid #e53e3e;
    padding: 0.65rem 1.2rem;
    border-radius: 6px;
    cursor: pointer;
    font-weight: 600;
    width: fit-content;
}

.btn-danger-outline:hover:not(:disabled) {
    background: rgba(229, 62, 62, 0.12);
}

.btn-danger-outline:disabled {
    opacity: 0.6;
    cursor: not-allowed;
}
</style>