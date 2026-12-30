import { createElement, Fragment, useMemo, useRef, type ReactNode } from 'react'
import type { ComponentName, Contract, Detail, PropsOf } from './contract.ts'
import { apart, type FileBarTold } from './filebar.ts'
import type { EditorHandle, PlaceHandle, SurfaceHandle } from './hooks.ts'

type Handlers<K extends ComponentName> = {
  [E in keyof Contract[K]['events'] as `on${Capitalize<E & string>}`]?: (detail: Detail<K, E>) => void
}

type Content<K extends ComponentName> = Contract[K]['children'] extends 'none'
  ? { children?: never }
  : Contract[K]['children'] extends 'text'
    ? { children: string | number | (string | number)[] }
    : { children?: ReactNode }

export type ComponentProps<K extends ComponentName> = PropsOf<K> & Handlers<K> & Content<K> & { key?: string | number }

const tag =
  <K extends ComponentName>(name: K) =>
  (props: ComponentProps<K>): ReactNode =>
    createElement<object>(name, props)

type Placed = { place?: PlaceHandle }

/** As `tag`, for what a page can bring into sight with `usePlace`. */
const placed =
  <K extends ComponentName>(name: K) =>
  ({ place, ...props }: ComponentProps<K> & Placed): ReactNode =>
    createElement<object>(name, { ...props, ref: place?.attach })

type PageProps = Omit<ComponentProps<'Page'>, 'onSearchchange'> & { onSearchChange?: (text: string) => void }

export const Page = (props: PageProps): ReactNode => createElement<object>('Page', props)
export const Section = placed('Section')
export const List = tag('List')
/** `below` stands under the row and belongs to it, such as a question before deleting. */
export const ListItem = ({ below, place, ...props }: Omit<ComponentProps<'ListItem'>, 'children'> & Placed & { below?: ReactNode }): ReactNode =>
  createElement('ListItem', { ...props, ref: place?.attach }, below)
/** `secret` hides what is typed, for a password or a key. a.cloud never keeps it, and the browser neither fills nor offers to save it. */
export const TextField = tag('TextField')
export const Select = tag('Select')
export const Checkbox = tag('Checkbox')
export const Button = tag('Button')
export const Form = tag('Form')
/** With `confirm` a.cloud draws the two buttons, says Cancel itself or your `cancel`, and Enter in a field confirms; close it in `onConfirm` once it is done. */
export const Dialog = tag('Dialog')
type BeginOne = { what: NonNullable<PropsOf<'Begin'>['what']>; label?: never }
type BeginAny = { what?: never; label: string }
/**
 * Begins something in another app with what is known here. a.cloud draws it, names it after that app and leaves it out where no app takes it.
 * Without `what` it is a menu of all that fits, and `label` is its name.
 */
export const Begin = (props: Omit<PropsOf<'Begin'>, 'what' | 'label'> & (BeginOne | BeginAny) & { key?: string | number }): ReactNode => createElement<object>('Begin', props)
/** The files of `useBegun` in the form. a.cloud writes beside them what happens to them when the person saves, and only files that stand here are handed over. */
export const BegunFiles = tag('BegunFiles')
export const Board = tag('Board')
const fileField = tag('FileField')

export const FileField = ({ clearing, ...props }: ComponentProps<'FileField'> & { clearing?: number }): ReactNode =>
  createElement(fileField, { ...props, key: clearing })
export const Image = tag('Image')
export const FileLink = tag('FileLink')
export const WhenVisible = tag('WhenVisible')
/** Without `onPress` the key is only told in the window of `?`, for one that a `Surface` hears itself: any key then, such as `alt+n` or `mod+shift+x`. */
export const Hotkey = tag('Hotkey')
export const Popover = tag('Popover')
/**
 * `resting` is what stands in its place while nothing is chosen: tabs, chips, a row of tools. Both keep one height, so nothing below moves.
 * With `resting={null}` nothing stands there, and the bar lies over the top bar, where the title is.
 */
export const SelectionBar = ({ resting, children, ...props }: Omit<ComponentProps<'SelectionBar'>, 'rests'> & { resting?: ReactNode }): ReactNode => {
  if (resting === undefined) return createElement('SelectionBar', props, children)
  const place = resting === null ? null : createElement(Fragment, null, createElement('Spacer'), resting)
  return createElement('SelectionBar', { ...props, rests: resting === null ? 'title' : 'here' }, children, place)
}
export const Access = tag('Access')
/** What somebody wrote: the text and what belongs to it as children, answers as `Comment`s inside it. They stand one step to the right, answers to answers do not go further. */
export const Comment = placed('Comment')
export const Reactions = tag('Reactions')
/** A file with a `picture` opens large by itself. `onOpen` is told of every press, so that the app can fetch what is not there yet or show what is no picture. */
export const Attachments = tag('Attachments')
export const Stack = placed('Stack')
export const Row = tag('Row')
export const Text = tag('Text')
export const DateText = tag('DateText')
export const Icon = tag('Icon')
export const Avatar = tag('Avatar')
export const StatusChip = tag('StatusChip')
export const Tag = tag('Tag')
export const ProgressBar = tag('ProgressBar')
/**
 * `actions` stand at the right edge of the header, the rest behind the title.
 * `onBack` leads back to a list the page draws itself, and `back` is the name of that list.
 */
