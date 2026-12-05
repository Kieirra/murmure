import clsx from 'clsx';
import { AlertTriangle } from 'lucide-react';
import { useTranslation } from '@/i18n';
import { DictionaryZone, getDictionaryZone, OPTIMAL_MAX_WORDS } from './dictionary-counter.helpers';

interface DictionaryCounterProps {
    wordCount: number;
}

export const DictionaryCounter = ({ wordCount }: DictionaryCounterProps) => {
    const { t } = useTranslation();

    const zone = getDictionaryZone(wordCount);
    const label = t('{{wordCount}} / {{max}} recommended words', { wordCount, max: OPTIMAL_MAX_WORDS });

    return (
        <>
            <p
                className={clsx(
                    'text-xs',
                    zone === DictionaryZone.Optimal && 'text-success',
                    zone === DictionaryZone.Reduced && 'text-warning',
                    zone === DictionaryZone.Diluted && 'text-destructive'
                )}
                data-testid="dictionary-word-counter"
            >
                {label}
            </p>
            {zone === DictionaryZone.Reduced && (
                <div className="flex items-start gap-1.5 text-xs text-warning" data-testid="dictionary-counter-warning">
                    <AlertTriangle className="w-3 h-3 shrink-0 mt-0.5" />
                    <span>
                        {t(
                            'Boost strength decreases as the list grows. For best results, keep only the words you really need.'
                        )}
                    </span>
                </div>
            )}
            {zone === DictionaryZone.Diluted && (
                <div className="flex items-start gap-1.5 text-xs text-warning" data-testid="dictionary-counter-warning">
                    <AlertTriangle className="w-3 h-3 shrink-0 mt-0.5" />
                    <span>
                        {t(
                            'Above 100 words, each word gets a much weaker boost. Trim the list to the terms that matter.'
                        )}
                    </span>
                </div>
            )}
        </>
    );
};
