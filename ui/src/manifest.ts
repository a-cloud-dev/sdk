import * as v from 'valibot'

export const PLUGIN_ICONS = ['app', 'note', 'board', 'list', 'check', 'inbox', 'calendar', 'people', 'folder', 'chart', 'tag', 'settings'] as const

const short = v.pipe(v.string(), v.minLength(1), v.maxLength(60))
const icon = v.picklist(PLUGIN_ICONS)
const told = v.union([short, v.strictObject({ en: short, de: v.optional(short) })])

const id = v.pipe(v.string(), v.regex(/^[a-z][a-z0-9-]{0,31}$/))
const path = v.pipe(v.string(), v.startsWith('/'), v.maxLength(2000))
const asset = v.pipe(v.string(), v.maxLength(200))
const extension = v.pipe(v.string(), v.regex(/^[a-z0-9]{1,16}$/))

const app = v.strictObject({
  id,
  name: short,
  icon,
  path,
  logo: v.optional(asset),
  opens: v.optional(v.pipe(v.array(extension), v.maxLength(40))),
  creates: v.optional(v.pipe(v.array(v.strictObject({ label: short, extension, template: v.optional(asset) })), v.maxLength(8))),
})

/** What `page/page.json` says. The name of the plugin stands in `listing.toml`. */
export const pageDescription = v.strictObject({
  icon,
  nav: v.pipe(v.array(v.strictObject({ label: told, icon, path })), v.maxLength(20)),
  side: v.optional(v.picklist(['strip', 'none'])),
  surfaces: v.optional(v.record(id, v.strictObject({ script: asset }))),
  apps: v.optional(v.pipe(v.array(app), v.maxLength(8))),
})

/** What the package holds: the build of the plugin puts the name in. */
export const pageManifest = v.strictObject({ name: told, ...pageDescription.entries })

export type PageManifest = v.InferOutput<typeof pageManifest>
export type PluginIcon = (typeof PLUGIN_ICONS)[number]
export type PluginNavEntry = PageManifest['nav'][number]
export type PluginApp = NonNullable<PageManifest['apps']>[number]
