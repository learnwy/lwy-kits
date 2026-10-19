// Button — the kit's one native button: variants and sizes read the semantic tokens, `loading`
// keeps the label (so the accessible name never changes) and marks the button busy.
import { forwardRef } from 'react';
import { Icon } from '#ui/components/icon';
import type { ButtonProps, ButtonSize, ButtonVariant } from './types';

const VARIANT: Record<ButtonVariant, string> = {
  primary: 'border-accent bg-accent text-accent-fg hover:opacity-90',
  secondary: 'border-border bg-panel text-fg hover:bg-panel-2',
  ghost: 'border-transparent bg-transparent text-fg-muted hover:bg-panel-2 hover:text-fg',
  danger: 'border-crit bg-[var(--crit-soft)] text-crit hover:bg-panel-2',
};

const SIZE: Record<ButtonSize, { text: string; icon: string; glyph: number }> = {
  sm: { text: 'gap-1.5 px-2.5 py-1 text-fs-3', icon: 'p-1', glyph: 14 },
  md: { text: 'gap-2 px-3 py-1.5 text-fs-4', icon: 'p-1.5', glyph: 16 },
};

function Spinner({ size }: { size: number }) {
  return (
    <span
      aria-hidden="true"
      className="inline-block shrink-0 animate-spin rounded-full border-2 border-current border-t-transparent"
      style={{ width: size, height: size }}
    />
  );
}

export const Button = forwardRef<HTMLButtonElement, ButtonProps>(function Button(props, ref) {
  const {
    variant = 'secondary',
    size = 'md',
    type = 'button',
    icon,
    loading = false,
    disabled,
    className,
    children,
    ...rest
  } = props;
  // `label` exists only on the icon-only form; it is the name and the tooltip there.
  const { label, ...native } = rest as typeof rest & { label?: string };
  const iconOnly = children === undefined;
  const scale = SIZE[size];
  return (
    <button
      {...native}
      ref={ref}
      type={type}
      disabled={disabled || loading}
      aria-busy={loading || undefined}
      aria-label={iconOnly ? label : native['aria-label']}
      title={iconOnly ? (native.title ?? label) : native.title}
      className={`inline-flex shrink-0 cursor-pointer items-center justify-center rounded-[var(--radius-sm)] border font-medium transition-colors disabled:cursor-not-allowed disabled:opacity-50 ${VARIANT[variant]} ${iconOnly ? scale.icon : scale.text} ${className ?? ''}`}
    >
      {loading ? <Spinner size={scale.glyph} /> : icon && <Icon name={icon} size={scale.glyph} />}
      {children}
    </button>
  );
});
