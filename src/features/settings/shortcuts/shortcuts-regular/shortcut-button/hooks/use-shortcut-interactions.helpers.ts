const MODIFIERS = ['ctrl', 'alt', 'shift'];
const MODIFIER_ORDER = ['win', ...MODIFIERS.flatMap((key) => [key, `l${key}`, `r${key}`])];

export const sortBindingKeys = (keys: string[]): string[] =>
    [...keys].sort((a, b) => {
        const aIdx = MODIFIER_ORDER.indexOf(a);
        const bIdx = MODIFIER_ORDER.indexOf(b);
        if (aIdx !== -1 && bIdx !== -1) return aIdx - bIdx;
        if (aIdx !== -1) return -1;
        if (bIdx !== -1) return 1;
        return a.localeCompare(b);
    });

// CLI imports may still use the Rust parser's aliases.
const MODIFIER_ALIASES = new Map([
    ['control', 'ctrl'],
    ['menu', 'alt'],
    ['meta', 'win'],
    ['super', 'win'],
    ['command', 'win'],
    ['cmd', 'win'],
]);

export const normalizeBinding = (binding: string): string => {
    if (binding.length === 0) return '';
    const keys = binding
        .split('+')
        .map((key) => key.trim().toLowerCase())
        .map((key) => MODIFIER_ALIASES.get(key) ?? key)
        .filter((key) => key.length > 0);
    return sortBindingKeys(keys).join('+');
};

export interface ExistingShortcut {
    name: string;
    value: string;
}

const acceptsSide = (generic: string, side: string): boolean =>
    MODIFIERS.includes(generic) && (side === `l${generic}` || side === `r${generic}`);

const hasMatchingKey = (key: string, candidates: readonly string[]): boolean =>
    candidates.some((candidate) => key === candidate || acceptsSide(key, candidate) || acceptsSide(candidate, key));

export const findConflict = (binding: string, existingShortcuts: ExistingShortcut[]): string | null => {
    const normalized = normalizeBinding(binding);
    if (normalized.length === 0) return null;
    const keys = normalized.split('+');
    const match = existingShortcuts.find((entry) => {
        const other = normalizeBinding(entry.value).split('+');
        // A legacy modifier covers either side. Check both ways so extra keys still matter.
        return keys.every((key) => hasMatchingKey(key, other)) && other.every((key) => hasMatchingKey(key, keys));
    });
    return match ? match.name : null;
};
