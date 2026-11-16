// Rejected fixture: a raw <legend> inside a kit group (the no-raw-controls plugin); the kit's
// rejects: plugin no-raw-controls
// `FieldGroup` takes the legend as its `legend` prop.
import type { ReactNode } from 'react';

declare function FieldGroup(props: { children: ReactNode }): ReactNode;

export function Flags({ children }: { children: string }) {
  return (
    <FieldGroup>
      <legend className="sr-only">Flags</legend>
      {children}
    </FieldGroup>
  );
}
