import type { Outcome } from '#ui/outcome';

/** The sentences that name the page's own things, from the page's catalog (plurals included). */
export interface DataTransferWords {
  /** Under the title: what is kept and what an import replaces. */
  description: string;
  /** Under the export heading: what the JSON holds ("3 habits as JSON"). */
  exportSummary: string;
  /** The confirmation's title ("Replace your habits?"). */
  replaceTitle: string;
  /** The confirmation's message for a file of `incoming` items. */
  replaceMessage: (incoming: number) => string;
  /** The status after `count` items were imported. */
  imported: (count: number) => string;
}

export interface DataTransferDialogProps<T> {
  open: boolean;
  onClose: () => void;
  /** The exported file, as it is copied and downloaded. */
  exportText: string;
  /** The downloaded file's name (`habit-grid.json`). */
  fileName: string;
  /** Reads pasted or chosen text, or says what to fix (`readJson` over the page's check). */
  read: (text: string) => Outcome<T>;
  /** How many items a read file holds, for the confirmation and the status. */
  countOf: (value: T) => number;
  /** Replaces the page's data with a read, confirmed file. */
  onImport: (value: T) => void;
  words: DataTransferWords;
}
