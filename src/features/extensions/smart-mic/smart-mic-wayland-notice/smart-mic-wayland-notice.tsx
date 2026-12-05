import { AlertTriangle } from 'lucide-react';
import { useTranslation } from '@/i18n';

export const SmartMicWaylandNotice = () => {
    const { t } = useTranslation();

    return (
        <div
            data-testid="smart-mic-wayland-notice"
            className="rounded-md border border-warning/30 bg-warning/10 px-4 py-3 flex items-start gap-3"
        >
            <AlertTriangle className="w-4 h-4 shrink-0 text-warning mt-0.5" />
            <div className="space-y-1">
                <p className="text-sm text-warning">{t('Smart Mic is not available on Wayland.')}</p>
                <p className="text-sm text-muted-foreground">{t('Switch to an X11 session to use it.')}</p>
            </div>
        </div>
    );
};
