import { useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { save } from '@tauri-apps/plugin-dialog';
import { getVersion } from '@tauri-apps/api/app';
import { toast } from 'react-toastify';
import { useTranslation } from '@/i18n';
import { CURRENT_MURMURE_FORMAT_VERSION, SUB_ITEM_KEY } from '../../import-export.constants';
import {
    CategoryKey,
    CategorySelection,
    MurmureExportData,
    ExportedCategories,
    AppSettings,
} from '../../import-export.types';
import {
    extractSystemSettings,
    extractShortcuts,
    extractVoiceMode,
    extractSmartMic,
    extractLlmConnect,
} from '../../import-export.helpers';
import { FormattingSettings } from '@/features/personalize/formatting-rules/types';
import { LLMConnectSettings } from '@/features/extensions/llm-connect/hooks/use-llm-connect';
import { logError } from '@/components/lib/log';

interface PreloadedData {
    allSettings: AppSettings | null;
}

export const useExport = () => {
    const [isExporting, setIsExporting] = useState(false);
    const { t } = useTranslation();

    const handleExport = async (
        selectedCategories: CategoryKey[],
        selection: CategorySelection | undefined,
        preloaded: PreloadedData
    ) => {
        if (selectedCategories.length === 0) {
            return;
        }

        setIsExporting(true);

        try {
            const [allSettings, appVersion] = await Promise.all([
                preloaded.allSettings == null
                    ? invoke<AppSettings>('get_all_settings')
                    : Promise.resolve(preloaded.allSettings),
                getVersion(),
            ]);

            const categories: ExportedCategories = {};

            const fetchPromises: Promise<void>[] = [];

            const getSubItems = (key: CategoryKey) => selection?.[key]?.subItems;

            if (selectedCategories.includes('settings')) {
                categories.settings = extractSystemSettings(allSettings);
            }

            if (selectedCategories.includes('shortcuts')) {
                categories.shortcuts = extractShortcuts(allSettings);
            }

            if (selectedCategories.includes('voice_mode')) {
                categories.voice_mode = extractVoiceMode(allSettings);
            }

            if (selectedCategories.includes('smartmic')) {
                categories.smartmic = extractSmartMic(allSettings);
            }

            if (selectedCategories.includes('formatting_rules')) {
                fetchPromises.push(
                    invoke<FormattingSettings>('get_formatting_settings').then((data) => {
                        const subItems = getSubItems('formatting_rules');
                        const includeBuiltIn = subItems?.['built_in'] !== false;
                        const filteredRules = data.rules.filter((rule) => {
                            if (subItems == null) {
                                return true;
                            }
                            return subItems[SUB_ITEM_KEY.rule(rule.id)] !== false;
                        });

                        categories.formatting_rules = {
                            built_in: includeBuiltIn ? data.built_in : undefined,
                            rules: filteredRules,
                        };
                    })
                );
            }

            if (selectedCategories.includes('llm_connect')) {
                fetchPromises.push(
                    invoke<LLMConnectSettings>('get_llm_connect_settings').then((data) => {
                        const subItems = getSubItems('llm_connect');
                        const full = extractLlmConnect(data);
                        const includeConnection = subItems?.['connection'] !== false;
                        const includeCommand = subItems?.['command'] !== false;
                        const filteredModes = full.modes.filter((_mode, index) => {
                            if (subItems == null) {
                                return true;
                            }
                            return subItems[SUB_ITEM_KEY.mode(index)] !== false;
                        });

                        categories.llm_connect = {
                            ...full,
                            url: includeConnection ? full.url : undefined,
                            remote_url: includeConnection ? full.remote_url : undefined,
                            remote_privacy_acknowledged: includeConnection
                                ? full.remote_privacy_acknowledged
                                : undefined,
                            remote_reasoning_effort: includeConnection ? full.remote_reasoning_effort : undefined,
                            onboarding_completed: includeConnection ? full.onboarding_completed : undefined,
                            enabled: filteredModes.length > 0 ? full.enabled : undefined,
                            modes: filteredModes,
                            command: includeCommand ? full.command : undefined,
                        };
                    })
                );
            }

            if (selectedCategories.includes('dictionary')) {
                fetchPromises.push(
                    invoke<string[]>('get_dictionary').then((words) => {
                        const subItems = getSubItems('dictionary');
                        if (subItems == null) {
                            categories.dictionary = words;
                        } else {
                            categories.dictionary = words.filter((word) => subItems[SUB_ITEM_KEY.word(word)] !== false);
                        }
                    })
                );
            }

            await Promise.all(fetchPromises);

            const configFile: MurmureExportData = {
                version: CURRENT_MURMURE_FORMAT_VERSION,
                app_version: appVersion,
                exported_at: new Date().toISOString(),
                categories,
            };

            const content = JSON.stringify(configFile, null, 2);

            const today = new Date().toISOString().slice(0, 10);
            const filePath = await save({
                title: t('Export Configuration'),
                filters: [
                    {
                        name: 'Murmure Config',
                        extensions: ['murmure'],
                    },
                ],
                defaultPath: `murmure-config-${today}.murmure`,
            });

            if (filePath == null) {
                setIsExporting(false);
                return;
            }

            await invoke('write_murmure_file', { filePath, content });

            toast.success(t('Configuration exported to {{path}}.', { path: filePath }), { autoClose: 3000 });
        } catch (error) {
            logError('Failed to export configuration', error);
            toast.error(t('Failed to export configuration.') + ': ' + String(error));
        } finally {
            setIsExporting(false);
        }
    };

    return {
        isExporting,
        handleExport,
    };
};