export const AppHeader = ({ actions, children, ...props }: ComponentProps<'AppHeader'> & { actions?: ReactNode }): ReactNode => {
  const edge = actions ? createElement(Fragment, null, createElement('Spacer'), actions) : null
  return createElement('AppHeader', props, children, edge)
}
export const Tabs = tag('Tabs')
export const NavSection = tag('NavSection')
/**
 * `to` leads to a page. `onPress` acts instead and leaves the page as it is, so a `Surface` in it goes on;
 * with both, a press acts and a new tab opens `to`.
 * On a phone the side bar lies over the page: a press closes it, but not one of an entry with `pressed` or `stays`.
 */
export const NavItem = tag('NavItem')
export const NavAction = tag('NavAction')
/** A small month to press a day in, for a `NavSection` or a `SidePanel`. */
export const MonthPicker = tag('MonthPicker')
export const SidePanel = tag('SidePanel')
export const DockWindow = tag('DockWindow')

const useSame = <T>(value: T): T => {
  const written = JSON.stringify(value)
  return useMemo(() => JSON.parse(written ?? 'null') ?? undefined, [written])
}

const useSameParts = (given: object): object => {
  const before = useRef<Record<string, unknown>>({})
  const kept = (key: string, value: unknown) => (JSON.stringify(value) === JSON.stringify(before.current[key]) ? before.current[key] : value)
  before.current = Object.fromEntries(Object.entries(given).map(([key, value]) => [key, kept(key, value)]))
  return before.current
}

type RibbonAll = Omit<ComponentProps<'Ribbon'>, 'children'> & Omit<PropsOf<'RibbonState'>, 'children'>

export const Ribbon = ({ tabs, values, shown, tab, ...props }: RibbonAll): ReactNode => {
  const structure: object = { ...props, tabs: useSame(tabs) }
  const state: object = { values: useSame(values), shown: useSame(shown), tab }
  return createElement('Ribbon', structure, createElement('RibbonState', state))
}

/** The one bar of an open file: it takes the place of the app's name in the bar of a.cloud. */
export const FileBar = ({ title, icon, node, back, status, start, end, search, ...handlers }: FileBarTold & Handlers<'FileBar'> & { key?: string | number }): ReactNode => {
  const { structure, state } = apart({ title, icon, node, back, status, start, end, search })
  return createElement('FileBar', { ...useSameParts(structure), ...handlers }, createElement<object>('FileBarState', useSameParts(state)))
}
export const IconButton = tag('IconButton')
/**
 * `some` are values that only a part of the things has, such as labels of several chosen letters. `onTurn` tells each press by itself,
 * so that what was not touched stays as it is; a press on one of `some` turns it on. `open` opens it without a button of its own.
 */
export const MultiSelectField = tag('MultiSelectField')
export const DateField = tag('DateField')
export const TimeField = tag('TimeField')
/** A moment that is still to come: named ones, then day and time. `onChoose` gets it as `toISOString()` writes it. */
export const MomentPicker = tag('MomentPicker')
export const Properties = tag('Properties')
export const Property = tag('Property')
export const SearchField = tag('SearchField')
export const ToggleChip = tag('ToggleChip')
export const Spacer = tag('Spacer')
export const FilePicker = tag('FilePicker')
/** a.cloud asks the person whether the app may read all their files of the kinds in `[[reads_all]]`. `onAnswer` says `given`. */
export const ReadingRequest = tag('ReadingRequest')
/** `keys` of an item is the key that does the same, shown beside it; a `Hotkey` listens for it. */
export const Menu = tag('Menu')
export const Switch = tag('Switch')
export const Empty = tag('Empty')
export const Toast = tag('Toast')
export const Notice = tag('Notice')
export const ListColumn = tag('ListColumn')
export const KeyHelp = tag('KeyHelp')
export const CommandPicker = tag('CommandPicker')
export const RichText = ({ editor, ...props }: ComponentProps<'RichText'> & { editor?: EditorHandle }): ReactNode => createElement('RichText', { ...props, ref: editor?.attach })
export const DropArea = tag('DropArea')
export const Calendar = tag('Calendar')
export const Print = tag('Print')
export const PeopleField = tag('PeopleField')
export const Table = tag('Table')
export const Callout = tag('Callout')
export const TitleField = tag('TitleField')
export const Tree = tag('Tree')
export const NameField = tag('NameField')
export const Chart = tag('Chart')
export const FileActions = tag('FileActions')
export const Timeline = tag('Timeline')
export const Graph = tag('Graph')
export const Banner = tag('Banner')
export const Crumbs = tag('Crumbs')
export const Diff = tag('Diff')
export const ColourField = tag('ColourField')

export const Surface = ({ surface, ...props }: ComponentProps<'Surface'> & { surface?: SurfaceHandle }): ReactNode => createElement('Surface', { ...props, ref: surface?.attach })
