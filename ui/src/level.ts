import { ICONS } from './marks.ts'
import { isOutside } from './outside.ts'
import type { WireNode } from './protocol.ts'

export const UI_LEVEL = 141
export const FOCUS_LEVEL = 65
export const FLUSH_LEVEL = 87
export const DOWNLOAD_LEVEL = 104
export const ASKS_LEVEL = 138
export const SHOW_LEVEL = 138
export const UNTOLD_LEVEL = 13

const SINCE: Record<string, number> = { Table: 14, Callout: 14, NameField: 14, 'ListItem.file': 14, TitleField: 14, Tree: 14, 'Page.width': 14, 'Button.stretch': 14, 'icon:file': 14, 'Tree.actions': 15, 'List.id': 16, 'List.group': 16, 'List.selectable': 16, 'List.selected': 16, 'List.add': 16, 'ListItem.id': 16, 'FilePicker.kind': 16, 'FilePicker.write': 16, 'FilePicker.accept': 16, 'Hotkey.mod': 18, 'Table.current': 18, 'Table.below': 18 }
SINCE.Chart = 17
Object.assign(SINCE, { Timeline: 19, ColourField: 19, 'Section.actions': 19, Surface: 22 })
SINCE.Graph = 23
SINCE['Page.tabTitle'] = 25
SINCE['Section.facts'] = 33
SINCE['RichText.session'] = 35
Object.assign(SINCE, { 'RichText.pages': 39, 'RichText.passages': 39 })
Object.assign(SINCE, { TimeField: 41, 'Table.adding': 41, 'Toast.action': 41, 'SidePanel.linked': 41, 'mark:filled': 41 })
SINCE['RichText.blocks'] = 45
Object.assign(SINCE, { DropArea: 37, 'Banner.choose': 37, 'Banner.position': 37 })
Object.assign(SINCE, { 'SearchField.wide': 27, 'mark:dots': 27 })
Object.assign(SINCE, { 'RichText.autoFocus': 28, 'Board.cardSignal': 28 })
Object.assign(SINCE, { Banner: 29, Crumbs: 29, Diff: 29, 'Callout.success': 29, 'TitleField.mark': 29, 'IconButton.count': 29, 'icon:comment': 29 })
Object.assign(SINCE, { DateText: 49, 'mark:date': 49, 'Page.fill': 49, 'List.aligned': 49 })
Object.assign(SINCE, { 'ToggleChip.mark': 52, 'Table.edit': 52 })
Object.assign(SINCE, { 'Property.to': 54, 'Property.copy': 54, 'ListItem.copy': 54, 'mark:avatar.picture': 54 })
Object.assign(SINCE, { Calendar: 55 })
SINCE.FileActions = 58
Object.assign(SINCE, { 'Surface.autoFocus': 65, 'Surface.fill': 65 })
SINCE.Notice = 66
Object.assign(SINCE, { ListColumn: 70, 'ListItem.strong': 70 })
Object.assign(SINCE, { 'ListItem.checked': 68, 'StatusChip.tinted': 68, 'IconButton.copy': 68, 'SidePanel.actions': 68 })
SINCE['ListItem.marked'] = 67
Object.assign(SINCE, { 'Chart.ring': 67, 'Chart.curve': 67 })
SINCE['DockWindow.keep'] = 72
Object.assign(SINCE, { 'AppHeader.actions': 73, 'icon:actions': 73 })
SINCE['FilePicker.needed'] = 74
SINCE['Menu.value'] = 56
Object.assign(SINCE, { 'Button.to': 75, 'ListItem.oneLine': 75, 'ListItem.hideOnNarrow': 75, 'IconButton.outside': 75, 'Tag.outside': 75, 'StatusChip.outside': 75 })
Object.assign(SINCE, { PeopleField: 59, DockWindow: 59, 'Hotkey.signs': 59, Windows: 59, 'Page.nav': 59, 'NavItem.count': 59, 'NavItem.strong': 59, 'icon:phone': 59 })
Object.assign(SINCE, { Ribbon: 69, 'icon:ribbon': 69 })

