import { RenderKeys } from '@/components/render-keys.tsx';
import { Typography } from '@/components/typography.tsx';
import { useTranslation } from '@/i18n';
import {
    RecordMode,
    useRecordModeState,
} from '@/features/settings/system/record-mode-settings/hooks/use-record-mode-state.ts';
import { useShortcut, SHORTCUT_CONFIGS } from '@/features/settings/shortcuts/hooks/use-shortcut.ts';
import { useIsWayland } from '@/components/hooks/use-linux-session-type';

interface RecordLabelTexts {
    prefix: string;
    suffix: string;
}

export const RecordLabel = () => {
    const isWayland = useIsWayland();

    const { recordMode } = useRecordModeState();
    const { shortcut: recordShortcut } = useShortcut(SHORTCUT_CONFIGS.record);
    const { t } = useTranslation();

    if (isWayland) {
        return null;
    }

    const recordLabels: Record<RecordMode, RecordLabelTexts> = {
        push_to_talk: { prefix: t('Hold'), suffix: t(' to record') },
        toggle_to_talk: { prefix: t('Toggle'), suffix: t(' to start/stop recording') },
        hold_or_toggle: { prefix: t('Hold or press'), suffix: t(' to record') },
    };
    const { prefix, suffix } = recordLabels[recordMode];

    return (
        <Typography.Paragraph className="text-xs absolute bottom-2 left-2">
            {prefix} <RenderKeys keyString={recordShortcut} />
            {suffix}
        </Typography.Paragraph>
    );
};
