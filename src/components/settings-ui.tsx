import { Separator } from '@radix-ui/react-separator';
import clsx from 'clsx';
import type { LucideIcon } from 'lucide-react';
import React from 'react';

interface SectionProps extends React.HTMLAttributes<HTMLDivElement> {
    title: string;
    icon?: LucideIcon;
    iconColor?: string;
    titleTestId?: string;
    aside?: React.ReactNode;
}

export const SettingsUI = {
    Container: ({ children, className, ...props }: React.HTMLAttributes<HTMLDivElement>) => {
        return (
            <div className={clsx('border border-surface-border bg-surface rounded-md w-full', className)} {...props}>
                {children}
            </div>
        );
    },

    Section: ({ title, icon: Icon, iconColor, titleTestId, aside, children, className, ...props }: SectionProps) => {
        return (
            <div className={clsx('border border-surface-border bg-surface rounded-md w-full', className)} {...props}>
                <div className="flex items-center gap-2 px-4 py-4 border-b border-surface-border bg-surface-header rounded-t-[5px]">
                    {Icon && (
                        <Icon
                            className={clsx('w-5 h-5', iconColor == null && 'text-highlight-400')}
                            style={{ color: iconColor }}
                        />
                    )}
                    <span data-testid={titleTestId} className="font-medium text-base text-highlight-400">
                        {title}
                    </span>
                    {aside != null && <div className="ml-auto">{aside}</div>}
                </div>
                <div>{children}</div>
            </div>
        );
    },

    Item: ({ children, className, ...props }: React.HTMLAttributes<HTMLDivElement>) => {
        return (
            <div className={clsx('p-4 justify-between items-center flex flex-row gap-8', className)} {...props}>
                {children}
            </div>
        );
    },

    Description: ({ children, className, ...props }: React.HTMLAttributes<HTMLDivElement>) => {
        return (
            <div className={clsx('w-96 space-y-2', className)} {...props}>
                {children}
            </div>
        );
    },

    Separator: ({ className, ...props }: React.HTMLAttributes<HTMLDivElement>) => {
        return <Separator className={clsx('border-t border-surface-border', className)} {...props} />;
    },
};
