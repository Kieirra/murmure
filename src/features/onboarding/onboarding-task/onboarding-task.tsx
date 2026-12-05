import type { ReactNode } from 'react';
import { Link } from '@tanstack/react-router';
import { CheckCircle2, Circle } from 'lucide-react';
import clsx from 'clsx';
import { Typography } from '@/components/typography';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/tooltip';

interface OnboardingTaskProps {
    done: boolean;
    label: string;
    description: string;
    dataTestId: string;
    to?: string;
    children?: ReactNode;
}

export const OnboardingTask = ({ done, label, description, dataTestId, to, children }: OnboardingTaskProps) => {
    const isLink = to !== undefined;
    const content = (
        <>
            {done ? (
                <CheckCircle2 className="size-3.5 shrink-0 text-success" />
            ) : (
                <Circle className="size-3.5 shrink-0 text-muted-foreground" />
            )}
            <span
                className={clsx(
                    'truncate',
                    done && 'text-muted-foreground',
                    !done && !isLink && 'text-foreground',
                    !done && isLink && 'text-highlight-400 underline underline-offset-2 group-hover:text-highlight-300'
                )}
            >
                {label}
            </span>
            {children}
        </>
    );

    return (
        <li data-testid={dataTestId} data-done={done}>
            <Tooltip>
                <TooltipTrigger asChild>
                    {isLink ? (
                        <Link
                            to={to}
                            className={clsx(
                                'flex min-w-0 items-center gap-2 rounded-sm h-7',
                                'outline-none focus-visible:ring-2 focus-visible:ring-ring/50',
                                'group'
                            )}
                        >
                            {content}
                        </Link>
                    ) : (
                        <button
                            type="button"
                            className={clsx(
                                'flex w-full min-w-0 items-center gap-2 rounded-sm h-7 cursor-default text-left',
                                'outline-none focus-visible:ring-2 focus-visible:ring-ring/50'
                            )}
                        >
                            {content}
                        </button>
                    )}
                </TooltipTrigger>
                <TooltipContent side="right" sideOffset={8}>
                    <Typography.Paragraph className="text-strong text-xs max-w-56">{description}</Typography.Paragraph>
                </TooltipContent>
            </Tooltip>
        </li>
    );
};
