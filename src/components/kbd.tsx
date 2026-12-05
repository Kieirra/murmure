import { cn } from '@/components/lib/utils';

function Kbd({ className, ...props }: React.ComponentProps<'kbd'>) {
    return (
        <kbd
            data-slot="kbd"
            className={cn(
                'bg-muted text-muted-foreground pointer-events-none inline-flex h-5 w-fit min-w-5 select-none items-center justify-center gap-1 rounded-sm p-2 font-sans text-xs font-medium',
                'capitalize bg-highlight-500/15 text-highlight-300',
                "[&_svg:not([class*='size-'])]:size-3",
                className
            )}
            {...props}
        />
    );
}

function KbdGroup({ className, ...props }: React.ComponentProps<'div'>) {
    return <kbd data-slot="kbd-group" className={cn('inline-flex items-center gap-1', className)} {...props} />;
}

export { Kbd, KbdGroup };
