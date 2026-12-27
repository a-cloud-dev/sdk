import { createElement as h } from 'react'
import { describe, expect, test } from 'vitest'
import { Page, definePlugin, useFormat } from '../src/index.ts'
import { formatMoment } from '../src/moment.ts'
import { formatSize } from '../src/size.ts'
import { openPage } from '../src/testing.ts'

function Words() {
  const { fill, count, many, when, size } = useFormat()
  const words = [fill('hello', { name: 'Mira' }), fill('{n} of {all}, {other}', { n: 1, all: 2 }), count(12_345), many('letters', 1), many('letters', 1200, { place: 'Inbox' }), size(1536), when('2027-02-03', 'date'), when(new Date().toISOString())]
  return h(Page, { title: words.join(' | ') })
}

definePlugin({
  views: { Words },
  messages: {
    en: { hello: 'Hello {name}', letters: '{n} letters in {place}', 'letters.one': '{n} letter' },
    de: { hello: 'Hallo {name}', letters: '{n} Briefe in {place}', 'letters.one': '{n} Brief' },
  },
})

const shown = async (locale: string) => {
  const page = await openPage({ view: 'Words', locale })
  const { title } = page.find('Page').props
  page.close()
  return title.split(' | ')
}

test('numbers, times and sizes stand in the language of the person', async () => {
  expect(await shown('en')).toEqual(['Hello Mira', '1 of 2, {other}', '12,345', '1 letter', '1,200 letters in Inbox', '1.5 kB', 'Feb 3, 2027', 'now'])
  expect(await shown('de')).toEqual(['Hallo Mira', '1 of 2, {other}', '12.345', '1 Brief', '1.200 Briefe in Inbox', '1,5 kB', '03.02.2027', 'jetzt'])
})

describe('a size', () => {
  test.each([
    [0, '0 B'],
    [-5, '0 B'],
    [999, '999 B'],
    [1024, '1 kB'],
    [90_009, '90 kB'],
    [250_400_000, '250 MB'],
    [5e9, '5 GB'],
  ])('%s bytes', (bytes, words) => expect(formatSize(bytes, 'en')).toBe(words))
})

test('a moment is said from now, a day from today', () => {
  const now = new Date('2027-01-03T12:00:00Z')
  expect(formatMoment('2027-01-04', 'relative', 'de', now)).toBe('morgen')
  expect(formatMoment('2027-01-03T11:15:00Z', 'relative', 'en', now)).toBe('45 minutes ago')
  expect(formatMoment('2026-06-01', 'relative', 'en', now)).toBe('Jun 1, 2026')
})
