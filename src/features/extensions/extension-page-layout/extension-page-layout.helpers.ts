import { PALETTES, type ColorScheme } from '@/components/lib/color-scheme';

export const buildExtensionHaloGradient = (colorScheme: ColorScheme, isActive: boolean) => {
    const intensity = isActive ? 'var(--halo-active-intensity)' : 'var(--halo-inactive-intensity)';
    return `radial-gradient(ellipse 50% 100% at 50% 0%, color-mix(in srgb, var(--mode-${colorScheme}-halo) ${intensity}, transparent), transparent)`;
};

export const buildExtensionAccentLine = (colorScheme: ColorScheme) => {
    const { center, accent, edge } = PALETTES[colorScheme];
    return `linear-gradient(to right, transparent, ${center}, ${accent}, ${edge}, transparent)`;
};
