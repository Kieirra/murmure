import clsx from 'clsx';
import React from 'react';
import { Button, buttonVariants } from './button';
import { VariantProps } from 'class-variance-authority';

export const Page = {
    Header: ({ children, className, ...props }: React.HTMLAttributes<HTMLDivElement>) => {
        return (
            <div className={clsx(className)} {...props}>
                {children}
            </div>
        );
    },
    PrimaryButton: ({
        children,
        className,
        ...props
    }: React.ComponentProps<'button'> &
        VariantProps<typeof buttonVariants> & {
            asChild?: boolean;
        }) => {
        return (
            <Button
                variant="outline"
                className={clsx(
                    'bg-gradient-to-r from-highlight-800 via-highlight-700 to-highlight-800 hover:from-highlight-500 hover:via-highlight-500 hover:to-highlight-500 text-fill-foreground hover:text-fill-foreground px-8',
                    className
                )}
                size="lg"
                {...props}
            >
                {children}
            </Button>
        );
    },
    SecondaryButton: ({
        children,
        className,
        ...props
    }: React.ComponentProps<'button'> &
        VariantProps<typeof buttonVariants> & {
            asChild?: boolean;
        }) => {
        return (
            <Button variant="secondary" className={className} {...props}>
                {children}
            </Button>
        );
    },
};
