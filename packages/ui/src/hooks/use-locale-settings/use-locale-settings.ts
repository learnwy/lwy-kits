import { useMemo, useState } from 'react';
import { hostTimeZone, type LocaleSettings, resolveLocaleSettings } from '@learnwy/presentation';
import { useLocale, useSystemLanguage } from '#ui/hooks/use-i18n';
import { usePreferences } from '#ui/hooks/use-preferences';

/**
 * The person's regional settings — country, time zone, currency, units, temperature scale,
 * clock, and first day of the week — resolved from the global preferences (the web app's or
 * the Apple app's Preferences; a framed page receives them in its hint). Pages format and compute with
 * these and offer no control of their own for any of them.
 */
export function useLocaleSettings(): LocaleSettings {
  const { region, timeZone, currency, measurement, temperature, hourCycle, weekStart } =
    usePreferences();
  const locale = useLocale();
  const language = useSystemLanguage();
  // The platform zone, read once per mount at this edge.
  const [systemZone] = useState(hostTimeZone);
  // Keyed on the values, so the settings keep their identity while nothing they read changes.
  return useMemo(
    () =>
      resolveLocaleSettings(
        { region, timeZone, currency, measurement, temperature, hourCycle, weekStart },
        locale,
        { language, timeZone: systemZone },
      ),
    [
      region,
      timeZone,
      currency,
      measurement,
      temperature,
      hourCycle,
      weekStart,
      locale,
      language,
      systemZone,
    ],
  );
}
