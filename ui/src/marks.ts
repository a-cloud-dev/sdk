import * as v from 'valibot'
import { link, several, shown } from './limits.ts'
import { PLUGIN_ICONS } from './manifest.ts'

export const SIGNALS = ['gray', 'amber', 'indigo', 'green', 'blue', 'red', 'violet', 'orange', 'teal', 'pink'] as const

export const ICONS = [
  ...PLUGIN_ICONS,
  'bolt',
  'bookmark',
  'task',
  'bug',
  'subtask',
  'flag',
  'rocket',
  'checklist',
  'user',
  'star',
  'paperclip',
  'lock',
  'clock',
  'plus',
  'close',
  'more',
  'trash',
  'copy',
  'eye',
  'open',
  'search',
  'bell',
  'filter',
  'upload',
  'download',
  'package',
  'priority-highest',
  'priority-high',
  'priority-medium',
  'priority-low',
  'priority-lowest',
  'edit',
  'link',
  'file',
  'comment',
  'phone',
  'bold',
  'italic',
  'underline',
  'strikethrough',
  'subscript',
  'superscript',
  'align-left',
  'align-center',
  'align-right',
  'align-justify',
  'align-top',
  'align-middle',
  'align-bottom',
  'list-bulleted',
  'list-numbered',
  'list-levels',
  'indent',
  'outdent',
  'sort',
  'pilcrow',
  'format-painter',
  'paste',
  'cut',
  'highlighter',
  'font-colour',
  'fill',
  'border',
  'line-spacing',
  'replace',
  'find',
  'select',
  'case',
  'clear-format',
  'text-larger',
  'text-smaller',
  'effects',
  'styles',
  'table',
  'picture',
  'shapes',
  'chart-column',
  'chart-line',
  'chart-pie',
  'page',
  'page-break',
  'columns',
  'margins',
  'orientation',
  'header-footer',
  'symbol',
  'text-box',
  'media',
  'zoom-in',
  'zoom-out',
  'ruler',
  'gridlines',
  'navigation',
  'read',
  'print',
  'spelling',
  'language',
  'accessibility',
  'track-changes',
  'accept',
  'reject',
  'compare',
  'protect',
  'footnote',
  'contents',
  'citation',
  'merge-cells',
  'wrap-text',
  'currency',
  'percent',
  'thousands',
  'decimals-more',
  'decimals-less',
  'insert-cells',
  'delete-cells',
  'sum',
  'function',
  'conditional',
  'freeze',
  'split-view',
  'slide',
  'layout',
  'reset',
  'transition',
  'animation',
  'play',
  'timer',
  'theme',
  'sparkline',
  'database', 'archive', 'reply', 'reply-all', 'forward', 'send', 'spam', 'arrow-left', 'arrow-right', 'arrow-up', 'arrow-down', 'refresh', 'pin',
  'undo', 'redo', 'share', 'warning', 'offline',
  'restore',
  'combine', 'recognise',
  'smile', 'muted',
  'document', 'spreadsheet', 'presentation', 'pdf',
] as const

export const MARK_LIMITS = { marks: 12, text: 200, label: 100, dots: 999 }

