import { GLYPHS } from './glyphs.ts'
import type { IconName } from './marks.ts'

export type { IconName }
export type IconLook = { readonly size?: number; readonly filled?: boolean }

const DRAWN: ReadonlySet<IconName> = new Set(['document', 'spreadsheet', 'presentation', 'pdf'])

export const iconMarkup = (name: IconName): string => GLYPHS[name]

export function iconAttributes(name: IconName, { size = 16, filled = false }: IconLook = {}) {
  const box = DRAWN.has(name) ? 64 : 24
  return { width: size, height: size, viewBox: `0 0 ${box} ${box}`, fill: filled ? 'currentColor' : 'none', stroke: DRAWN.has(name) ? 'none' : 'currentColor', 'stroke-width': 1.75, 'stroke-linecap': 'round', 'stroke-linejoin': 'round', 'aria-hidden': true, focusable: false } as const
}

/** The icon a page shows under the same name, in the colour of the text around it. A button that holds only an icon needs an `aria-label`. */
export function icon(name: IconName, look?: IconLook): SVGSVGElement {
  const drawn = document.createElementNS('http://www.w3.org/2000/svg', 'svg')
  for (const [key, value] of Object.entries(iconAttributes(name, look))) drawn.setAttribute(key, String(value))
  drawn.innerHTML = iconMarkup(name)
  return drawn
}
