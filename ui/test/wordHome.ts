import type { RibbonControl, RibbonTab } from '../src/ribbon.ts'

const button = (id: string, label: string, icon: 'cut' | 'copy' | 'format-painter' | 'clear-format' | 'text-larger' | 'text-smaller' | 'indent' | 'outdent' | 'sort' | 'pilcrow' | 'find') => ({ kind: 'button' as const, id, label, icon })

const toggle = (id: string, label: string, icon: 'bold' | 'italic' | 'underline' | 'strikethrough' | 'subscript' | 'superscript' | 'align-left' | 'align-center' | 'align-right' | 'align-justify', shortcut?: string) => ({ kind: 'toggle' as const, id, label, icon, ...(shortcut && { shortcut }) })

const items = (...names: string[]) => names.map((name) => ({ id: name.toLowerCase().replaceAll(' ', '-'), label: name }))

const swatches = [
  { colour: '#000000', label: 'Black' },
  { colour: '#c00000', label: 'Dark red' },
  { colour: '#ff0000', label: 'Red' },
  { colour: '#ffc000', label: 'Orange' },
  { colour: '#ffff00', label: 'Yellow' },
  { colour: '#00b050', label: 'Green' },
  { colour: '#0070c0', label: 'Blue' },
  { colour: '#7030a0', label: 'Purple' },
]

const fonts = ['Carlito', 'Caladea', 'Inter', 'Liberation Sans', 'Liberation Serif', 'Liberation Mono']
const sizes = [8, 9, 10, 11, 12, 14, 16, 18, 20, 22, 24, 26, 28, 36, 48, 72]

const styles: [string, string, number, boolean?][] = [
  ['normal', 'Normal', 11],
  ['no-spacing', 'No spacing', 11],
  ['heading-1', 'Heading 1', 16, true],
  ['heading-2', 'Heading 2', 13, true],
  ['title', 'Title', 26],
  ['subtitle', 'Subtitle', 12],
  ['quote', 'Quote', 11],
  ['list-paragraph', 'List paragraph', 11],
]

const clipboard: RibbonControl[] = [
  { kind: 'split', id: 'paste', label: 'Paste', icon: 'paste', size: 'large', shortcut: 'Ctrl+V', tip: 'V', menu: items('Keep formatting', 'Merge formatting', 'Text only') },
  { kind: 'rows', rows: [[button('cut', 'Cut', 'cut')], [button('copy', 'Copy', 'copy')], [button('painter', 'Format painter', 'format-painter')]] },
]

const font: RibbonControl[] = [
  {
    kind: 'rows',
    rows: [
      [
        { kind: 'select', id: 'family', label: 'Font', options: fonts.map((name) => ({ value: name, label: name, font: name })), width: 'wide', typing: true },
        { kind: 'select', id: 'size', label: 'Font size', options: sizes.map((size) => ({ value: String(size), label: String(size) })), width: 'narrow', typing: true },
        button('larger', 'Increase size', 'text-larger'),
        button('smaller', 'Decrease size', 'text-smaller'),
        { kind: 'menu', id: 'case', label: 'Change case', icon: 'case', menu: items('Sentence case', 'lowercase', 'UPPERCASE', 'Capitalize each word') },
        button('clear', 'Clear formatting', 'clear-format'),
      ],
      [
        toggle('bold', 'Bold', 'bold', 'Ctrl+B'),
        toggle('italic', 'Italic', 'italic', 'Ctrl+I'),
        { kind: 'split', id: 'underline', label: 'Underline', icon: 'underline', shortcut: 'Ctrl+U', menu: items('Single', 'Double', 'Dotted', 'Wavy') },
        toggle('strike', 'Strikethrough', 'strikethrough'),
        toggle('sub', 'Subscript', 'subscript'),
        toggle('super', 'Superscript', 'superscript'),
        { kind: 'menu', id: 'effects', label: 'Text effects', icon: 'effects', menu: items('Shadow', 'Outline', 'Small capitals', 'All capitals') },
        { kind: 'colour', id: 'highlight', label: 'Highlight', icon: 'highlighter', swatches, none: 'No colour' },
        { kind: 'colour', id: 'colour', label: 'Font colour', icon: 'font-colour', swatches, none: 'Automatic', custom: 'More colours' },
      ],
    ],
  },
]

const paragraph: RibbonControl[] = [
  {
    kind: 'rows',
    rows: [
      [
        { kind: 'split', id: 'bullets', label: 'Bullets', icon: 'list-bulleted', menu: items('Disc', 'Circle', 'Square', 'Dash') },
        { kind: 'split', id: 'numbers', label: 'Numbering', icon: 'list-numbered', menu: items('1 2 3', 'a b c', 'I II III') },
        { kind: 'menu', id: 'levels', label: 'Multilevel list', icon: 'list-levels', menu: items('1 a i', '1.1.1', 'Article Section') },
        button('outdent', 'Decrease indent', 'outdent'),
        button('indent', 'Increase indent', 'indent'),
        button('sort', 'Sort', 'sort'),
        { kind: 'toggle', id: 'marks', label: 'Show formatting marks', icon: 'pilcrow' },
      ],
      [
        toggle('left', 'Align left', 'align-left', 'Ctrl+L'),
        toggle('centre', 'Centre', 'align-center', 'Ctrl+E'),
        toggle('right', 'Align right', 'align-right', 'Ctrl+R'),
        toggle('justify', 'Justify', 'align-justify', 'Ctrl+J'),
        { kind: 'menu', id: 'spacing', label: 'Line and paragraph spacing', icon: 'line-spacing', menu: items('1.0', '1.15', '1.5', '2.0', 'Add space before', 'Add space after') },
        { kind: 'colour', id: 'shading', label: 'Shading', icon: 'fill', swatches, none: 'No colour', custom: 'More colours' },
        { kind: 'split', id: 'borders', label: 'Borders', icon: 'border', menu: items('Bottom border', 'Top border', 'All borders', 'No border') },
      ],
    ],
  },
]

export const wordHome: RibbonTab = {
  id: 'home',
  label: 'Home',
  tip: 'H',
  groups: [
    { id: 'clipboard', label: 'Clipboard', icon: 'paste', shrink: 2, corner: { id: 'clipboard-pane', label: 'Clipboard pane' }, controls: clipboard },
    { id: 'font', label: 'Font', icon: 'font-colour', shrink: 4, corner: { id: 'font-dialog', label: 'Font settings' }, controls: font },
    { id: 'paragraph', label: 'Paragraph', icon: 'align-left', shrink: 3, corner: { id: 'paragraph-dialog', label: 'Paragraph settings' }, controls: paragraph },
    {
      id: 'styles',
      label: 'Styles',
      icon: 'styles',
      shrink: 1,
      corner: { id: 'styles-pane', label: 'Styles pane' },
      controls: [{ kind: 'gallery', id: 'style', label: 'Styles', visible: 5, items: styles.map(([id, label, size, bold]) => ({ id, label, sample: 'AaBbCc', size, ...(bold && { bold }) })) }],
    },
    {
      id: 'editing',
      label: 'Editing',
      icon: 'find',
      shrink: 0,
      controls: [{ kind: 'rows', rows: [[{ ...button('find', 'Find', 'find'), text: true, shortcut: 'Ctrl+F' }], [{ kind: 'button', id: 'replace', label: 'Replace', icon: 'replace', text: true, shortcut: 'Ctrl+H' }], [{ kind: 'menu', id: 'select', label: 'Select', icon: 'select', text: true, menu: items('Select all', 'Select objects', 'Select similar formatting') }]] }],
    },
  ],
}
