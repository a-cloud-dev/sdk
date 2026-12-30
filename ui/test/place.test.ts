import { createElement as h } from 'react'
import { expect, test } from 'vitest'
import { Button, Comment, definePlugin, List, ListItem, Page, Section, Stack, usePlace, useState } from '../src/index.ts'
import { openPage } from '../src/testing.ts'

function Voyage() {
  const crew = usePlace()
  const berth = usePlace()
  const remark = usePlace()
  const [open, setOpen] = useState(false)
  const look = () => {
    setOpen(true)
    crew.show()
  }
  return h(
    Page,
    { title: 'Voyage' },
    h(Button, { onPress: look, children: 'Crew' }),
    h(Button, { onPress: berth.show, children: 'Berth' }),
    h(Button, { onPress: remark.show, children: 'Remark' }),
    h(List, null, h(ListItem, { title: 'North quay', place: berth })),
    open ? h(Section, { title: 'Crew', place: crew }) : null,
    h(Stack, null, open ? h(Comment, { author: 'Mira', place: remark }) : null),
  )
}

definePlugin({ views: { Voyage } })

test('a place that the press has only just made is shown', async () => {
  const page = await openPage({ view: 'Voyage' })
  await page.press(page.find('Button', 'Crew'))
  expect(page.shown).toEqual([page.find('Section', 'Crew').id])
  await page.press(page.find('Button', 'Berth'))
  await page.press(page.find('Button', 'Remark'))
  expect(page.shown.slice(1)).toEqual([page.find('ListItem').id, page.find('Comment').id])
  expect(page.find('ListItem').props).toEqual({ title: 'North quay' })
  page.close()
})

test('a place that is not there, or a cloud that cannot, changes nothing', async () => {
  const page = await openPage({ view: 'Voyage' })
  await page.press(page.find('Button', 'Remark'))
  expect(page.shown).toEqual([])
  page.close()
  const older = await openPage({ view: 'Voyage', server: 137 })
  await older.press(older.find('Button', 'Berth'))
  expect(older.shown).toEqual([])
  older.close()
})
