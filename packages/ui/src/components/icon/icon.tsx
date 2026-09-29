// Lucide stays behind this component. Callers use the semantic Icons map from this module.
import {
  LayoutDashboard, BookOpen, Boxes, Blocks, Activity, Clock, GitBranch, Download,
  UtensilsCrossed, Star, ChevronRight, ChevronDown, X, ExternalLink, Search, Wrench,
  Palette, Braces, CalendarClock, Binary, Link, KeyRound, Hash, Fingerprint, Calculator, CaseSensitive, Copy, Check,
  TriangleAlert, Settings, Languages, Menu, Terminal, FileText, MessageSquare, Grid2X2, Sun, Moon,
  Map,
} from 'lucide-react';
import type { IconMap, IconProps } from './types';

const ICONS: IconMap = {
  overview: LayoutDashboard,
  entities: BookOpen,
  models: Boxes,
  tools: Blocks,
  utilities: Wrench,
  events: Activity,
  cron: Clock,
  req: GitBranch,
  install: Download,
  canteen: UtensilsCrossed,
  star: Star,
  'chevron-right': ChevronRight,
  'chevron-down': ChevronDown,
  close: X,
  external: ExternalLink,
  search: Search,
  color: Palette, json: Braces, date: CalendarClock, base64: Binary, url: Link, jwt: KeyRound, hash: Hash,
  uuid: Fingerprint, number: Calculator, text: CaseSensitive, copy: Copy, check: Check, warning: TriangleAlert,
  settings: Settings, language: Languages, menu: Menu, command: Terminal, reports: FileText,
  messages: MessageSquare, feature: Grid2X2, sun: Sun, moon: Moon,
  atlas: Map,
};

export function Icon({ name, size = 16, className, strokeWidth = 2 }: IconProps) {
  const Cmp = ICONS[name] ?? Grid2X2;
  return <Cmp size={size} className={className} strokeWidth={strokeWidth} aria-hidden />;
}
