import { createContext } from 'react';
import type { ToolPage } from './types';

/**
 * Set by a host that mounts several tools around each one (the web app's Tools page): its
 * wording, whether it is the routed tool, and the router's query. A standalone tool page has
 * none and passes its title and description to `ToolFrame` directly.
 */
export const ToolPageContext = createContext<ToolPage | null>(null);