const text = shown(MARK_LIMITS.text)
const label = shown(MARK_LIMITS.label)
const address = link
const flag = v.optional(v.boolean())
const signal = v.optional(v.picklist(SIGNALS))
const icon = v.picklist(ICONS)
export const colour = v.pipe(v.string(), v.regex(/^#[0-9a-fA-F]{6}$/))

export const tones = ['muted', 'subtle', 'danger'] as const

const DAY = /^\d{4}-(0[1-9]|1[0-2])-(0[1-9]|[12]\d|3[01])([T ]([01]\d|2[0-3]):[0-5]\d(:[0-5]\d(\.\d{1,9})?)?(Z|[+-]\d{2}(:?\d{2})?)?)?$/
const CLOCK = /^([01]\d|2[0-3]):[0-5]\d$/

export const moment = v.union([v.pipe(v.number(), v.integer()), v.pipe(v.string(), v.maxLength(40), v.check((value) => DAY.test(value) || CLOCK.test(value), 'not a moment'))])
export const momentProps = { value: moment, show: v.optional(v.picklist(['date', 'time', 'datetime', 'relative'])), tone: v.optional(v.picklist(tones)) }

export const iconProps = { icon, label, signal, framed: flag }
export const avatarProps = { name: v.optional(label), label: v.optional(label), colour: v.optional(colour), square: flag, showName: flag, file: v.optional(v.pipe(v.string(), v.maxLength(200))), size: v.optional(v.picklist(['small', 'medium', 'large'])) }
export const chipProps = { label, signal, outlined: flag, tinted: flag, to: v.optional(address) }
export const tagProps = { label, signal, icon: v.optional(icon), strong: flag, filled: flag, to: v.optional(address) }
export const progressProps = { value: v.pipe(v.number(), v.minValue(0), v.maxValue(1)), label }

const markOf = <E extends v.ObjectEntries, S extends v.ObjectEntries>(extra: E, signed: S) =>
  v.variant('kind', [
    v.strictObject({ kind: v.literal('text'), text, tone: v.optional(v.picklist(tones)), struck: flag, to: v.optional(address), ...extra }),
    v.strictObject({ kind: v.literal('icon'), ...iconProps, ...extra }),
    v.strictObject({ kind: v.literal('avatar'), ...avatarProps, ...extra, ...signed }),
    v.strictObject({ kind: v.literal('chip'), ...chipProps, ...extra, ...signed }),
    v.strictObject({ kind: v.literal('tag'), ...tagProps, ...extra, ...signed }),
    v.strictObject({ kind: v.literal('progress'), ...progressProps, ...extra }),
    v.strictObject({ kind: v.literal('date'), ...momentProps, struck: flag, ...extra }),
    v.strictObject({ kind: v.literal('dots'), count: v.pipe(v.number(), v.integer(), v.minValue(0), v.maxValue(MARK_LIMITS.dots)), label, ...extra }),
  ])

export const mark = markOf({}, {})

export const marks = several(mark, MARK_LIMITS.marks, 'marks')
/** On a card one of them may stand at the right end of its line. */
export const cardMarks = several(markOf({ end: flag }, {}), MARK_LIMITS.marks, 'marks')

/** A file of Files, as `FilePicker` names it. */
export const fileId = v.pipe(v.string(), v.regex(/^\d{1,15}$/))

const place = v.strictObject({ kind: v.literal('place'), file: fileId, hideOnNarrow: flag })

/** `signOnNarrow` belongs to the marks that have a sign beside their name. */
const rowMark = markOf({ hideOnNarrow: flag }, { signOnNarrow: flag })

export const trailMark = v.variant('kind', [rowMark, place])

const preview = v.strictObject({ kind: v.literal('preview'), file: fileId, version: v.pipe(v.string(), v.maxLength(200)), name: v.optional(label) })

/** A path below `surface/assets/` of the package. */
export const asset = v.pipe(v.string(), v.maxLength(200), v.regex(/^[\w-][\w.-]*(\/[\w-][\w.-]*)*$/))

/** `whole` shows all of it instead of filling the tile from the top. */
const picture = v.strictObject({ kind: v.literal('picture'), asset, whole: flag })
const sign = v.strictObject({ kind: v.literal('sign'), icon, signal })

export const leadMarks = several(v.variant('kind', [rowMark, preview, picture, sign]), MARK_LIMITS.marks, 'marks')

export type Mark = v.InferOutput<typeof mark>
export type PreviewMark = v.InferOutput<typeof preview>
/** What stands large on top of a tile, and small before a row. */
export type CoverMark = PreviewMark | v.InferOutput<typeof picture> | v.InferOutput<typeof sign>
export type PlaceMark = v.InferOutput<typeof place>
export type TrailMark = v.InferOutput<typeof trailMark>
export type LeadMark = v.InferOutput<typeof leadMarks>[number]
export type Signal = (typeof SIGNALS)[number]
export type IconName = (typeof ICONS)[number]
export type Tone = (typeof tones)[number]
