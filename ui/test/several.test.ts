import { createElement as h } from 'react'
import { expect, test } from 'vitest'
import { applyCommit, emptyTree } from '../src/check.ts'
import { definePlugin, MultiSelectField, Page, useState } from '../src/index.ts'
import { openPage } from '../src/testing.ts'

function Labels() {
  const [told, setTold] = useState('')
  const [open, setOpen] = useState(true)
  return h(
    Page,
    { title: told },
    h(MultiSelectField, { label: 'Labels', open, onClose: () => setOpen(false), values: ['a'], some: ['b'], options: [{ value: 'a', label: 'A' }, { value: 'b', label: 'B' }], onTurn: ({ value, on }) => setTold(`${value} ${on}`) }),
  )
}

definePlugin({ views: { Labels } })

test('a press is told by itself, and the field asks to be closed', async () => {
  const page = await openPage({ view: 'Labels' })
  await page.fire(page.find('MultiSelectField'), 'turn', { value: 'b', on: true })
  expect(page.find('Page').props.title).toBe('b true')
  await page.fire(page.find('MultiSelectField'), 'close', null)
  expect(page.find('MultiSelectField').props.open).toBe(false)
  page.close()
})

test('an option that some have stays although there are too many', () => {
  const options = Array.from({ length: 600 }, (_, at) => ({ value: `v${at}`, label: `${at}` }))
  const { nodes } = applyCommit(emptyTree, { nodes: [[2, 'MultiSelectField', { label: 'Labels', values: [], some: ['v599'], options }, ['turn'], []]], roots: [2] }, () => true)
  const { props } = nodes.get(2) ?? {}
  expect(props && 'options' in props && props.options?.at(-1)).toMatchObject({ value: 'v599' })
})
