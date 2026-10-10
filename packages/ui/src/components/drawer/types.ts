import type { ReactNode } from 'react';

export interface DrawerFile {
  label: string;
  active?: boolean;
  onSelect?: () => void;
}

export interface DrawerProps {
  open: boolean;
  onClose: () => void;
  title?: ReactNode;
  path?: string;
  files?: DrawerFile[];
  children: ReactNode;
}
