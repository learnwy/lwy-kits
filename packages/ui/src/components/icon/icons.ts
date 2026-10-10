/** Semantic icon vocabulary. Route identifiers never double as unchecked icon names. */
export const Icons = {
  Overview: 'overview',
  Entities: 'entities',
  Models: 'models',
  Tools: 'tools',
  Utilities: 'utilities',
  Events: 'events',
  Cron: 'cron',
  Req: 'req',
  Install: 'install',
  Canteen: 'canteen',
  Star: 'star',
  ChevronRight: 'chevron-right',
  ChevronDown: 'chevron-down',
  Close: 'close',
  External: 'external',
  Search: 'search',
  Color: 'color',
  Json: 'json',
  Date: 'date',
  Base64: 'base64',
  Url: 'url',
  Jwt: 'jwt',
  Hash: 'hash',
  Uuid: 'uuid',
  Number: 'number',
  Text: 'text',
  Copy: 'copy',
  Check: 'check',
  Warning: 'warning',
  Settings: 'settings',
  Language: 'language',
  Menu: 'menu',
  Command: 'command',
  Reports: 'reports',
  Messages: 'messages',
  Feature: 'feature',
  Sun: 'sun',
  Moon: 'moon',
  Atlas: 'atlas',
} as const;

export type IconName = (typeof Icons)[keyof typeof Icons];
const knownIcons = new Set<string>(Object.values(Icons));

/** External metadata is validated at the boundary; unknown icons have one visible fallback. */
export function resolveIcon(value: unknown): IconName {
  return typeof value === 'string' && knownIcons.has(value) ? (value as IconName) : Icons.Feature;
}
