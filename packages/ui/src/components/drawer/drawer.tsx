// Drawer — right-side sliding panel. Controlled via `open`/`onClose`. Optional file tabs
// (used by the Agent Tools page to switch between a skill's files). Closes on scrim/Esc.
import { useEffect } from 'react';
import type { DrawerProps } from './types';

export function Drawer({ open, onClose, title, path, files, children }: DrawerProps) {
  useEffect(() => {
    if (!open) return;
    const onKey = (e: KeyboardEvent) => { if (e.key === 'Escape') onClose(); };
    document.addEventListener('keydown', onKey);
    return () => document.removeEventListener('keydown', onKey);
  }, [open, onClose]);

  return (
    <>
      <div
        onClick={onClose}
        className={`fixed inset-0 z-40 bg-[rgba(8,14,22,.44)] transition-opacity duration-150 ${open ? 'opacity-100' : 'pointer-events-none opacity-0'}`}
      />
      <div
        className={`fixed right-0 top-0 z-[41] flex h-screen w-[min(720px,92vw)] flex-col border-l border-border-strong bg-panel shadow-[-8px_0_30px_rgba(8,14,22,.22)] transition-transform duration-200 ${open ? 'translate-x-0' : 'translate-x-full'}`}
      >
        <header className="flex flex-shrink-0 items-center gap-2.5 border-b border-border px-[18px] py-3.5">
          {title != null && <span className="break-words font-mono text-[14px] font-semibold">{title}</span>}
          {path != null && <span className="font-mono text-[11px] text-fg-dim">{path}</span>}
          <button onClick={onClose} title="Close (Esc)" className="ml-auto rounded-md px-1.5 text-[20px] leading-none text-fg-muted hover:bg-panel-2 hover:text-fg">✕</button>
        </header>
        {files && files.length > 1 && (
          <div className="flex flex-wrap gap-1.5 px-[18px] pt-2.5">
            {files.map((f) => (
              <span
                key={f.label}
                onClick={f.onSelect}
                className={`cursor-pointer rounded-full border px-2 py-0.5 font-mono text-[11.5px] ${f.active ? 'border-accent bg-accent-soft text-accent' : 'border-border bg-panel-2 text-fg-muted'}`}
              >
                {f.label}
              </span>
            ))}
          </div>
        )}
        <div className="m-[18px] mt-3 flex-1 overflow-auto">{children}</div>
      </div>
    </>
  );
}
