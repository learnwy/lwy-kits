// Framework-free JSON transport helpers live in `@learnwy/host/client`; `@learnwy/ui` re-exports
// them with the `ApiRequest` alias so React callers and standalone callers share one error path.
import {
  asDaemonRequestError,
  type ClientCheck,
  endpointPath,
  type Query,
  type QueryValue,
  requestJson,
  requestJsonDetailed,
  sendJson,
  withQuery,
} from '@learnwy/host';
import type { ApiOptions } from '#ui/hooks/use-api';

/** A session request function, as `useApi` returns it. */
export type ApiRequest = (path: string, options?: ApiOptions) => Promise<Response>;

export {
  asDaemonRequestError,
  type ClientCheck,
  endpointPath,
  type Query,
  type QueryValue,
  requestJson,
  requestJsonDetailed,
  sendJson,
  withQuery,
};
