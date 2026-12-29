import type { Errors } from './protocol.ts'

type Reason = 'offline' | 'signedOut' | 'forbidden' | 'gone' | 'fault'

const WORDS: Record<'en' | 'de', Record<Reason, string>> = {
  en: {
    offline: 'No connection to the server. Check your network and try again.',
    signedOut: 'You are signed out. Sign in on a new tab and try again. What you wrote here stays.',
    forbidden: 'You do not have permission to do that.',
    gone: 'This item no longer exists',
    fault: 'Something went wrong. Please try again.',
  },
  de: {
    offline: 'Keine Verbindung zum Server. Prüfe dein Netzwerk und versuche es erneut.',
    signedOut: 'Du bist abgemeldet. Melde dich in einem neuen Tab an und versuche es noch einmal. Was du hier geschrieben hast, bleibt stehen.',
    forbidden: 'Dazu hast du keine Berechtigung.',
    gone: 'Dieses Element gibt es nicht mehr',
    fault: 'Etwas ist schiefgelaufen. Bitte versuche es noch einmal.',
  },
}

const REASONS: Partial<Record<string, Reason>> = { 'failed 0': 'offline', 'failed 401': 'signedOut', 'failed 403': 'forbidden', 'failed 404': 'gone' }

export const STAYED = 'stayed'

const CODE = /^(invalid|failed \d+)$/

/** Words for the first of `errors`: those of a.cloud for a bare code, else what the app answered, looked up in its messages. None for a person who chose to stay. */
export function reasonOf(errors: Errors, locale: string, t: (key: string) => string): string | undefined {
  const [failure] = Object.entries(errors)
  if (failure === undefined) return undefined
  const [name, said] = failure
  if (name === 'visit' && said === STAYED) return undefined
  if ((name === 'visit' || name === 'call') && CODE.test(said)) return WORDS[locale.startsWith('de') ? 'de' : 'en'][REASONS[said] ?? 'fault']
  return t(said)
}
