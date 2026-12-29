import { accessEvents, accessProps } from './access.ts'
import { beginEntry, beginProps, begunFilesEvents, begunFilesProps } from './begin.ts'
import { attachmentEvents, attachmentProps } from './attachments.ts'
import { reactionEvents, reactionProps } from './reactions.ts'
import { calendarEvents, calendarProps, clock, instant, shownDay, weekday } from './calendar.ts'
import * as v from 'valibot'
import { chartEvents, chartProps } from './chart.ts'
import { isDay } from './day.ts'
import { peopleEvents, peopleProps } from './people.ts'
import { ribbonEvents, ribbonProps, ribbonStateProps } from './ribbon.ts'
import { fileBarEvents, fileBarProps, fileBarStateProps, pageSearch } from './filebar.ts'
import { graphEvents, graphProps } from './graph.ts'
import { colourFieldEvents, colourFieldProps, sectionActions, timelineEvents, timelineProps } from './timeline.ts'
import type { Json } from './protocol.ts'
import { link, several, shown, sought } from './limits.ts'
import { doc } from './doc.ts'
import { UI_LEVEL } from './level.ts'
import { avatarProps, cardMarks, chipProps, colour, iconProps, ICONS, leadMarks, mark, marks, MARK_LIMITS, trailMark, progressProps, SIGNALS, momentProps, tagProps, tones } from './marks.ts'

/** The longest text a press may put on the clipboard. */
export const COPIED_CHARS = 100_000
export const LIMITS = { options: 500, columns: 20, cards: 2000, files: 20, tabs: 20, lanes: 100, limit: 9999, chosen: 100, entries: 50, actions: 5, images: 100, hits: 20, rows: 2000, branches: 2000 }

const mediaType = v.pipe(v.string(), v.maxLength(127), v.regex(/^[\w.+-]+\/([\w.+-]+|\*)$/))
const short = shown(500)
const exact = v.pipe(v.string(), v.maxLength(500))
const long = v.pipe(v.string(), v.maxLength(20_000))
const flag = v.optional(v.boolean())
const key = v.pipe(v.string(), v.maxLength(200))
const address = link
const icon = v.picklist(ICONS)
const windowSize = v.picklist(['small', 'normal', 'large'])
const gap = v.optional(v.picklist([0, 1, 2, 3, 4, 6]))
const upload = v.strictObject({ id: key, name: exact, size: v.pipe(v.number(), v.integer(), v.minValue(0)) })

const isDate = (value: string): boolean => value === '' || isDay(value)
const date = v.pipe(v.string(), v.maxLength(10), v.check(isDate, 'not a date'))
const time = v.pipe(v.string(), v.regex(/^(([01]\d|2[0-3]):[0-5]\d)?$/, 'not a time of day'))
const option = v.strictObject({ value: exact, label: short, signal: v.optional(v.picklist(SIGNALS)), mark: v.optional(mark) })
const options = several(option, LIMITS.options)

