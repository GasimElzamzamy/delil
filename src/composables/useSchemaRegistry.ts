import { ref, watch } from 'vue';

export interface FieldDefinition {
    key: string;
    label: string;
    type: 'text' | 'select' | 'number';
    required: boolean;
    options?: string[];
}

export interface EntityCategorySchema {
    id: string;
    label: string;
    fields: FieldDefinition[];
}

export interface RelationshipRule {
    id: string;
    label: string;
    allowedSources: string[]; // e.g. ['Person'] or ['Company', 'University']
    allowedTargets: string[]; // e.g. ['Company', 'Government']
    description: string;
}

// Default Out-of-the-Box Schemas
const DEFAULT_CATEGORIES: EntityCategorySchema[] = [
    {
        id: 'Company',
        label: 'Private Company',
        fields: [
            { key: 'sector', label: 'Industry Sector', type: 'text', required: true },
            { key: 'scale', label: 'Company Scale', type: 'select', required: true, options: ['Startup', 'SME', 'Enterprise', 'Multinational'] },
            { key: 'registration_no', label: 'Tax / Commercial Reg No', type: 'text', required: false },
        ],
    },
    {
        id: 'Government',
        label: 'Government Agency',
        fields: [
            { key: 'jurisdiction', label: 'Jurisdiction Level', type: 'select', required: true, options: ['National', 'Regional', 'Municipal'] },
            { key: 'department', label: 'Ministry / Directorate', type: 'text', required: true },
        ],
    },
    {
        id: 'University',
        label: 'University / Academic',
        fields: [
            { key: 'faculty', label: 'Faculty / Institute', type: 'text', required: true },
            { key: 'research_focus', label: 'Primary Research Domain', type: 'text', required: false },
        ],
    },
    {
        id: 'NGO',
        label: 'NGO / Foundation',
        fields: [
            { key: 'mission', label: 'Primary Focus', type: 'text', required: true },
            { key: 'funding_model', label: 'Funding Source', type: 'select', required: false, options: ['Grant-based', 'Donations', 'Public Funded'] },
        ],
    },
];

const DEFAULT_RELATIONSHIP_RULES: RelationshipRule[] = [
    {
        id: 'WORKS_AT',
        label: 'WORKS_AT (Person ➔ Organization)',
        allowedSources: ['Person'],
        allowedTargets: ['Company', 'Government', 'University', 'NGO'],
        description: 'Employment or official affiliation link',
    },
    {
        id: 'SUPPLIES_TO',
        label: 'SUPPLIES_TO (Company ➔ Org)',
        allowedSources: ['Company'],
        allowedTargets: ['Company', 'Government', 'University', 'NGO'],
        description: 'Commercial supply chain or vendor link',
    },
    {
        id: 'REGULATES',
        label: 'REGULATES (Gov ➔ Org)',
        allowedSources: ['Government'],
        allowedTargets: ['Company', 'NGO', 'University'],
        description: 'Legal or regulatory jurisdiction oversight',
    },
    {
        id: 'PARTNERS_WITH',
        label: 'PARTNERS_WITH (Org ➔ Org)',
        allowedSources: ['Company', 'University', 'NGO', 'Government'],
        allowedTargets: ['Company', 'University', 'NGO', 'Government'],
        description: 'Joint project or strategic alliance',
    },
    {
        id: 'INTRODUCED_BY',
        label: 'INTRODUCED_BY (Person ➔ Person)',
        allowedSources: ['Person'],
        allowedTargets: ['Person'],
        description: 'Personal or professional referral connection',
    },
];

const categories = ref<EntityCategorySchema[]>(
    JSON.parse(localStorage.getItem('delil-category-schema') || 'null') || DEFAULT_CATEGORIES
);

const relationshipRules = ref<RelationshipRule[]>(
    JSON.parse(localStorage.getItem('delil-edge-rules') || 'null') || DEFAULT_RELATIONSHIP_RULES
);

// Persist adjustments automatically
watch(categories, (val) => localStorage.setItem('delil-category-schema', JSON.stringify(val)), { deep: true });
watch(relationshipRules, (val) => localStorage.setItem('delil-edge-rules', JSON.stringify(val)), { deep: true });

export function useSchemaRegistry() {
    function validateLink(fromNodeType: string, toNodeType: string, relationTypeId: string): { valid: boolean; reason?: string } {
        const rule = relationshipRules.value.find((r) => r.id === relationTypeId);
        if (!rule) return { valid: false, reason: 'Unknown relationship edge type' };

        const sourceValid = rule.allowedSources.includes(fromNodeType);
        const targetValid = rule.allowedTargets.includes(toNodeType);

        if (!sourceValid) {
            return { valid: false, reason: `Invalid Source: ${relationTypeId} requires source to be [${rule.allowedSources.join(', ')}], got "${fromNodeType}"` };
        }
        if (!targetValid) {
            return { valid: false, reason: `Invalid Target: ${relationTypeId} requires target to be [${rule.allowedTargets.join(', ')}], got "${toNodeType}"` };
        }

        return { valid: true };
    }

    function addCategorySchema(schema: EntityCategorySchema) {
        categories.value.push(schema);
    }

    function addRelationshipRule(rule: RelationshipRule) {
        relationshipRules.value.push(rule);
    }

    return {
        categories,
        relationshipRules,
        validateLink,
        addCategorySchema,
        addRelationshipRule,
    };
}