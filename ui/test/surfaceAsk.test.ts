import { expect, test } from 'vitest'
import { checkbox, colour, date, fact, number, password, section, select, text, textarea, time, when, type SurfaceArea } from '../src/surface.ts'

type Same<A, B> = (<T>() => T extends A ? 1 : 2) extends <T>() => T extends B ? 1 : 2 ? true : false

export async function typed(surface: SurfaceArea) {
  const picked = await surface.menu([{ id: 'edit', label: 'Edit' }, { id: 'remove', label: 'Delete', danger: true }], { at: { x: 1, y: 2 }, label: 'Appointment' })
  const menuTyped: Same<typeof picked, 'edit' | 'remove' | null> = true

  const got = await surface.dialog({
    title: 'New appointment',
    confirm: 'Save',
    fields: {
      title: text('Title', { required: true }),
      note: textarea('Note'),
      guests: number('Guests'),
      seats: number('Seats', { required: true }),
      allDay: checkbox('All day'),
      day: date('Day'),
      at: time('At'),
      colour: select('Colour', { red: 'Red', green: 'Green' }),
    },
    errors: { title: 'Already taken' },
  })
  type Wanted = { title: string; note: string; guests: number | null; seats: number; allDay: boolean; day: string; at: string; colour: 'red' | 'green' }
  const dialogTyped: Same<NonNullable<typeof got>['values'], Wanted> = true
  const changedTyped: Same<NonNullable<typeof got>['changed'][number], keyof Wanted> = true
  return [menuTyped, dialogTyped, changedTyped]
}

export const typedStay = (surface: SurfaceArea): (() => void) => surface.onStay(() => surface.send('save'))

export async function typedByChoice(surface: SurfaceArea) {
  const fields = {
    how: select('Split', { count: 'After a number of pages', size: 'By size' }),
    pages: when({ field: 'how', is: 'count' }, number('Pages per file', { required: true })),
    limit: when({ field: 'how', is: ['size'] }, section('Size', { most: number('Largest size', { required: true }) })),
  }
  const got = await surface.dialog({ title: 'Split', confirm: 'Split', fields })
  const choiceTyped: Same<NonNullable<typeof got>['values'], { how: 'count' | 'size'; pages?: number; most?: number }> = true
  return choiceTyped
}

export async function typedWithFacts(surface: SurfaceArea) {
  const fields = { pages: fact('Pages', '12'), key: password('Password', { required: true, example: 'As you got it' }), more: section('More', { size: fact('Size', '3 MB'), scale: number('Scale', { between: true, example: '1.5' }) }) }
  const got = await surface.dialog({ title: 'Open', confirm: 'Open', fields, error: 'The file could not be opened' })
  const factsTyped: Same<NonNullable<typeof got>['values'], { key: string; scale: number | null }> = true
  // @ts-expect-error a password has no value to start with
  password('Password', { value: 'secret' })
  return factsTyped
}

export async function typedPreview(surface: SurfaceArea) {
  const picture = await surface.preview('plan', { size: 256 })
  const previewTyped: Same<typeof picture, Blob | null> = true
  return previewTyped
}

export async function typedEmoji(surface: SurfaceArea, event: MouseEvent) {
  const sign = await surface.emoji({ at: event })
  const emojiTyped: Same<typeof sign, string | null> = true
  return emojiTyped
}

export function typedHold(surface: SurfaceArea, row: Element) {
  const entries = [{ id: 'reply', label: 'Reply', keys: 'r' }, { id: 'copy', label: 'Copy', keys: 'mod+c' }, { id: 'open', label: 'Open', to: '/letters/7' }] as const
  const stop: () => void = surface.onHold(row, (event) => void surface.menu(entries, { at: event, label: 'Message' }))
  return stop
}

export async function typedAsSelected(surface: SurfaceArea, selected: { font: string | null; bold: boolean | null; size: number | null }) {
  const fields = { font: text('Font', { value: selected.font }), bold: checkbox('Bold', { value: selected.bold }), size: number('Size', { value: selected.size }) }
  const got = await surface.dialog({ title: 'Font', confirm: 'Apply', fields })
  const selectedTyped: Same<NonNullable<typeof got>['values'], typeof selected> = true
  return selectedTyped
}

export async function typedInParts(surface: SurfaceArea) {
  const sizes = { width: number('Width', { unit: 'mm', least: 1, most: 500, step: 0.5, required: true }), height: number('Height', { unit: 'mm', value: null }) }
  const got = await surface.dialog({
    title: 'Paragraph',
    confirm: 'Apply',
    columns: 2,
    fields: { size: section('Size', sizes), look: section('Look', { fill: colour('Fill', { value: '#1a73e8', none: 'No fill' }) }), font: text('Font', { value: null, suggestions: ['Carlito'] }) },
    errors: { width: 'Too wide' },
  })
  type Wanted = { width: number; height: number | null; fill: string; font: string | null }
  const sectionsTyped: Same<NonNullable<typeof got>['values'], Wanted> = true

  const tabbed = await surface.dialog({
    title: 'Page',
    confirm: 'Apply',
    tabs: [
      { title: 'Paper', fields: { size: section('Size', sizes), way: select('Way', { up: 'Upright', across: 'Across' }, { value: null }) } },
      { title: 'More', fields: { even: checkbox('Even pages', { value: null }) } },
    ],
    errors: { even: 'Not with one page' },
  })
  type Tabbed = { width: number; height: number | null; way: 'up' | 'across' | null; even: boolean | null }
  const tabsTyped: Same<NonNullable<typeof tabbed>['values'], Tabbed> = true

  // @ts-expect-error either fields or tabs
  await surface.dialog({ title: 'x', confirm: 'x', fields: {}, tabs: [] })
  // @ts-expect-error an error for a field that is not there
  await surface.dialog({ title: 'x', confirm: 'x', fields: { a: text('A') }, errors: { b: 'x' } })
  return [sectionsTyped, tabsTyped]
}

test('a field is plain data the cloud can draw', () => {
  expect(text('Title', { required: true, maxLength: 80 })).toEqual({ kind: 'text', label: 'Title', required: true, maxLength: 80 })
  expect(checkbox('All day', { value: true })).toEqual({ kind: 'checkbox', label: 'All day', value: true })
  expect(select('Colour', { red: 'Red', green: 'Green' }, { value: 'green' })).toEqual({
    kind: 'select',
    label: 'Colour',
    options: [{ value: 'red', label: 'Red' }, { value: 'green', label: 'Green' }],
    value: 'green',
  })
  expect(number('Width', { unit: 'mm', least: 1, most: 500, value: null })).toEqual({ kind: 'number', label: 'Width', unit: 'mm', least: 1, most: 500, value: null })
  expect(colour('Fill', { none: 'No fill' })).toEqual({ kind: 'colour', label: 'Fill', none: 'No fill' })
  expect(password('Password', { required: true })).toEqual({ kind: 'password', label: 'Password', required: true })
  expect(fact('Pages', '12')).toEqual({ kind: 'fact', label: 'Pages', value: '12' })
  expect(section('Size', { font: text('Font', { suggestions: ['Carlito'] }) })).toEqual({
    kind: 'section',
    title: 'Size',
    fields: { font: { kind: 'text', label: 'Font', suggestions: ['Carlito'] } },
  })
})
