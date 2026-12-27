import { accessEvents, accessProps } from './access.ts'
import { reactionEvents, reactionProps } from './reactions.ts'
import { calendarEvents, calendarProps, clock, shownDay, weekday } from './calendar.ts'
import * as v from 'valibot'
import { chartEvents, chartProps } from './chart.ts'
import { isDay } from './day.ts'
import { peopleEvents, peopleProps } from './people.ts'
import { ribbonEvents, ribbonProps, ribbonStateProps } from './ribbon.ts'
import { fileBarEvents, fileBarProps, fileBarStateProps, pageSearch } from './filebar.ts'
import { graphEvents, graphProps } from './graph.ts'
import { colourFieldEvents, colourFieldProps, sectionActions, timelineEvents, timelineProps } from './timeline.ts'
import type { Json } from './protocol.ts'
import { doc } from './doc.ts'
import { UI_LEVEL } from './level.ts'
import { avatarProps, chipProps, colour, iconProps, ICONS, leadMarks, mark, marks, trailMarks, progressProps, SIGNALS, momentProps, tagProps, tones } from './marks.ts'

export const LIMITS = { options: 500, columns: 20, cards: 2000, files: 20, tabs: 20, lanes: 100, limit: 9999, chosen: 100, entries: 50, actions: 5, images: 100, hits: 20, rows: 2000, branches: 2000 }

const mediaType = v.pipe(v.string(), v.maxLength(127), v.regex(/^[\w.+-]+\/([\w.+-]+|\*)$/))
const short = v.pipe(v.string(), v.maxLength(500))
const long = v.pipe(v.string(), v.maxLength(20_000))
const flag = v.optional(v.boolean())
const key = v.pipe(v.string(), v.maxLength(200))
const address = v.pipe(v.string(), v.maxLength(2000))
const icon = v.picklist(ICONS)
const windowSize = v.picklist(['small', 'normal', 'large'])
const gap = v.optional(v.picklist([0, 1, 2, 3, 4, 6]))
const upload = v.strictObject({ id: key, name: short, size: v.pipe(v.number(), v.integer(), v.minValue(0)) })

const isDate = (value: string): boolean => value === '' || isDay(value)
const date = v.pipe(v.string(), v.maxLength(10), v.check(isDate, 'not a date'))
const time = v.pipe(v.string(), v.regex(/^(([01]\d|2[0-3]):[0-5]\d)?$/, 'not a time of day'))
const option = v.strictObject({ value: short, label: short, signal: v.optional(v.picklist(SIGNALS)), mark: v.optional(mark) })
const options = v.pipe(v.array(option), v.maxLength(LIMITS.options))