/** The keys a page may take; any other can only be told. */
export const PRESSED_KEYS = /^(escape|(mod\+(shift\+)?)?enter|mod\+(shift\+)?z|mod\+p|[a-zA-Z0-9/?.,#!*[\]_+]( [a-z0-9])?)$/

const nodeId = v.pipe(v.number(), v.integer(), v.minValue(1))
const chosen = v.pipe(v.array(exact), v.maxLength(LIMITS.chosen))
export const toldKeys = v.pipe(v.string(), v.regex(/^((mod\+)?((alt\+)?(shift\+)?|shift\+alt\+)(enter|escape|tab|space|delete|arrows|up|down|left|right|f\d{1,2}|[^\s+])|\+)( [a-z0-9])?$/, 'not a key'))
const ticked = v.union([v.boolean(), v.literal('some')])
/** A path of the plugin is copied as the whole link, `{ text }` as it stands, whatever it begins with. */
const copied = v.optional(v.union([address, v.strictObject({ text: v.pipe(v.string(), v.maxLength(COPIED_CHARS)) })]))
const menuEntry = { id: key, label: short, icon: v.optional(icon), signal: v.optional(v.picklist(SIGNALS)), signalLabel: v.optional(short), danger: flag, checked: flag, disabled: flag, separator: flag, keys: v.optional(toldKeys), copy: copied }
const menuItem = v.union([v.strictObject({ ...menuEntry, items: v.optional(several(v.union([v.strictObject(menuEntry), beginEntry]), LIMITS.entries, 'menu')) }), beginEntry])
const wantedFiles = v.optional(v.strictObject({ accept: v.optional(exact), multiple: flag }))
const choosing = { ...menuEntry, file: wantedFiles }
const choice = v.union([v.strictObject({ ...choosing, items: v.optional(several(v.union([v.strictObject(choosing), beginEntry]), LIMITS.entries, 'menu')) }), beginEntry])
const soon = v.union([v.strictObject({ label: short, at: instant }), v.strictObject({ label: short, in: v.pipe(v.number(), v.integer(), v.minValue(1), v.maxValue(527_040)) })])
const turned = v.picklist(['previous', 'next'])
const pixels = v.pipe(v.number(), v.integer(), v.minValue(20), v.maxValue(4000))
const uploads = v.pipe(v.array(upload), v.minLength(1), v.maxLength(LIMITS.files))
const picked = v.strictObject({ id: key, files: uploads })
const action = v.strictObject({ id: key, icon, label: short, text: v.optional(v.pipe(shown(40), v.minLength(1))), pressed: flag, disabled: flag, danger: flag })
const hit = v.strictObject({ id: nodeId, label: short, text: short })
const found = v.strictObject({ kind: v.picklist(['mention', 'issue']), query: exact, hits: several(hit, LIMITS.hits) })
const picture = v.strictObject({ src: v.pipe(v.string(), v.maxLength(2000)), file: key })
const pages = v.strictObject({ query: exact, hits: several(v.strictObject({ title: short, to: address }), LIMITS.hits) })
const passageId = v.pipe(v.number(), v.integer())
const passage = v.strictObject({ id: passageId, quote: long, block: v.optional(exact), active: flag })

const choices = v.optional(options)
const cell = v.union([short, mark, marks, v.strictObject({ text: short, below: short }), v.strictObject({ text: exact, edit: v.literal(true) }), v.strictObject({ value: exact, marks: v.optional(marks), choices }), v.strictObject({ day: v.nullable(date), marks: v.optional(marks) })])
const ofRow = { key, hideOnNarrow: flag }
/** A mark after a row that is chosen or typed where it stands. */
const rowMark = v.union([
  v.strictObject({ ...ofRow, value: exact, marks: v.optional(marks), choices }),
  v.strictObject({ ...ofRow, day: v.nullable(date), marks: v.optional(marks) }),
  v.strictObject({ ...ofRow, text: exact, edit: v.literal(true) }),
])
const rowMarks = several(v.union([trailMark, rowMark]), MARK_LIMITS.marks, 'marks')
const sorting = v.strictObject({ column: key, descending: v.boolean() })
const count = v.pipe(v.number(), v.integer(), v.minValue(0))
const pageShown = v.strictObject({ from: count, to: count, total: count })
const column = v.strictObject({ key, title: short, align: v.optional(v.picklist(['start', 'end'])), grow: v.optional(v.union([v.boolean(), v.literal('small')])), sortable: flag, hideOnNarrow: flag, choices })
const row = v.strictObject({ id: key, cells: several(cell, LIMITS.columns), to: v.optional(address), struck: flag, actions: v.optional(several(action, LIMITS.actions)) })
const branch = v.strictObject({ key, parent: v.optional(key), title: short, mark: v.optional(shown(8)), icon: v.optional(icon), children: flag, muted: flag, to: v.optional(address), actions: v.optional(several(action, LIMITS.actions)) })
const move = v.strictObject({ key, parent: v.nullable(key), before: v.nullable(key) })
const rowKeys = v.pipe(v.array(key), v.maxLength(LIMITS.rows))

export { UI_LEVEL }

type Children = 'none' | 'nodes' | 'text'

const component = <P extends v.ObjectEntries, E extends Record<string, v.GenericSchema>, C extends Children>(children: C, props: P, events: E) => ({
  children,
  props: v.strictObject(props),
  events,
})

export const DATA_CHARS = 256_000

const json: v.GenericSchema<Json> = v.lazy(() => v.union([v.null(), v.boolean(), v.number(), v.string(), v.array(json), v.record(v.string(), json)]))
const data = v.pipe(json, v.check((value) => JSON.stringify(value).length <= DATA_CHARS, 'too much data'))

const appBlock = v.strictObject({
  key: v.pipe(v.string(), v.regex(/^[\w:.-]{1,80}$/)),
  label: short,
  title: v.optional(short),
  links: v.optional(several(v.strictObject({ title: short, to: address, note: v.optional(short) }), LIMITS.entries)),
  doc: v.optional(doc),
  empty: v.optional(short),
  offered: flag,
})

const controls = {
  Surface: component(
    'none',
    { name: key, label: short, data: v.optional(data), files: v.optional(v.record(key, key)), height: v.optional(v.union([v.picklist(['fill', 'content']), pixels])), most: v.optional(pixels), autoFocus: flag },
    { message: v.strictObject({ type: key, data: json }) },
  ),
  Page: component('nodes', { title: short, tabTitle: v.optional(short), lead: v.optional(short), settings: v.optional(address), width: v.optional(v.picklist(['readable', 'full'])), fill: flag, nav: v.optional(v.picklist(['strip', 'none'])), unsaved: flag, heading: v.optional(v.picklist(['page', 'content'])), search: v.optional(pageSearch) }, { search: long, searchchange: long, filter: v.null(), command: key, settings: v.null() }),
  AppHeader: component('nodes', { title: short, colour: v.optional(colour), back: v.optional(short), tabs: v.optional(v.picklist(['beside'])) }, { back: v.null() }),
  Tabs: component(
    'none',
    { label: short, items: several(v.strictObject({ id: key, label: short, to: v.optional(address) }), LIMITS.tabs), active: v.optional(key) },
    { change: key },
  ),
  NavSection: component('nodes', { title: v.optional(short), action: v.optional(short) }, { action: v.null() }),
  NavItem: component('none', { label: short, to: v.optional(address), icon: v.optional(icon), colour: v.optional(colour), active: flag, pressed: flag, count: v.optional(count), strong: flag, signal: v.optional(v.picklist(SIGNALS)), menu: v.optional(several(menuItem, LIMITS.entries, 'menu')), problem: v.optional(v.strictObject({ text: short, action: v.optional(short) })) }, { press: v.null(), choose: key, problem: v.null() }),
  MonthPicker: component('none', { label: short, value: shownDay, weekStart: v.optional(weekday), weekNumbers: flag }, { change: shownDay }),
  NavAction: component('none', { label: short, icon: v.optional(icon), items: v.optional(v.pipe(several(choice, LIMITS.entries, 'menu'), v.minLength(1))) }, { press: v.null(), choose: key, file: picked }),
  SidePanel: component('nodes', { label: short, linked: flag, actions: sectionActions, menu: v.optional(several(menuItem, LIMITS.entries, 'menu')) }, { close: v.null(), action: key, choose: key }),
  Windows: component('nodes', {}, {}),
  Ribbon: component('nodes', ribbonProps, ribbonEvents),
  RibbonState: component('none', ribbonStateProps, {}),
  FileBar: component('nodes', fileBarProps, fileBarEvents),
  FileBarState: component('none', fileBarStateProps, {}),
  DockWindow: component('nodes', { title: short, size: v.optional(windowSize), unsaved: flag, keep: v.optional(v.strictObject({ to: address })) }, { close: v.null(), size: windowSize }),
  IconButton: component('none', { icon, label: short, pressed: flag, disabled: flag, to: v.optional(address), count: v.optional(count), copy: copied }, { press: v.null() }),
  Section: component('nodes', { title: short, hint: v.optional(short), facts: v.optional(marks), actions: sectionActions, open: flag, short: v.optional(short) }, { action: key, fold: v.boolean() }),
  List: component(
    'nodes',
    { label: v.optional(short), empty: v.optional(short), id: v.optional(key), group: v.optional(key), selectable: flag, selected: v.optional(rowKeys), add: v.optional(short), aligned: flag, loading: flag, choices: v.optional(several(v.strictObject({ key, title: short, choices }), LIMITS.columns)), tiles: v.optional(v.union([v.boolean(), v.literal('row')])), page: v.optional(pageShown) },
    { move: v.strictObject({ items: rowKeys, list: key, before: v.nullable(key) }), select: rowKeys, add: exact, edit: v.strictObject({ item: key, key, text: exact }), page: turned },
  ),
  ListItem: component(
    'nodes',
    { id: v.optional(key), title: short, description: v.optional(short), marked: v.optional(several(sought, 20)), meta: v.optional(short), to: v.optional(address), file: v.optional(key), pick: wantedFiles, leading: v.optional(leadMarks), trailing: v.optional(rowMarks), wrap: flag, oneLine: flag, struck: flag, strong: flag, selected: flag, checked: v.optional(ticked), expanded: flag, lines: v.optional(v.literal(2)), copy: v.optional(address), actions: v.optional(several(action, LIMITS.actions)) },
    { press: v.null(), hold: v.null(), action: key, check: v.boolean(), pick: uploads },
  ),
  Stack: component('nodes', { gap, columns: v.optional(v.picklist([1, 2, 3])), aside: flag }, {}),
  Row: component('nodes', { gap, align: v.optional(v.picklist(['start', 'end', 'between'])), cross: v.optional(v.picklist(['start', 'center', 'end'])), wrap: flag, stays: flag }, {}),
  Text: component('text', { tone: v.optional(v.picklist(tones)), size: v.optional(v.picklist(['small', 'normal', 'large'])), struck: flag }, {}),
  Icon: component('none', iconProps, {}),
  Avatar: component('none', avatarProps, {}),
  StatusChip: component('none', chipProps, {}),
  Tag: component('none', tagProps, {}),
  DateText: component('none', momentProps, {}),
  ProgressBar: component('none', progressProps, {}),
  TextField: component(
    'none',
    {
      label: short,
      value: long,
      error: v.optional(short),
      multiline: flag,
      disabled: flag,
      required: flag,
      placeholder: v.optional(short),
      hint: v.optional(short),
      autoFocus: flag,
      maxLength: v.optional(v.pipe(v.number(), v.integer(), v.minValue(1), v.maxValue(20_000))),
      variant: v.optional(v.picklist(['line'])),
    },
    { change: long, commit: long },
  ),
  Select: component('none', { label: short, value: exact, options, disabled: flag, search: flag, compact: flag, fit: flag }, { change: exact }),
  MultiSelectField: component('none', { label: short, values: chosen, options, disabled: flag }, { change: chosen, create: v.pipe(key, v.minLength(1)) }),
  DateField: component('none', { label: short, value: date, min: v.optional(date), error: v.optional(short), disabled: flag }, { change: date }),
  Properties: component('nodes', { label: v.optional(short) }, {}),
  Property: component('nodes', { label: short, to: v.optional(address), copy: v.optional(address) }, {}),
  TimeField: component('none', { label: short, value: time, error: v.optional(short), disabled: flag, clock, compact: flag }, { change: time }),
  MomentPicker: component('none', { label: short, icon: v.optional(icon), choices: v.optional(several(soon, LIMITS.hits)), clock, open: flag, disabled: flag }, { choose: instant, close: v.null() }),
  SearchField: component('none', { label: short, value: long, placeholder: v.optional(short), autoFocus: flag, wide: flag }, { change: long, submit: long }),
  ToggleChip: component('none', { label: short, pressed: v.boolean(), mark: v.optional(mark) }, { change: v.boolean() }),
  Spacer: component('none', {}, {}),
  Menu: component('none', { label: short, icon: v.optional(icon), items: several(choice, LIMITS.entries, 'menu') }, { choose: key, file: picked }),
  Switch: component('none', { label: short, checked: v.boolean(), disabled: flag }, { change: v.boolean() }),
  Empty: component('nodes', { title: short, body: v.optional(short), icon: v.optional(icon) }, {}),
  Toast: component('none', { message: short, action: v.optional(short), second: v.optional(short) }, { action: v.null(), second: v.null() }),
  RichText: component(
    'none',
    { label: short, value: v.nullable(doc), placeholder: v.optional(short), variant: v.optional(v.picklist(['field'])), tools: v.optional(v.picklist(['below', 'marked'])), contents: v.optional(v.picklist(['beside'])), readOnly: flag, autoFocus: flag, blocks: v.optional(several(appBlock, LIMITS.entries)), session: v.optional(v.strictObject({ kind: key, id: key })), pages: v.optional(pages), passages: v.optional(several(passage, LIMITS.entries)), found: v.optional(found), images: v.optional(several(picture, LIMITS.images)) },
    { save: v.nullable(doc), change: v.nullable(doc), check: v.nullable(doc), search: v.strictObject({ kind: v.picklist(['mention', 'issue']), query: exact }), comment: v.strictObject({ quote: long, block: v.nullable(exact) }), passage: passageId, pagesearch: exact, upload },
  ),
  KeyHelp: component('none', { open: v.boolean() }, { close: v.null() }),
  CommandPicker: component(
    'none',
    { label: short, open: v.boolean(), placeholder: v.optional(short), empty: v.optional(short), options: several(v.strictObject({ id: key, label: short }), LIMITS.options) },
    { choose: key, close: v.null() },
  ),
  Checkbox: component('none', { label: short, checked: ticked, disabled: flag }, { change: v.boolean() }),
  Button: component(
    'text',
    { variant: v.optional(v.picklist(['filled', 'outlined', 'text', 'quiet', 'danger'])), expanded: flag, type: v.optional(v.picklist(['button', 'submit'])), disabled: flag, stretch: flag, to: v.optional(address) },
    { press: v.null() },
  ),
  Form: component('nodes', { label: v.optional(short), error: v.optional(short) }, { submit: v.null() }),
  Dialog: component('nodes', { title: short, description: v.optional(short), open: v.boolean(), confirm: v.optional(v.strictObject({ label: short, danger: flag, disabled: flag })) }, { close: v.null(), confirm: v.null() }),
  FileField: component('none', { label: short, accept: v.optional(exact), multiple: flag, disabled: flag, error: v.optional(short) }, { change: v.pipe(v.array(upload), v.maxLength(LIMITS.files)) }),
  Image: component('none', { file: key, alt: short }, {}),
  FileLink: component('none', { label: short, file: v.optional(key), node: v.optional(nodeId), name: v.optional(exact), variant: v.optional(v.picklist(['filled', 'text'])) }, {}),
  FilePicker: component(
    'none',
    { label: short, open: v.boolean(), kind: v.optional(v.picklist(['file', 'folder', 'both'])), write: v.optional(v.union([v.boolean(), v.literal('needed')])), accept: v.optional(v.pipe(v.array(mediaType), v.maxLength(20))) },
    { choose: v.strictObject({ id: nodeId, write: flag }), close: v.null() },
  ),
  WhenVisible: component('nodes', {}, { visible: v.null() }),
  Hotkey: component('none', { keys: toldKeys, label: short, group: v.optional(short) }, { press: v.null() }),
  Popover: component('nodes', { label: short }, { close: v.null() }),
  SelectionBar: component('nodes', { count, total: v.optional(count), rests: v.optional(v.picklist(['here', 'title'])) }, { all: v.null(), clear: v.null() }),
}

const parts = {
  Board: component(
    'none',
    {
      label: short,
      columns: several(
        v.strictObject({ id: exact, title: short, signal: v.optional(v.picklist(SIGNALS)), limit: v.optional(v.pipe(v.number(), v.integer(), v.minValue(0), v.maxValue(LIMITS.limit))), add: v.optional(short) }),
        LIMITS.columns,
      ),
      cards: several(
        v.strictObject({ id: exact, column: exact, title: short, meta: v.optional(short), lane: v.optional(exact), struck: flag, signal: v.optional(v.picklist(SIGNALS)), leading: v.optional(marks), trailing: v.optional(marks), marks: v.optional(cardMarks) }),
        LIMITS.cards,
      ),
      lanes: v.optional(several(v.strictObject({ id: exact, title: short, marks: v.optional(marks) }), LIMITS.lanes)),
      selected: v.optional(exact),
    },
    {
      move: v.strictObject({ card: exact, column: exact, lane: v.optional(exact), index: v.pipe(v.number(), v.integer(), v.minValue(0)) }),
      open: exact,
      add: exact,
      quickadd: v.strictObject({ column: exact, title: exact }),
    },
  ),
  Table: component(
    'none',
    {
      label: short,
      columns: several(column, LIMITS.columns),
      rows: several(row, LIMITS.rows),
      empty: v.optional(short),
      sort: v.optional(sorting),
      selectable: flag,
      selected: v.optional(rowKeys),
      current: v.optional(key),
      page: v.optional(pageShown),
      adding: v.optional(short),
    },
    { add: exact, edit: v.strictObject({ row: key, column: key, text: exact }), sort: sorting, select: rowKeys, press: key, action: v.strictObject({ row: key, action: key }), page: turned },
  ),
  TitleField: component('none', { label: short, value: exact, placeholder: v.optional(short), readOnly: flag, autoFocus: flag, mark: v.optional(v.pipe(v.string(), v.maxLength(8))) }, { change: exact, commit: exact, mark: v.null() }),
  Banner: component('none', { colour: v.optional(colour), file: v.optional(key), alt: v.optional(short), position: v.optional(v.pipe(v.number(), v.minValue(0), v.maxValue(100))) }, { choose: upload, move: v.pipe(v.number(), v.minValue(0), v.maxValue(100)), remove: v.null() }),
  DropArea: component('none', { label: short, accept: v.optional(exact), disabled: flag }, { drop: v.pipe(v.array(upload), v.maxLength(LIMITS.files)) }),
  Crumbs: component('none', { label: short, items: several(v.strictObject({ label: short, to: v.optional(address) }), LIMITS.tabs) }, {}),
  Diff: component('none', { label: short, before: shown(20_000), after: shown(20_000) }, {}),
  Tree: component(
    'none',
    { label: short, nodes: several(branch, LIMITS.branches), current: v.optional(key), empty: v.optional(short) },
    { open: key, move, add: key, load: key, action: v.strictObject({ key, action: key }) },
  ),
  Callout: component('nodes', { tone: v.optional(v.picklist(['info', 'success', 'warning', 'danger'])), title: v.optional(short) }, {}),
  ListColumn: component('nodes', { label: short, open: flag, actions: sectionActions }, { back: v.null(), action: key }),
  Notice: component('none', { title: short, text: v.optional(short), avatar: v.optional(v.strictObject(avatarProps)), actions: v.optional(several(v.strictObject({ id: key, label: short, icon: v.optional(icon), tone: v.optional(v.picklist(['primary', 'danger'])), to: v.optional(address) }), 4)) }, { action: key, close: v.null() }),
  FileActions: component('none', { node: key, actions: v.pipe(v.array(v.picklist(['share', 'versions', 'rename', 'download'])), v.minLength(1), v.maxLength(4)) }, {}),
  Chart: component('none', chartProps, chartEvents),
  Timeline: component('none', timelineProps, timelineEvents),
  Graph: component('none', graphProps, graphEvents),
  Calendar: component('nodes', { ...calendarProps, menu: v.optional(several(menuItem, LIMITS.entries, 'menu')) }, calendarEvents),
  Print: component('nodes', { title: short }, { close: v.null() }),
  PeopleField: component('none', peopleProps, peopleEvents),
  Comment: component('nodes', { author: short, avatar: v.optional(v.strictObject(avatarProps)), at: v.optional(momentProps.value), edited: flag, marks: v.optional(marks), quote: v.optional(short), current: flag, actions: v.optional(several(action, LIMITS.actions)) }, { action: key }),
  Reactions: component('none', reactionProps, reactionEvents),
  Attachments: component('none', { ...attachmentProps, menu: v.optional(several(menuItem, LIMITS.entries, 'menu')) }, attachmentEvents),
  Access: component('none', accessProps, accessEvents),
  ColourField: component('none', colourFieldProps, colourFieldEvents),
  Begin: component('none', beginProps, {}),
  BegunFiles: component('none', begunFilesProps, begunFilesEvents),
  NameField: component('none', { label: short, initial: v.optional(exact), placeholder: v.optional(short), problem: v.optional(short) }, { save: exact, cancel: v.null() }),
}

/** In two halves, because the compiler writes no type down that is longer than it likes. */
export const contract: typeof controls & typeof parts = { ...controls, ...parts }

export type Contract = typeof contract
export type ComponentName = keyof Contract

export const isComponentName = (name: string): name is ComponentName => Object.hasOwn(contract, name)

export type PropsOf<K extends ComponentName> = v.InferOutput<Contract[K]['props']>

export type Detail<K extends ComponentName, E extends keyof Contract[K]['events']> = Contract[K]['events'][E] extends v.GenericSchema
  ? v.InferOutput<Contract[K]['events'][E]>
  : never
