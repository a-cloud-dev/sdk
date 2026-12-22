import * as v from 'valibot'

export const PLUGIN_ICONS = ['app', 'note', 'board', 'list', 'check', 'inbox', 'calendar', 'people', 'folder', 'chart', 'tag', 'settings'] as const

const short = v.pipe(v.string(), v.minLength(1), v.maxLength(60))
const icon = v.picklist(PLUGIN_ICONS)

export const pageManifest = v.strictObject({
  name: short,
  icon,
  nav: v.pipe(v.array(v.strictObject({ label: short, icon, path: v.pipe(v.string(), v.startsWith('/'), v.maxLength(2000)) })), v.maxLength(20)),
})

export type PageManifest = v.InferOutput<typeof pageManifest>
export type PluginIcon = (typeof PLUGIN_ICONS)[number]
export type PluginNavEntry = PageManifest['nav'][number]
