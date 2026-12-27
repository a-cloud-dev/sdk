import { expect, test } from 'vitest'
import { checkbox, date, number, select, text, textarea, time, type SurfaceArea } from '../src/surface.ts'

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
  const dialogTyped: Same<NonNullable<typeof got>, Wanted> = true
  return [menuTyped, dialogTyped]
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
})
