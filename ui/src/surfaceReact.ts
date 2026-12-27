import { createElement, useEffect, useRef, type ReactElement } from 'react'
import { iconAttributes, iconMarkup, type IconLook, type IconName } from './icon.ts'
import type { SurfaceArea } from './surface.ts'
import { selectionBar, type SurfaceBar, type SurfaceBarHandle } from './surfaceBar.ts'

export type { IconName }
export type { SurfaceBar, SurfaceBarAction } from './surfaceBar.ts'

/** `icon` of `@a-cloud/ui/surface` for a surface that draws with React. */
export function Icon({ name, ...look }: IconLook & { readonly name: IconName }): ReactElement {
  const { 'stroke-width': strokeWidth, 'stroke-linecap': strokeLinecap, 'stroke-linejoin': strokeLinejoin, ...rest } = iconAttributes(name, look)
  return createElement('svg', { ...rest, strokeWidth, strokeLinecap, strokeLinejoin, dangerouslySetInnerHTML: { __html: iconMarkup(name) } })
}

/** `selectionBar` of `@a-cloud/ui/surface` for a surface that draws with React. */
export function SelectionBar({ surface, ...bar }: SurfaceBar & { readonly surface: Pick<SurfaceArea, 'menu' | 'theme' | 'onTheme'> }): ReactElement {
  const place = useRef<HTMLDivElement>(null)
  const drawn = useRef<SurfaceBarHandle | null>(null)
  const latest = useRef(bar)
  useEffect(() => {
    latest.current = bar
    drawn.current?.update(bar)
  })
  useEffect(() => {
    if (!place.current) return
    const made = selectionBar(surface, place.current, latest.current)
    drawn.current = made
    return () => {
      drawn.current = null
      made.remove()
    }
  }, [surface])
  return createElement('div', { ref: place })
}