Object.assign(SINCE, { FileBar: 80, 'icon:files': 80, 'Page.search': 81, 'TextField.variant': 81, 'PeopleField.variant': 81 })
Object.assign(SINCE, { 'Page.unsaved': 87, 'Page.heading': 87, 'ListItem.below': 87, 'icon:restore': 87, 'icon:types': 87 })
SINCE['AppHeader.back'] = 90
Object.assign(SINCE, { 'NavItem.press': 91, 'NavItem.pressed': 91, 'Page.onSettings': 91 })
SINCE['NavItem.outside'] = 93
Object.assign(SINCE, { 'Calendar.days': 97, 'Calendar.phoneDays': 97, 'Calendar.pager': 97, 'Calendar.clock': 97, 'Calendar.looks': 97, MonthPicker: 97, 'NavItem.signal': 97, 'NavItem.menu': 97 })
Object.assign(SINCE, { 'Calendar.hourHeight': 99, 'Calendar.linked': 99, 'NavItem.problem': 99 })
Object.assign(SINCE, { 'TimeField.clock': 101, 'TimeField.compact': 101, 'Chart.whole': 101, 'Hotkey.edits': 101, 'RichText.variant': 101, 'SidePanel.primary': 101, 'SidePanel.menu': 101, 'Button.quiet': 101, 'Button.expanded': 101 })
Object.assign(SINCE, { Print: 102, 'Calendar.year': 102, 'Calendar.counts': 102, 'Calendar.sideBySide': 102, 'Calendar.menu': 102, 'Calendar.edit': 102 })
Object.assign(SINCE, { 'Calendar.end': 103, 'FileLink.variant': 103 })
SINCE['Notice.to'] = 105
Object.assign(SINCE, { 'Menu.entries': 106, 'Menu.signal': 106, 'Page.hits': 106 })
Object.assign(SINCE, { 'Dialog.confirm': 107, 'Hotkey.told': 107, 'Hotkey.group': 107, 'Menu.keys': 107 })
SINCE['NavAction.items'] = 108
SINCE.SelectionBar = 109
SINCE.Access = 110
SINCE['Access.total'] = 111
SINCE.Reactions = 112
Object.assign(SINCE, { 'List.tiles': 114, 'mark:preview': 114, 'Menu.file': 114, 'icon:sheets': 114 })
Object.assign(SINCE, { 'List.row': 116, 'ListItem.pick': 116, 'mark:cover': 116, 'mark:place': 117, 'Table.small': 119, 'Access.autoFocus': 119, 'Access.first': 119, 'RichText.tools': 120, 'SelectionBar.rests': 122, 'ListItem.hold': 122 })
Object.assign(SINCE, { 'icon:smile': 123, 'icon:muted': 123, 'Row.cross': 123, 'ListItem.expanded': 123, 'mark:end': 123, 'checked:some': 123, 'Table.choices': 123 })
Object.assign(SINCE, { KeyHelp: 124, 'PeopleField.most': 124, 'ListItem.lines': 124 })
Object.assign(SINCE, { 'List.choices': 125, 'ListItem.edit': 125, 'copy:text': 125 })
Object.assign(SINCE, { 'Row.stays': 126, 'AppHeader.tabs': 126, 'RichText.contents': 126, 'tools:marked': 126 })
SINCE.Attachments = 127
SINCE.Comment = 128
Object.assign(SINCE, { 'Section.open': 130, 'Section.short': 130, 'Section.fold': 130, 'Surface.low': 130, 'Attachments.open': 130, 'Attachments.close': 130 })
SINCE['ListItem.signOnNarrow'] = 131
SINCE['MultiSelectField.create'] = 132
SINCE.MomentPicker = 133
Object.assign(SINCE, { 'Surface.content': 134, 'Surface.most': 134, 'List.page': 135, 'ListItem.wrap': 136, 'Select.fit': 136 })
Object.assign(SINCE, { 'NavItem.stays': 138, 'Dialog.cancel': 138, 'TextField.secret': 138, 'MultiSelectField.some': 138, 'MultiSelectField.compact': 138, 'MultiSelectField.open': 138, 'MultiSelectField.turn': 138, 'MultiSelectField.close': 138 })
Object.assign(SINCE, { 'ListItem.indent': 138, 'ListItem.rename': 138, 'ListItem.node': 138, 'ListItem.version': 138, 'ListItem.remove': 138, 'Attachments.node': 138, 'MultiSelectField.autoFocus': 138, 'DateField.autoFocus': 138 })
Object.assign(SINCE, { 'Calendar.icon': 138, 'PeopleField.blocked': 138, 'Menu.to': 138, 'FileActions.only': 138 })
Object.assign(SINCE, { Begin: 139, BegunFiles: 139, 'Menu.begin': 139, 'FileBar.begin': 139 })
Object.assign(SINCE, { ReadingRequest: 141, 'FileActions.trash': 141 })