/** The keys a page may take; any other can only be told. */
export const PRESSED_KEYS = /^(escape|(mod\+(shift\+)?)?enter|mod\+(shift\+)?z|mod\+p|[a-zA-Z0-9/?.,#!*[\]_+]( [a-z0-9])?)$/

const nodeId = v.pipe(v.number(), v.integer(), v.minValue(1))
const chosen = v.pipe(v.array(short), v.maxLength(LIMITS.chosen))
export const toldKeys = v.pipe(v.string(), v.regex(/^((mod\+)?((alt\+)?(shift\+)?|shift\+alt\+)(enter|escape|tab|space|delete|arrows|up|down|left|right|f\d{1,2}|[^\s+])|\+)( [a-z0-9])?$/, 'not a key'))
const menuEntry = { id: key, label: short, icon: v.optional(icon), signal: v.optional(v.picklist(SIGNALS)), signalLabel: v.optional(short), danger: flag, checked: flag, disabled: flag, separator: flag, keys: v.optional(toldKeys), copy: v.optional(address) }
const menuItem = v.strictObject({ ...menuEntry, items: v.optional(v.pipe(v.array(v.strictObject(menuEntry)), v.maxLength(LIMITS.entries))) })
const wantedFiles = v.optional(v.strictObject({ accept: v.optional(short), multiple: flag }))
const choosing = { ...menuEntry, file: wantedFiles }
const choice = v.strictObject({ ...choosing, items: v.optional(v.pipe(v.array(v.strictObject(choosing)), v.maxLength(LIMITS.entries))) })
const uploads = v.pipe(v.array(upload), v.minLength(1), v.maxLength(LIMITS.files))
const picked = v.strictObject({ id: key, files: uploads })
const action = v.strictObject({ id: key, icon, label: short, text: v.optional(v.pipe(v.string(), v.minLength(1), v.maxLength(40))), pressed: flag, disabled: flag, danger: flag })
const hit = v.strictObject({ id: nodeId, label: short, text: short })
const found = v.strictObject({ kind: v.picklist(['mention', 'issue']), query: short, hits: v.pipe(v.array(hit), v.maxLength(LIMITS.hits)) })
const picture = v.strictObject({ src: address, file: key })
const pages = v.strictObject({ query: short, hits: v.pipe(v.array(v.strictObject({ title: short, to: address })), v.maxLength(LIMITS.hits)) })
const passageId = v.pipe(v.number(), v.integer())
const passage = v.strictObject({ id: passageId, quote: long, block: v.optional(short), active: flag })

const cell = v.union([short, mark, marks, v.strictObject({ text: short, below: short }), v.strictObject({ text: short, edit: v.literal(true) })])
const sorting = v.strictObject({ column: key, descending: v.boolean() })
const count = v.pipe(v.number(), v.integer(), v.minValue(0))
const column = v.strictObject({ key, title: short, align: v.optional(v.picklist(['start', 'end'])), grow: v.optional(v.union([v.boolean(), v.literal('small')])), sortable: flag, hideOnNarrow: flag })
const row = v.strictObject({ id: key, cells: v.pipe(v.array(cell), v.maxLength(LIMITS.columns)), to: v.optional(address), struck: flag, actions: v.optional(v.pipe(v.array(action), v.maxLength(LIMITS.actions))) })
const branch = v.strictObject({ key, parent: v.optional(key), title: short, mark: v.optional(v.pipe(v.string(), v.maxLength(8))), icon: v.optional(icon), children: flag, muted: flag, to: v.optional(address), actions: v.optional(v.pipe(v.array(action), v.maxLength(LIMITS.actions))) })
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
  links: v.optional(v.pipe(v.array(v.strictObject({ title: short, to: address, note: v.optional(short) })), v.maxLength(LIMITS.entries))),
  doc: v.optional(doc),
  empty: v.optional(short),
  offered: flag,
})

