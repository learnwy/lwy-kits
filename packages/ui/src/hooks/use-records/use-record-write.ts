import type { Outcome } from '#ui/outcome';
import { type Mutation, useMutation } from '#ui/hooks/use-mutation';
import { updateRecord, writeRecord } from './record-io';
import { recordsPath } from './records-path';
import type { RecordUpdate, RecordWrite, RecordsScope } from './types';

/** The collection's listing and the written record: what a write makes out of date. */
const touched = (scope: RecordsScope, key: string) => [recordsPath(scope), recordsPath(scope, key)];

/**
 * Stores (`document`) or deletes (`null`) one record of `scope` with {@link writeRecord}'s
 * reconcile rule. After a success the collection's listing and that record read again.
 */
export function useRecordWrite(scope: RecordsScope): Mutation<RecordWrite, void> {
  return useMutation<RecordWrite, void>(
    ({ key, document }, { api, signal }) =>
      writeRecord(api, recordsPath(scope, key), document, signal),
    { invalidates: (_done, { key }) => touched(scope, key) },
  );
}

/** One change of {@link useRecordUpdate}: the record's key and how its next document is built. */
export interface RecordChange<T, R> {
  key: string;
  change: (current: T | null) => RecordUpdate<R>;
}

/**
 * Read-modify-write of one record of `scope` with {@link updateRecord}: the stored document is
 * read fresh and parsed with `parse` (one that does not parse is never overwritten), `change`
 * builds the next one, and it is stored with the reconcile rule. After a success the
 * collection's listing and that record read again.
 */
export function useRecordUpdate<T, R>(
  scope: RecordsScope,
  parse: (document: unknown) => Outcome<T>,
): Mutation<RecordChange<T, R>, R> {
  return useMutation<RecordChange<T, R>, R>(
    ({ key, change }, { api, signal }) =>
      updateRecord(api, recordsPath(scope, key), parse, change, signal),
    { invalidates: (_result, { key }) => touched(scope, key) },
  );
}