const isChosen = (cell: unknown) => typeof cell === 'object' && cell !== null && !('kind' in cell) && ('value' in cell || 'day' in cell)
const hasChosen = (row: { cells?: unknown }) => Array.isArray(row.cells) && row.cells.some(isChosen)
const choosesIn = ({ columns, rows }: Record<string, unknown>) => (Array.isArray(columns) && columns.some((column) => 'choices' in column)) || (Array.isArray(rows) && rows.some(hasChosen))
const OUTSIDE_SINCE: ReadonlySet<string> = new Set(['IconButton', 'Tag', 'StatusChip', 'NavItem'])

const iconUsed = (names: readonly string[]) => new RegExp(`"icon":"(${names.join('|')})"`)
const RIBBON_ICON = iconUsed(ICONS.slice(ICONS.indexOf('bold'), ICONS.indexOf('archive')))
const ACTION_ICON = iconUsed(ICONS.slice(ICONS.indexOf('archive'), ICONS.indexOf('undo')))
const FILE_ICON = iconUsed(ICONS.slice(ICONS.indexOf('undo'), ICONS.indexOf('restore')))
const SHEET_ICON = iconUsed(['combine', 'recognise'])
const TYPE_ICON = iconUsed(ICONS.slice(ICONS.indexOf('document')))

export type Commit = { nodes: WireNode[]; roots: number[] }

const PAGE_ID = 2_000_000_001
const NOTICE_ID = 2_000_000_002

const WORDS = {
  en: { title: 'This page needs a newer a.cloud', body: (name: string) => `It uses ${name}, which this server does not have yet. Ask your administrator to update it.` },
  de: { title: 'Diese Seite braucht ein neueres a.cloud', body: (name: string) => `Sie verwendet ${name}, das dieser Server noch nicht kennt. Bitte die Verwaltung um ein Update.` },
}

