import type { Outcome } from '#ui/outcome';
import { useRequestFailureMessage, useResource } from '#ui/hooks/use-resource';
import { recordsPath, recordsProblem } from './records-path';
import type { RecordRead, RecordsScope } from './types';

/**
 * Reads one record of a collection and parses it with `parse`. A record that does not exist yet
 * is `ready` with `value: null`; a stored document that does not parse is `failed` with the
 * problem `unreadable` and the parse error as `message`, so a page can leave it alone. A `null`
 * scope or key asks nothing (`none`).
 */
export function useRecord<T>(
  scope: RecordsScope | null,
  key: string | null,
  parse: (document: unknown) => Outcome<T>,
): RecordRead<T> {
  // biome-ignore lint/plugin: /api/records returns caller-parsed JSON validated immediately by parse()
  const read = useResource<unknown>(
    scope === null || key === null ? null : recordsPath(scope, key),
  );
  const describe = useRequestFailureMessage();
  const { failure, data, refetch } = read;
  const empty = { value: null, problem: null, message: null, refetch };
  if (scope === null || key === null) return { status: 'none', ...empty };
  if (failure?.code === 'not_found') return { status: 'ready', ...empty };
  if (failure) {
    const problem = recordsProblem(failure);
    return {
      status: 'failed',
      value: null,
      problem,
      message: problem === 'other' ? describe(failure) : null,
      refetch,
    };
  }
  if (data === null) return { status: 'loading', ...empty };
  const parsed = parse(data);
  return parsed.ok
    ? { status: 'ready', value: parsed.value, problem: null, message: null, refetch }
    : { status: 'failed', value: null, problem: 'unreadable', message: parsed.error, refetch };
}
