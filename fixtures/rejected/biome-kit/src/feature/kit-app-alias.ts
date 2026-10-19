// A kit package importing through the app alias: a consumer would resolve it to its own src.
// rejects: plugin no-app-alias
import { clock } from '@/hooks/use-clock';

export const value = clock;
