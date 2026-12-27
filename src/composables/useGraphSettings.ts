import { reactive, watch } from 'vue';

export type GraphLayoutType = 'cose' | 'concentric' | 'grid';
export type GraphSpacing = 'compact' | 'balanced' | 'spread';
export type NodeLabelMode = 'full' | 'compact' | 'hover';
export type EdgeLabelMode = 'always' | 'hover' | 'hidden';

export interface GraphSettings {
    defaultLayout: GraphLayoutType;
    layoutSpacing: GraphSpacing;
    defaultNodeLabelMode: NodeLabelMode;
    defaultEdgeLabelMode: EdgeLabelMode;
    autoSavePositions: boolean;
    scaleByDegree: boolean;
}

const STORAGE_KEY = 'delil_graph_settings';

const DEFAULTS: GraphSettings = {
    defaultLayout: 'cose',
    layoutSpacing: 'balanced',
    defaultNodeLabelMode: 'compact',
    defaultEdgeLabelMode: 'hover',
    autoSavePositions: true,
    scaleByDegree: true,
};

function loadInitial(): GraphSettings {
    try {
        const raw = localStorage.getItem(STORAGE_KEY);
        if (raw) {
            return { ...DEFAULTS, ...JSON.parse(raw) };
        }
    } catch {
        // Fallback to defaults
    }
    return { ...DEFAULTS };
}

const graphSettings = reactive<GraphSettings>(loadInitial());

watch(
    graphSettings,
    (val) => {
        try {
            localStorage.setItem(STORAGE_KEY, JSON.stringify(val));
        } catch {
            // Ignore storage errors
        }
    },
    { deep: true }
);

export function useGraphSettings() {
    function resetGraphSettings() {
        Object.assign(graphSettings, DEFAULTS);
    }
    return { graphSettings, resetGraphSettings };
}