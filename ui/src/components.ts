import { createElement, Fragment, useMemo, type ReactNode } from 'react'
import type { ComponentName, Contract, Detail, PropsOf } from './contract.ts'
import type { SurfaceHandle } from './hooks.ts'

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

export const Page = tag('Page')
export const Section = tag('Section')
export const List = tag('List')
export const ListItem = tag('ListItem')
export const TextField = tag('TextField')
export const Select = tag('Select')
export const Checkbox = tag('Checkbox')
export const Button = tag('Button')
export const Form = tag('Form')
export const Dialog = tag('Dialog')
export const Board = tag('Board')
const fileField = tag('FileField')

export const FileField = ({ clearing, ...props }: ComponentProps<'FileField'> & { clearing?: number }): ReactNode =>
  createElement(fileField, { ...props, key: clearing })
export const Image = tag('Image')
export const FileLink = tag('FileLink')
export const WhenVisible = tag('WhenVisible')
export const Hotkey = tag('Hotkey')
export const Popover = tag('Popover')
export const Stack = tag('Stack')
export const Row = tag('Row')
export const Text = tag('Text')
export const DateText = tag('DateText')
export const Icon = tag('Icon')
export const Avatar = tag('Avatar')
export const StatusChip = tag('StatusChip')
export const Tag = tag('Tag')
export const ProgressBar = tag('ProgressBar')
/** `actions` stand at the right edge of the header, the rest behind the title. */
export const AppHeader = ({ actions, children, ...props }: ComponentProps<'AppHeader'> & { actions?: ReactNode }): ReactNode => {
  const edge = actions ? createElement(Fragment, null, createElement('Spacer'), actions) : null
  return createElement('AppHeader', props, children, edge)
}
export const Tabs = tag('Tabs')
export const NavSection = tag('NavSection')
export const NavItem = tag('NavItem')
export const NavAction = tag('NavAction')
export const SidePanel = tag('SidePanel')
export const DockWindow = tag('DockWindow')

const useSame = <T>(value: T): T => {
  const written = JSON.stringify(value)
  return useMemo(() => JSON.parse(written ?? 'null') ?? undefined, [written])
}

type RibbonAll = Omit<ComponentProps<'Ribbon'>, 'children'> & Omit<PropsOf<'RibbonState'>, 'children'>

export const Ribbon = ({ tabs, values, shown, tab, ...props }: RibbonAll): ReactNode => {
  const structure: object = { ...props, tabs: useSame(tabs) }
  const state: object = { values: useSame(values), shown: useSame(shown), tab }
  return createElement('Ribbon', structure, createElement('RibbonState', state))
}
export const IconButton = tag('IconButton')
export const MultiSelectField = tag('MultiSelectField')
export const DateField = tag('DateField')
export const TimeField = tag('TimeField')
export const Properties = tag('Properties')
export const Property = tag('Property')
export const SearchField = tag('SearchField')
export const ToggleChip = tag('ToggleChip')
export const Spacer = tag('Spacer')
export const FilePicker = tag('FilePicker')
export const Menu = tag('Menu')
export const Switch = tag('Switch')
export const Empty = tag('Empty')
export const Toast = tag('Toast')
export const Notice = tag('Notice')
export const ListColumn = tag('ListColumn')
export const CommandPicker = tag('CommandPicker')
export const RichText = tag('RichText')
export const DropArea = tag('DropArea')
export const Calendar = tag('Calendar')
export const PeopleField = tag('PeopleField')
export const Table = tag('Table')
export const Callout = tag('Callout')
export const TitleField = tag('TitleField')
export const Tree = tag('Tree')
export const NameField = tag('NameField')
export const Chart = tag('Chart')
export const MailBody = tag('MailBody')
export const FileActions = tag('FileActions')
export const CallRoom = tag('CallRoom')
export const Timeline = tag('Timeline')
export const Graph = tag('Graph')
export const Banner = tag('Banner')
export const Crumbs = tag('Crumbs')
export const Diff = tag('Diff')
export const ColourField = tag('ColourField')

export const Surface = ({ surface, ...props }: ComponentProps<'Surface'> & { surface?: SurfaceHandle }): ReactNode => createElement('Surface', { ...props, ref: surface?.attach })
