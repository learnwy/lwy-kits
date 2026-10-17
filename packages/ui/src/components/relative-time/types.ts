import type { Instant } from '../../time';

export interface RelativeTimeProps {
  /** The moment to describe. */
  value: Instant;
  /** The IANA zone of the absolute time in the title; the runtime's zone when absent. */
  zone?: string;
  className?: string;
}
