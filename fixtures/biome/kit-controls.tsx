// Fixture for `make check`: the no-raw-controls plugin accepts this view. Its controls are kit
// components (capitalized JSX names), the input types the kit does not wrap stay native, and a
// local function named `confirm` is not the global dialog.
import type { ReactNode } from 'react';

declare function Button(props: { onClick: () => void; children: ReactNode }): ReactNode;
declare function TextInput(props: { value: string; onChange: (value: string) => void }): ReactNode;
declare function FieldGroup(props: { legend: string; children: ReactNode }): ReactNode;
declare const form: { input: (props: { name: string }) => ReactNode };

export function Settings({ confirm }: { confirm: (question: string) => Promise<boolean> }) {
  return (
    <div>
      <Button onClick={() => confirm('Reset?')}>Reset</Button>
      <FieldGroup legend="Name">
        <TextInput value="" onChange={(next) => void confirm(next)} />
      </FieldGroup>
      <form.input name="kit" />
      <input type="checkbox" aria-label="Enabled" />
      <input type={'file'} aria-label="Attachment" />
    </div>
  );
}
