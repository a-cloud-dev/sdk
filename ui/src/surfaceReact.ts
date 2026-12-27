import { createElement, type ReactElement } from 'react'
import { iconAttributes, iconMarkup, type IconLook, type IconName } from './icon.ts'

export type { IconName }

/** `icon` of `@a-cloud/ui/surface` for a surface that draws with React. */
export function Icon({ name, ...look }: IconLook & { readonly name: IconName }): ReactElement {
  const { 'stroke-width': strokeWidth, 'stroke-linecap': strokeLinecap, 'stroke-linejoin': strokeLinejoin, ...rest } = iconAttributes(name, look)
  return createElement('svg', { ...rest, strokeWidth, strokeLinecap, strokeLinejoin, dangerouslySetInnerHTML: { __html: iconMarkup(name) } })
}