export function missing(nodes: readonly WireNode[], level: number): string | null {
  const written = nodes.map(([, , props]) => JSON.stringify(props))
  const names = nodes.flatMap(([, type, props]) => [type, ...Object.keys(props).map((prop) => `${type}.${prop}`)])
  if (written.some((props) => props.includes('"icon":"file"'))) names.push('icon:file')
  if (nodes.some(([, type, props]) => type === 'Tree' && Array.isArray(props.nodes) && props.nodes.some((node) => 'actions' in node))) names.push('Tree.actions')
  if (nodes.some(([, type, props]) => type === 'Hotkey' && String(props.keys).startsWith('mod+'))) names.push('Hotkey.mod')
  if (nodes.some(([, type, props]) => type === 'Hotkey' && /^[A-Z#!*[\]_]( |$)/.test(String(props.keys)))) names.push('Hotkey.signs')
  if (nodes.some(([, type, props]) => type === 'Hotkey' && /^\+|\+[zp]$/.test(String(props.keys)))) names.push('Hotkey.edits')
  if (nodes.some(([, type, , events]) => type === 'Hotkey' && !events.includes('press'))) names.push('Hotkey.told')
  if (nodes.some(([, type, props]) => type === 'Table' && JSON.stringify(props).includes('"below":'))) names.push('Table.below')
  if (nodes.some(([, type, props]) => type === 'Table' && JSON.stringify(props).includes('"edit":true'))) names.push('Table.edit')
  if (nodes.some(([, type, props]) => type === 'Board' && JSON.stringify(props.cards).includes('"signal":'))) names.push('Board.cardSignal')
  if (written.some((props) => props.includes('"kind":"dots"'))) names.push('mark:dots')
  if (written.some((props) => props.includes('"kind":"date"'))) names.push('mark:date')
  if (written.some((props) => props.includes('"icon":"comment"'))) names.push('icon:comment')
  if (written.some((props) => props.includes('"icon":"phone"'))) names.push('icon:phone')
  if (nodes.some(([, type, props]) => type !== 'Ribbon' && RIBBON_ICON.test(JSON.stringify(props)))) names.push('icon:ribbon')
  if (written.some((props) => props.includes('"filled":true'))) names.push('mark:filled')
  if (nodes.some(([, type, props]) => type === 'Callout' && props.tone === 'success')) names.push('Callout.success')
  if (nodes.some(([, type, , events]) => type === 'Banner' && events.length > 0)) names.push('Banner.choose')
  if (nodes.some(([, type, props]) => (type === 'Avatar' && ('file' in props || 'size' in props)) || /"kind":"avatar"[^}]*"(file|size)":/.test(JSON.stringify(props)))) names.push('mark:avatar.picture')
  if (nodes.some(([, type, props]) => type === 'Menu' && /"copy":"(?!\/)/.test(JSON.stringify(props)))) names.push('Menu.value')
  if (nodes.some(([, type, props]) => type === 'Surface' && props.height === 'fill')) names.push('Surface.fill')
  if (nodes.some(([, type, props]) => type === 'Surface' && props.height === 'content')) names.push('Surface.content')
  if (nodes.some(([, type, props]) => type === 'Surface' && Number(props.height) < 80)) names.push('Surface.low')
  if (nodes.some(([, type, , events]) => type === 'Section' && events.includes('fold'))) names.push('Section.fold')
  if (nodes.some(([, type, , events]) => type === 'Attachments' && events.includes('close'))) names.push('Attachments.close')
  if (nodes.some(([, type, props]) => type === 'Chart' && props.kind === 'ring')) names.push('Chart.ring')
  if (nodes.some(([, type, props]) => type === 'FilePicker' && props.write === 'needed')) names.push('FilePicker.needed')
  if (written.some((props) => props.includes('"tinted":true'))) names.push('StatusChip.tinted')
  if (written.some((props) => ACTION_ICON.test(props))) names.push('icon:actions')
  if (written.some((props) => FILE_ICON.test(props))) names.push('icon:files')
  if (written.some((props) => props.includes('"icon":"restore"'))) names.push('icon:restore')
  if (nodes.some(([, type, props]) => type !== 'FileBar' && TYPE_ICON.test(JSON.stringify(props)))) names.push('icon:types')
  if (nodes.some(([, type, , , children]) => type === 'ListItem' && children.length > 0)) names.push('ListItem.below')
  if (nodes.some(([, , props]) => JSON.stringify(props.actions ?? []).includes('"primary":true'))) names.push('SidePanel.primary')
  if (nodes.some(([, type, props]) => type === 'Button' && props.variant === 'quiet')) names.push('Button.quiet')
  if (nodes.some(([, type, , events]) => type === 'AppHeader' && events.includes('back'))) names.push('AppHeader.back')
  if (nodes.some(([, type, , events]) => type === 'NavItem' && events.includes('press'))) names.push('NavItem.press')
  if (nodes.some(([, type, , events]) => type === 'Page' && events.includes('settings'))) names.push('Page.onSettings')
  if (nodes.some(([, type, props, events]) => type === 'Calendar' && (events.includes('check') || Array.isArray(props.workHours) || /"(also|check)":|"state":"unanswered"/.test(JSON.stringify(props.entries))))) names.push('Calendar.looks')
  if (nodes.some(([, type, props]) => type === 'Calendar' && props.view === 'year')) names.push('Calendar.year')
  if (nodes.some(([, type, props]) => type === 'Calendar' && /"(lanes|note)":/.test(JSON.stringify([props.entries, props.lanes])))) names.push('Calendar.sideBySide')
  if (nodes.some(([, type, , events]) => type === 'Calendar' && ['edit', 'choose', 'month'].some((event) => events.includes(event)))) names.push('Calendar.edit')
  if (nodes.some(([, type, , events]) => type === 'Calendar' && events.includes('end'))) names.push('Calendar.end')
  if (nodes.some(([, type, , events]) => type === 'MultiSelectField' && events.includes('create'))) names.push('MultiSelectField.create')
  for (const event of ['turn', 'close']) if (nodes.some(([, type, , events]) => type === 'MultiSelectField' && events.includes(event))) names.push(`MultiSelectField.${event}`)
  for (const event of ['hold', 'rename', 'indent', 'remove']) if (nodes.some(([, type, , events]) => type === 'ListItem' && events.includes(event))) names.push(`ListItem.${event}`)
  if (nodes.some(([, type, props]) => type === 'Attachments' && /"(node|version)":/.test(JSON.stringify(props.files)))) names.push('Attachments.node')
  if (nodes.some(([, type, props]) => type === 'Notice' && /"to":/.test(JSON.stringify(props.actions ?? [])))) names.push('Notice.to')
  for (const icon of ['smile', 'muted']) if (written.some((props) => props.includes(`"icon":"${icon}"`))) names.push(`icon:${icon}`)
  if (nodes.some(([, type, props]) => type === 'Board' && JSON.stringify(props.cards).includes('"end":true'))) names.push('mark:end')
  if (nodes.some(([, type, props]) => type === 'RichText' && props.tools === 'marked')) names.push('tools:marked')
  if (nodes.some(([, , props]) => props.checked === 'some')) names.push('checked:some')
  if (nodes.some(([, type, props]) => type === 'Table' && choosesIn(props))) names.push('Table.choices')
  if (nodes.some(([, type, props]) => type === 'ListItem' && Array.isArray(props.trailing) && props.trailing.some((mark) => 'key' in mark))) names.push('ListItem.edit')
  if (written.some((props) => props.includes('"copy":{'))) names.push('copy:text')
  if (nodes.some(([, type, props]) => type === 'FileActions' && JSON.stringify(props.actions ?? []).includes('"trash"'))) names.push('FileActions.trash')
  const menus = nodes.flatMap(([, type, props]) => (type === 'Menu' ? [props.items] : [props.menu ?? []]))
  if (menus.some((items) => JSON.stringify(items).includes('"items":'))) names.push('Menu.entries')
  if ([...menus, ...nodes.flatMap(([, type, props]) => (type === 'NavAction' ? [props.items ?? []] : []))].some((items) => JSON.stringify(items).includes('"begin":{'))) names.push('Menu.begin')
  if (nodes.some(([, type, props]) => type === 'FileBar' && JSON.stringify([props.start, props.end]).includes('"cloud":"begin"'))) names.push('FileBar.begin')
  if (menus.some((items) => JSON.stringify(items).includes('"signal":'))) names.push('Menu.signal')
  if (menus.some((items) => JSON.stringify(items).includes('"keys":'))) names.push('Menu.keys')
  if (nodes.some(([, type, props]) => /"to":/.test(JSON.stringify([type === 'Menu' || type === 'NavAction' ? props.items : [], props.menu])))) names.push('Menu.to')
  if (nodes.some(([, type, props]) => type === 'Calendar' && /"icon":/.test(JSON.stringify(props.entries)))) names.push('Calendar.icon')
  if (nodes.some(([, type, props]) => type === 'PeopleField' && /"blocked":/.test(JSON.stringify(props.found ?? {})))) names.push('PeopleField.blocked')
  if (nodes.some(([, type, props]) => type === 'Page' && JSON.stringify(props.search ?? {}).includes('"hits":'))) names.push('Page.hits')
  if (nodes.some(([, type, props]) => (type === 'Menu' || type === 'NavAction') && JSON.stringify(props.items ?? []).includes('"file":{'))) names.push('Menu.file')
  if (written.some((props) => SHEET_ICON.test(props))) names.push('icon:sheets')
  const spacers = new Set(nodes.flatMap(([id, type]) => (type === 'Spacer' ? [id] : [])))
  if (nodes.some(([, type, , , children]) => type === 'AppHeader' && children.some((child) => typeof child === 'number' && spacers.has(child)))) names.push('AppHeader.actions')
  nodes.forEach(([, type, props]) => {
    if (OUTSIDE_SINCE.has(type) && isOutside(String(props.to))) names.push(`${type}.outside`)
    if (type === 'ListItem' && JSON.stringify(props.leading ?? []).includes('"kind":"preview"')) names.push('mark:preview')
    if (type === 'ListItem' && /"kind":"(picture|sign)"/.test(JSON.stringify(props.leading ?? []))) names.push('mark:cover')
    if (type === 'ListItem' && JSON.stringify(props.trailing ?? []).includes('"kind":"place"')) names.push('mark:place')
    if (type === 'Table' && JSON.stringify(props.columns ?? []).includes('"grow":"small"')) names.push('Table.small')
    if (type === 'List' && props.tiles === 'row') names.push('List.row')
    if (type === 'ListItem' && JSON.stringify([props.leading, props.trailing]).includes('"hideOnNarrow":')) names.push('ListItem.hideOnNarrow')
    if (type === 'ListItem' && JSON.stringify([props.leading, props.trailing]).includes('"signOnNarrow":')) names.push('ListItem.signOnNarrow')
  })
  return names.find((name) => (SINCE[name] ?? 0) > level) ?? null
}

export function notOffered(name: string, view: string, locale: string): Commit {
  const words = locale.startsWith('de') ? WORDS.de : WORDS.en
  return {
    nodes: [
      [PAGE_ID, 'Page', { title: view }, [], [NOTICE_ID]],
      [NOTICE_ID, 'Empty', { title: words.title, body: words.body(name) }, [], []],
    ],
    roots: [PAGE_ID],
  }
}
