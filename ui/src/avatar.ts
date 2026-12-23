const SIGNALS = ['indigo', 'blue', 'teal', 'green', 'violet', 'pink', 'orange', 'red'] as const
const UNSHADED: ReadonlySet<string> = new Set(['indigo', 'violet'])

export type AvatarLook = { initials: string; signal: (typeof SIGNALS)[number]; background: string; color: string; radius: string }

function initialsOf(name: string): string {
  const parts = name.trim().split(/\s+/).filter(Boolean)
  const first = parts[0]?.[0] ?? '?'
  const last = parts.length > 1 ? (parts[parts.length - 1]?.[0] ?? '') : ''
  return `${first}${last}`.toUpperCase()
}

/** Initials and colours of a person, or with `square` of a thing, as the pages of a.cloud draw them. Use as CSS values. */
export function avatarLook(name: string, square = false): AvatarLook {
  let hash = 0
  for (const char of name) hash = (hash * 31 + (char.codePointAt(0) ?? 0)) >>> 0
  const signal = SIGNALS[hash % SIGNALS.length] ?? 'indigo'
  const plain = `var(--signal-${signal})`
  const light = UNSHADED.has(signal) ? plain : `color-mix(in srgb, ${plain}, black 22%)`
  return {
    initials: square ? initialsOf(name).slice(0, 1) : initialsOf(name),
    signal,
    background: `light-dark(${light}, ${plain})`,
    color: 'light-dark(#fff, var(--background))',
    radius: square ? '6px' : '50%',
  }
}