export const contract = {
  Surface: component(
    'none',
    { name: key, label: short, data: v.optional(data), files: v.optional(v.record(key, key)), height: v.optional(v.union([v.literal('fill'), v.pipe(v.number(), v.integer(), v.minValue(80), v.maxValue(4000))])), autoFocus: flag },
    { message: v.strictObject({ type: key, data: json }) },
  ),
  Page: component('nodes', { title: short, tabTitle: v.optional(short), lead: v.optional(short), settings: v.optional(address), width: v.optional(v.picklist(['readable', 'full'])), fill: flag, nav: v.optional(v.picklist(['strip', 'none'])), unsaved: flag, heading: v.optional(v.picklist(['page', 'content'])), search: v.optional(pageSearch) }, { search: long, searchchange: long, filter: v.null(), command: key, settings: v.null() }),
  AppHeader: component('nodes', { title: short, colour: v.optional(colour), back: v.optional(short) }, { back: v.null() }),
  Tabs: component(
    'none',
    { label: short, items: v.pipe(v.array(v.strictObject({ id: key, label: short, to: v.optional(address) })), v.maxLength(LIMITS.tabs)), active: v.optional(key) },
    { change: key },
  ),
  NavSection: component('nodes', { title: v.optional(short), action: v.optional(short) }, { action: v.null() }),
  NavItem: component('none', { label: short, to: v.optional(address), icon: v.optional(icon), colour: v.optional(colour), active: flag, pressed: flag, count: v.optional(count), strong: flag, signal: v.optional(v.picklist(SIGNALS)), menu: v.optional(v.pipe(v.array(menuItem), v.maxLength(LIMITS.entries))), problem: v.optional(v.strictObject({ text: short, action: v.optional(short) })) }, { press: v.null(), choose: key, problem: v.null() }),
  MonthPicker: component('none', { label: short, value: shownDay, weekStart: v.optional(weekday), weekNumbers: flag }, { change: shownDay }),
  NavAction: component('none', { label: short, icon: v.optional(icon), items: v.optional(v.pipe(v.array(choice), v.minLength(1), v.maxLength(LIMITS.entries))) }, { press: v.null(), choose: key, file: picked }),
  SidePanel: component('nodes', { label: short, linked: flag, actions: sectionActions, menu: v.optional(v.pipe(v.array(menuItem), v.maxLength(LIMITS.entries))) }, { close: v.null(), action: key, choose: key }),
  Windows: component('nodes', {}, {}),
  Ribbon: component('nodes', ribbonProps, ribbonEvents),
  RibbonState: component('none', ribbonStateProps, {}),
  FileBar: component('nodes', fileBarProps, fileBarEvents),
  FileBarState: component('none', fileBarStateProps, {}),
  DockWindow: component('nodes', { title: short, size: v.optional(windowSize), unsaved: flag, keep: v.optional(v.strictObject({ to: address })) }, { close: v.null(), size: windowSize }),
  IconButton: component('none', { icon, label: short, pressed: flag, disabled: flag, to: v.optional(address), count: v.optional(count), copy: v.optional(address) }, { press: v.null() }),
  Section: component('nodes', { title: short, hint: v.optional(short), facts: v.optional(marks), actions: sectionActions }, { action: key }),
  List: component(
    'nodes',
    { label: v.optional(short), empty: v.optional(short), id: v.optional(key), group: v.optional(key), selectable: flag, selected: v.optional(rowKeys), add: v.optional(short), aligned: flag, loading: flag, tiles: v.optional(v.union([v.boolean(), v.literal('row')])) },
    { move: v.strictObject({ items: rowKeys, list: key, before: v.nullable(key) }), select: rowKeys, add: short },
  ),
  ListItem: component(
    'nodes',
    { id: v.optional(key), title: short, description: v.optional(short), marked: v.optional(v.pipe(v.array(v.pipe(v.string(), v.minLength(1), v.maxLength(100))), v.maxLength(20))), meta: v.optional(short), to: v.optional(short), file: v.optional(key), pick: wantedFiles, leading: v.optional(leadMarks), trailing: v.optional(trailMarks), oneLine: flag, struck: flag, strong: flag, selected: flag, checked: flag, copy: v.optional(address), actions: v.optional(v.pipe(v.array(action), v.maxLength(LIMITS.actions))) },
    { press: v.null(), action: key, check: v.boolean(), pick: uploads },
  ),
  Stack: component('nodes', { gap, columns: v.optional(v.picklist([1, 2, 3])), aside: flag }, {}),
  Row: component('nodes', { gap, align: v.optional(v.picklist(['start', 'end', 'between'])), wrap: flag }, {}),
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
  Select: component('none', { label: short, value: short, options, disabled: flag, search: flag, compact: flag }, { change: short }),
  MultiSelectField: component('none', { label: short, values: chosen, options, disabled: flag }, { change: chosen }),
  DateField: component('none', { label: short, value: date, min: v.optional(date), error: v.optional(short), disabled: flag }, { change: date }),
  Properties: component('nodes', { label: v.optional(short) }, {}),
  Property: component('nodes', { label: short, to: v.optional(address), copy: v.optional(address) }, {}),
  TimeField: component('none', { label: short, value: time, error: v.optional(short), disabled: flag, clock, compact: flag }, { change: time }),
  SearchField: component('none', { label: short, value: long, placeholder: v.optional(short), autoFocus: flag, wide: flag }, { change: long, submit: long }),
  ToggleChip: component('none', { label: short, pressed: v.boolean(), mark: v.optional(mark) }, { change: v.boolean() }),
  Spacer: component('none', {}, {}),
  Menu: component('none', { label: short, icon: v.optional(icon), items: v.pipe(v.array(choice), v.maxLength(LIMITS.entries)) }, { choose: key, file: picked }),
  Switch: component('none', { label: short, checked: v.boolean(), disabled: flag }, { change: v.boolean() }),
  Empty: component('nodes', { title: short, body: v.optional(short), icon: v.optional(icon) }, {}),
  Toast: component('none', { message: short, action: v.optional(short), second: v.optional(short) }, { action: v.null(), second: v.null() }),
  RichText: component(
    'none',
    { label: short, value: v.nullable(doc), placeholder: v.optional(short), variant: v.optional(v.picklist(['field'])), tools: v.optional(v.picklist(['below'])), readOnly: flag, autoFocus: flag, blocks: v.optional(v.pipe(v.array(appBlock), v.maxLength(LIMITS.entries))), session: v.optional(v.strictObject({ kind: key, id: key })), pages: v.optional(pages), passages: v.optional(v.pipe(v.array(passage), v.maxLength(LIMITS.entries))), found: v.optional(found), images: v.optional(v.pipe(v.array(picture), v.maxLength(LIMITS.images))) },
    { save: v.nullable(doc), change: v.nullable(doc), check: v.nullable(doc), search: v.strictObject({ kind: v.picklist(['mention', 'issue']), query: short }), comment: v.strictObject({ quote: long, block: v.nullable(short) }), passage: passageId, pagesearch: short, upload },
  ),
  CommandPicker: component(
    'none',
    { label: short, open: v.boolean(), placeholder: v.optional(short), empty: v.optional(short), options: v.pipe(v.array(v.strictObject({ id: key, label: short })), v.maxLength(LIMITS.options)) },
    { choose: key, close: v.null() },
  ),
  Checkbox: component('none', { label: short, checked: v.boolean(), disabled: flag }, { change: v.boolean() }),
  Button: component(
    'text',
    { variant: v.optional(v.picklist(['filled', 'outlined', 'text', 'quiet', 'danger'])), expanded: flag, type: v.optional(v.picklist(['button', 'submit'])), disabled: flag, stretch: flag, to: v.optional(address) },
    { press: v.null() },
  ),
  Form: component('nodes', { label: v.optional(short), error: v.optional(short) }, { submit: v.null() }),
  Dialog: component('nodes', { title: short, description: v.optional(short), open: v.boolean(), confirm: v.optional(v.strictObject({ label: short, danger: flag, disabled: flag })) }, { close: v.null(), confirm: v.null() }),
  FileField: component('none', { label: short, accept: v.optional(short), multiple: flag, disabled: flag, error: v.optional(short) }, { change: v.pipe(v.array(upload), v.maxLength(LIMITS.files)) }),
  Image: component('none', { file: key, alt: short }, {}),
  FileLink: component('none', { label: short, file: v.optional(key), node: v.optional(nodeId), name: v.optional(short), variant: v.optional(v.picklist(['filled', 'text'])) }, {}),
  FilePicker: component(
    'none',
    { label: short, open: v.boolean(), kind: v.optional(v.picklist(['file', 'folder', 'both'])), write: v.optional(v.union([v.boolean(), v.literal('needed')])), accept: v.optional(v.pipe(v.array(mediaType), v.maxLength(20))) },
    { choose: v.strictObject({ id: nodeId, write: flag }), close: v.null() },
  ),
  WhenVisible: component('nodes', {}, { visible: v.null() }),
  Hotkey: component('none', { keys: toldKeys, label: short, group: v.optional(short) }, { press: v.null() }),
  Popover: component('nodes', { label: short }, { close: v.null() }),
  SelectionBar: component('nodes', { count, total: v.optional(count) }, { all: v.null(), clear: v.null() }),
  Board: component(
    'none',
    {
      label: short,
      columns: v.pipe(
        v.array(
          v.strictObject({ id: short, title: short, signal: v.optional(v.picklist(SIGNALS)), limit: v.optional(v.pipe(v.number(), v.integer(), v.minValue(0), v.maxValue(LIMITS.limit))), add: v.optional(short) }),
        ),
        v.maxLength(LIMITS.columns),
      ),
      cards: v.pipe(
        v.array(
          v.strictObject({ id: short, column: short, title: short, meta: v.optional(short), lane: v.optional(short), struck: flag, signal: v.optional(v.picklist(SIGNALS)), leading: v.optional(marks), trailing: v.optional(marks), marks: v.optional(marks) }),
        ),
        v.maxLength(LIMITS.cards),
      ),
      lanes: v.optional(v.pipe(v.array(v.strictObject({ id: short, title: short, marks: v.optional(marks) })), v.maxLength(LIMITS.lanes))),
      selected: v.optional(short),
    },
    {
      move: v.strictObject({ card: short, column: short, lane: v.optional(short), index: v.pipe(v.number(), v.integer(), v.minValue(0)) }),
      open: short,
      add: short,
      quickadd: v.strictObject({ column: short, title: short }),
    },
  ),
  Table: component(
    'none',
    {
      label: short,
      columns: v.pipe(v.array(column), v.maxLength(LIMITS.columns)),
      rows: v.pipe(v.array(row), v.maxLength(LIMITS.rows)),
      empty: v.optional(short),
      sort: v.optional(sorting),
      selectable: flag,
      selected: v.optional(rowKeys),
      current: v.optional(key),
      page: v.optional(v.strictObject({ from: count, to: count, total: count })),
      adding: v.optional(short),
    },
    { add: short, edit: v.strictObject({ row: key, column: key, text: short }), sort: sorting, select: rowKeys, press: key, action: v.strictObject({ row: key, action: key }), page: v.picklist(['previous', 'next']) },
  ),
  TitleField: component('none', { label: short, value: short, placeholder: v.optional(short), readOnly: flag, autoFocus: flag, mark: v.optional(v.pipe(v.string(), v.maxLength(8))) }, { change: short, commit: short, mark: v.null() }),
  Banner: component('none', { colour: v.optional(colour), file: v.optional(key), alt: v.optional(short), position: v.optional(v.pipe(v.number(), v.minValue(0), v.maxValue(100))) }, { choose: upload, move: v.pipe(v.number(), v.minValue(0), v.maxValue(100)), remove: v.null() }),
  DropArea: component('none', { label: short, accept: v.optional(short), disabled: flag }, { drop: v.pipe(v.array(upload), v.maxLength(LIMITS.files)) }),
  Crumbs: component('none', { label: short, items: v.pipe(v.array(v.strictObject({ label: short, to: v.optional(address) })), v.maxLength(LIMITS.tabs)) }, {}),
  Diff: component('none', { label: short, before: long, after: long }, {}),
  Tree: component(
    'none',
    { label: short, nodes: v.pipe(v.array(branch), v.maxLength(LIMITS.branches)), current: v.optional(key), empty: v.optional(short) },
    { open: key, move, add: key, load: key, action: v.strictObject({ key, action: key }) },
  ),
  Callout: component('nodes', { tone: v.optional(v.picklist(['info', 'success', 'warning', 'danger'])), title: v.optional(short) }, {}),
  ListColumn: component('nodes', { label: short, open: flag, actions: sectionActions }, { back: v.null(), action: key }),
  Notice: component('none', { title: short, text: v.optional(short), avatar: v.optional(v.strictObject(avatarProps)), actions: v.optional(v.pipe(v.array(v.strictObject({ id: key, label: short, icon: v.optional(icon), tone: v.optional(v.picklist(['primary', 'danger'])), to: v.optional(address) })), v.maxLength(4))) }, { action: key, close: v.null() }),
  FileActions: component('none', { node: key, actions: v.pipe(v.array(v.picklist(['share', 'versions', 'rename', 'download'])), v.minLength(1), v.maxLength(4)) }, {}),
  Chart: component('none', chartProps, chartEvents),
  Timeline: component('none', timelineProps, timelineEvents),
  Graph: component('none', graphProps, graphEvents),
  Calendar: component('nodes', { ...calendarProps, menu: v.optional(v.pipe(v.array(menuItem), v.maxLength(LIMITS.entries))) }, calendarEvents),
  Print: component('nodes', { title: short }, { close: v.null() }),
  PeopleField: component('none', peopleProps, peopleEvents),
  Reactions: component('none', reactionProps, reactionEvents),
  Access: component('none', accessProps, accessEvents),
  ColourField: component('none', colourFieldProps, colourFieldEvents),
  NameField: component('none', { label: short, initial: v.optional(short), placeholder: v.optional(short), problem: v.optional(short) }, { save: short, cancel: v.null() }),
}

export type Contract = typeof contract
export type ComponentName = keyof Contract

export const isComponentName = (name: string): name is ComponentName => Object.hasOwn(contract, name)

export type PropsOf<K extends ComponentName> = v.InferOutput<Contract[K]['props']>

export type Detail<K extends ComponentName, E extends keyof Contract[K]['events']> = Contract[K]['events'][E] extends v.GenericSchema
  ? v.InferOutput<Contract[K]['events'][E]>
  : never
